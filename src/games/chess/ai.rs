use std::time::{Duration, Instant};

use crate::games::chess::board::{sq_file, sq_rank, ChessMove, Color, PieceKind, Position};
use crate::games::Difficulty;
use crate::util::Rng;

const INF: i32 = 100_000;
const MATE_SCORE: i32 = 50_000;

// Piece-square tables from White's perspective (index 0 = a8 .. 63 = h1 for readability).
const PAWN_PST: [i32; 64] = [
     0,  0,  0,  0,  0,  0,  0,  0,
    50, 50, 50, 50, 50, 50, 50, 50,
    10, 10, 20, 30, 30, 20, 10, 10,
     5,  5, 10, 27, 27, 10,  5,  5,
     0,  0,  0, 24, 24,  0,  0,  0,
     5, -5,-10,  0,  0,-10, -5,  5,
     5, 10, 10,-20,-20, 10, 10,  5,
     0,  0,  0,  0,  0,  0,  0,  0,
];

const KNIGHT_PST: [i32; 64] = [
   -50,-40,-30,-30,-30,-30,-40,-50,
   -40,-20,  0,  0,  0,  0,-20,-40,
   -30,  0, 10, 15, 15, 10,  0,-30,
   -30,  5, 15, 20, 20, 15,  5,-30,
   -30,  0, 15, 20, 20, 15,  0,-30,
   -30,  5, 10, 15, 15, 10,  5,-30,
   -40,-20,  0,  5,  5,  0,-20,-40,
   -50,-40,-30,-30,-30,-30,-40,-50,
];

const BISHOP_PST: [i32; 64] = [
   -20,-10,-10,-10,-10,-10,-10,-20,
   -10,  0,  0,  0,  0,  0,  0,-10,
   -10,  0,  5, 10, 10,  5,  0,-10,
   -10,  5,  5, 10, 10,  5,  5,-10,
   -10,  0, 10, 10, 10, 10,  0,-10,
   -10, 10, 10, 10, 10, 10, 10,-10,
   -10,  5,  0,  0,  0,  0,  5,-10,
   -20,-10,-10,-10,-10,-10,-10,-20,
];

const ROOK_PST: [i32; 64] = [
     0,  0,  0,  0,  0,  0,  0,  0,
     5, 10, 10, 10, 10, 10, 10,  5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
     0,  0,  0,  5,  5,  0,  0,  0,
];

const QUEEN_PST: [i32; 64] = [
   -20,-10,-10, -5, -5,-10,-10,-20,
   -10,  0,  0,  0,  0,  0,  0,-10,
   -10,  0,  5,  5,  5,  5,  0,-10,
    -5,  0,  5,  5,  5,  5,  0, -5,
     0,  0,  5,  5,  5,  5,  0, -5,
   -10,  5,  5,  5,  5,  5,  0,-10,
   -10,  0,  5,  0,  0,  0,  0,-10,
   -20,-10,-10, -5, -5,-10,-10,-20,
];

const KING_MG_PST: [i32; 64] = [
   -30,-40,-40,-50,-50,-40,-40,-30,
   -30,-40,-40,-50,-50,-40,-40,-30,
   -30,-40,-40,-50,-50,-40,-40,-30,
   -30,-40,-40,-50,-50,-40,-40,-30,
   -20,-30,-30,-40,-40,-30,-30,-20,
   -10,-20,-20,-20,-20,-20,-20,-10,
    20, 20,  0,  0,  0,  0, 20, 20,
    20, 30, 10,  0,  0, 10, 30, 20,
];

const KING_EG_PST: [i32; 64] = [
   -50,-40,-30,-20,-20,-30,-40,-50,
   -30,-20,-10,  0,  0,-10,-20,-30,
   -30,-10, 20, 30, 30, 20,-10,-30,
   -30,-10, 30, 40, 40, 30,-10,-30,
   -30,-10, 30, 40, 40, 30,-10,-30,
   -30,-10, 20, 30, 30, 20,-10,-30,
   -30,-30,  0,  0,  0,  0,-30,-30,
   -50,-30,-30,-30,-30,-30,-30,-50,
];

#[inline]
fn pst_index(sq: u8, color: Color) -> usize {
    let f = sq_file(sq) as usize;
    let r = sq_rank(sq) as usize;
    match color {
        Color::White => (7 - r) * 8 + f,
        Color::Black => r * 8 + f,
    }
}

/// Static evaluation from the perspective of `pos.side_to_move` (in centipawns).
pub fn evaluate(pos: &Position) -> i32 {
    let mut white_score = 0i32;
    let mut black_score = 0i32;
    let mut non_pawn_material = 0i32;
    let mut white_bishops = 0;
    let mut black_bishops = 0;

    for sq in 0..64u8 {
        let Some(p) = pos.board[sq as usize] else {
            continue;
        };
        if p.kind != PieceKind::Pawn && p.kind != PieceKind::King {
            non_pawn_material += p.kind.value_cp();
        }
        if p.kind == PieceKind::Bishop {
            if p.color == Color::White {
                white_bishops += 1;
            } else {
                black_bishops += 1;
            }
        }
    }

    // Smoothly interpolate king PST between middlegame and endgame.
    let endgame_weight = (1.0 - (non_pawn_material as f32 / 2600.0)).clamp(0.0, 1.0);

    for sq in 0..64u8 {
        let Some(p) = pos.board[sq as usize] else {
            continue;
        };
        let idx = pst_index(sq, p.color);
        let pst = match p.kind {
            PieceKind::Pawn => PAWN_PST[idx],
            PieceKind::Knight => KNIGHT_PST[idx],
            PieceKind::Bishop => BISHOP_PST[idx],
            PieceKind::Rook => ROOK_PST[idx],
            PieceKind::Queen => QUEEN_PST[idx],
            PieceKind::King => {
                ((1.0 - endgame_weight) * KING_MG_PST[idx] as f32
                    + endgame_weight * KING_EG_PST[idx] as f32) as i32
            }
        };
        let val = p.kind.value_cp() + pst;
        if p.color == Color::White {
            white_score += val;
        } else {
            black_score += val;
        }
    }

    if white_bishops >= 2 {
        white_score += 30;
    }
    if black_bishops >= 2 {
        black_score += 30;
    }

    let raw = white_score - black_score;
    match pos.side_to_move {
        Color::White => raw,
        Color::Black => -raw,
    }
}

/// Evaluation always expressed from White's perspective (for the evaluation bar).
pub fn evaluate_white_pov(pos: &Position) -> i32 {
    let e = evaluate(pos);
    match pos.side_to_move {
        Color::White => e,
        Color::Black => -e,
    }
}

pub struct SearchResult {
    pub best_move: Option<ChessMove>,
    /// Score from `pos.side_to_move` perspective in centipawns.
    pub score_cp: i32,
    /// Deepest depth searched completely.
    pub depth: i32,
}

struct SearchState {
    deadline: Instant,
    aborted: bool,
    nodes: u64,
}

impl SearchState {
    fn check_time(&mut self) {
        self.nodes += 1;
        if self.nodes & 1023 == 0 && Instant::now() >= self.deadline {
            self.aborted = true;
        }
    }
}

fn move_order_score(pos: &Position, mv: ChessMove) -> i32 {
    let mut score = 0;
    if let Some(victim) = pos.piece_at(mv.to) {
        let attacker_val = pos.piece_at(mv.from).map(|p| p.kind.value_cp()).unwrap_or(100);
        // MVV-LVA: prioritize capturing high-value pieces with low-value pieces.
        score += 10_000 + victim.kind.value_cp() * 10 - attacker_val;
    } else if mv.is_en_passant {
        score += 10_900;
    }
    if let Some(promo) = mv.promotion {
        score += 9_000 + promo.value_cp();
    }
    if mv.is_castle {
        score += 500;
    }
    // Slight preference for central destinations.
    let f = sq_file(mv.to) as i32;
    let r = sq_rank(mv.to) as i32;
    let center_dist = (f - 3).abs().min((f - 4).abs()) + (r - 3).abs().min((r - 4).abs());
    score += (6 - center_dist) * 5;
    score
}

fn quiescence(pos: &Position, mut alpha: i32, beta: i32, state: &mut SearchState, ply: i32) -> i32 {
    state.check_time();
    if state.aborted {
        return evaluate(pos);
    }

    let stand_pat = evaluate(pos);
    if ply >= 6 {
        return stand_pat;
    }
    if stand_pat >= beta {
        return beta;
    }
    if stand_pat > alpha {
        alpha = stand_pat;
    }

    let mut captures: Vec<ChessMove> = pos
        .generate_legal_moves()
        .into_iter()
        .filter(|m| pos.piece_at(m.to).is_some() || m.is_en_passant || m.promotion.is_some())
        .collect();
    captures.sort_by_key(|&m| -move_order_score(pos, m));

    for mv in captures {
        let next = pos.make_move_unchecked(mv);
        let score = -quiescence(&next, -beta, -alpha, state, ply + 1);
        if state.aborted {
            return alpha;
        }
        if score >= beta {
            return beta;
        }
        if score > alpha {
            alpha = score;
        }
    }
    alpha
}

fn negamax(
    pos: &Position,
    depth: i32,
    mut alpha: i32,
    beta: i32,
    state: &mut SearchState,
    ply: i32,
) -> i32 {
    state.check_time();
    if state.aborted {
        return evaluate(pos);
    }

    let mut moves = pos.generate_legal_moves();
    if moves.is_empty() {
        return if pos.is_in_check(pos.side_to_move) {
            -MATE_SCORE + ply
        } else {
            0
        };
    }

    // Only now: a mate counts even if it comes with the last move of the fifty.
    if ply > 0 {
        if pos.halfmove_clock >= 100 || pos.is_insufficient_material() {
            return 0;
        }
        if let Some(&last_hash) = pos.position_history.last() {
            if pos.position_history.iter().filter(|&&h| h == last_hash).count() >= 3 {
                return 0;
            }
        }
    }

    if depth <= 0 {
        return quiescence(pos, alpha, beta, state, 0);
    }

    moves.sort_by_key(|&m| -move_order_score(pos, m));

    let mut best = -INF;
    for mv in moves {
        let next = pos.make_move_unchecked(mv);
        let score = -negamax(&next, depth - 1, -beta, -alpha, state, ply + 1);
        if state.aborted {
            return best.max(alpha);
        }
        if score > best {
            best = score;
        }
        if score > alpha {
            alpha = score;
        }
        if alpha >= beta {
            break;
        }
    }
    best
}

/// Analyze a position to a target depth and time limit.
pub fn analyze_position(pos: &Position, max_depth: i32, time_limit_ms: u64) -> SearchResult {
    let mut moves = pos.generate_legal_moves();
    if moves.is_empty() {
        let score = if pos.is_in_check(pos.side_to_move) {
            -MATE_SCORE
        } else {
            0
        };
        return SearchResult {
            best_move: None,
            score_cp: score,
            depth: max_depth,
        };
    }

    moves.sort_by_key(|&m| -move_order_score(pos, m));
    let start = Instant::now();
    let mut state = SearchState {
        // Depth 1 takes a moment and always completes: without it there is no score to return.
        deadline: start + Duration::from_secs(3600),
        aborted: false,
        nodes: 0,
    };

    let mut best_move = moves[0];
    let mut best_score = -INF;
    let mut reached = 0;

    // Iterative deepening keeps the best complete depth if time expires.
    for depth in 1..=max_depth {
        if depth == 2 {
            state.deadline = start + Duration::from_millis(time_limit_ms);
        }
        let mut iter_best_move = moves[0];
        let mut iter_best_score = -INF;
        let mut alpha = -INF;
        let beta = INF;

        for &mv in &moves {
            let next = pos.make_move_unchecked(mv);
            let score = -negamax(&next, depth - 1, -beta, -alpha, &mut state, 1);
            if state.aborted {
                break;
            }
            if score > iter_best_score {
                iter_best_score = score;
                iter_best_move = mv;
            }
            if score > alpha {
                alpha = score;
            }
        }

        if !state.aborted {
            best_move = iter_best_move;
            best_score = iter_best_score;
            reached = depth;
            // Move best move to front for next iteration.
            if let Some(idx) = moves.iter().position(|&m| m == best_move) {
                moves.swap(0, idx);
            }
            if best_score >= MATE_SCORE - 10 {
                break;
            }
        } else {
            break;
        }
    }

    SearchResult {
        best_move: Some(best_move),
        score_cp: best_score,
        depth: reached,
    }
}

/// Choose an AI move tuned for the requested difficulty level.
pub fn choose_move(pos: &Position, difficulty: Difficulty) -> Option<ChessMove> {
    let mut moves = pos.generate_legal_moves();
    if moves.len() <= 1 {
        return moves.pop();
    }

    match difficulty {
        Difficulty::Novice => {
            // Depth-1 scoring with controlled randomness so beginners can learn and win.
            let mut scored: Vec<(ChessMove, i32)> = moves
                .drain(..)
                .map(|mv| {
                    let next = pos.make_move_unchecked(mv);
                    let score = if next.is_in_check(next.side_to_move)
                        && next.generate_legal_moves().is_empty()
                    {
                        MATE_SCORE
                    } else {
                        -evaluate(&next)
                    };
                    (mv, score)
                })
                .collect();
            scored.sort_by_key(|&(_, s)| -s);
            if scored[0].1 >= MATE_SCORE - 10 {
                return Some(scored[0].0);
            }
            let top_k = scored.len().min(4);
            let mut rng = Rng::from_entropy();
            let pick = if rng.gen_range(100) < 55 {
                0
            } else {
                rng.gen_range(top_k)
            };
            Some(scored[pick].0)
        }
        Difficulty::Club => analyze_position(pos, 2, 180).best_move,
        Difficulty::Tactical => analyze_position(pos, 3, 300).best_move,
        Difficulty::Master => analyze_position(pos, 4, 480).best_move,
    }
}

pub fn format_eval_score(score_white_cp: i32) -> String {
    if score_white_cp.abs() >= MATE_SCORE - 100 {
        let plies = (MATE_SCORE - score_white_cp.abs()).max(1);
        let moves = (plies + 1) / 2;
        if score_white_cp > 0 {
            format!("+M{moves}")
        } else {
            format!("-M{moves}")
        }
    } else {
        format!("{:+.1}", score_white_cp as f32 / 100.0)
    }
}

/// If the score means the side it belongs to forces mate, in how many of its moves.
pub fn mate_in(score_cp: i32) -> Option<i32> {
    (score_cp >= MATE_SCORE - 100).then(|| ((MATE_SCORE - score_cp + 1) / 2).max(1))
}
