//! Names the concrete reason a move wins material, so the coach can explain it.
//!
//! Every `Tactic` is confirmed by playing it out: no answer may save the material. A pattern that
//! looks like a fork but wins nothing is not reported.

use super::ai;
use super::board::{sq_file, sq_index, sq_rank, ChessMove, Color, PieceKind, Position};

/// Material (in centipawns) that must change hands before it is worth telling the player.
/// Slightly under a pawn.
pub const WORTH_TELLING: i32 = 80;

/// Positions examined before giving up on proving a tactic. An unproven tactic is not reported.
const PROOF_BUDGET: u32 = 20_000;

/// A piece standing on a square.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placed {
    pub kind: PieceKind,
    pub sq: u8,
}

/// How a move wins material. "Victim" pieces belong to the side that suffers the move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tactic {
    /// Takes a piece at once. `defended` tells whether the capture can be answered.
    Capture { by: Placed, victim: Placed, defended: bool },
    /// Attacks two pieces at the same time. The king, if attacked, comes first.
    Fork { by: Placed, targets: [Placed; 2] },
    /// Wins material thanks to a piece that cannot leave the line of its king. It may still move
    /// along that line, or be exchanged.
    Pin { victim: Placed },
    /// Attacks a piece that has to step aside and expose the one behind.
    Skewer { front: Placed, behind: Placed },
    /// Opens the line of the piece behind the one that moves.
    Discovered { by: Placed, victim: Placed },
    /// Wins a piece in some way that has no simple name.
    Wins { victim: Placed },
}

fn placed(pos: &Position, sq: u8) -> Option<Placed> {
    pos.piece_at(sq).map(|p| Placed { kind: p.kind, sq })
}

/// Where the piece captured by `mv` stands. Differs from `mv.to` only for en passant.
fn victim_square(mv: ChessMove) -> u8 {
    if mv.is_en_passant {
        sq_index(sq_file(mv.to), sq_rank(mv.from))
    } else {
        mv.to
    }
}

pub fn captured_piece(pos: &Position, mv: ChessMove) -> Option<Placed> {
    placed(pos, victim_square(mv))
}

fn captured_value(pos: &Position, mv: ChessMove) -> i32 {
    captured_piece(pos, mv).map_or(0, |p| p.kind.value_cp())
}

/// What `mv` wins once all sensible recaptures on its square are played, using legal moves only
/// (so pinned defenders do not count).
pub fn exchange_gain(pos: &Position, mv: ChessMove) -> i32 {
    let next = pos.make_move_unchecked(mv);
    let answer = cheapest_capture_on(&next, mv.to).map_or(0, |m| exchange_gain(&next, m).max(0));
    immediate_gain(pos, mv) - answer
}

fn cheapest_capture_on(pos: &Position, sq: u8) -> Option<ChessMove> {
    pos.generate_legal_moves()
        .into_iter()
        .filter(|m| m.to == sq && matches!(m.promotion, None | Some(PieceKind::Queen)))
        .min_by_key(|m| pos.piece_at(m.from).map_or(0, |p| p.kind.value_cp()))
}

/// Whether the side to move can take the piece on `sq`, also in passing.
pub fn can_be_captured(pos: &Position, sq: u8) -> bool {
    pos.generate_legal_moves().into_iter().any(|m| victim_square(m) == sq)
}

/// Whether the side to move can take the piece on `sq` without being captured back.
pub fn can_be_captured_for_free(pos: &Position, sq: u8) -> bool {
    pos.generate_legal_moves().into_iter().filter(|m| victim_square(*m) == sq).any(|m| {
        cheapest_capture_on(&pos.make_move_unchecked(m), m.to).is_none()
    })
}

/// What `mv` adds to the side that plays it: the piece it takes and the one it promotes to.
pub fn immediate_gain(pos: &Position, mv: ChessMove) -> i32 {
    let promoted = mv.promotion.map_or(0, |k| k.value_cp() - PieceKind::Pawn.value_cp());
    captured_value(pos, mv) + promoted
}

/// Whether the piece on `from` attacks `to` (whatever stands there).
pub fn attacks(pos: &Position, from: u8, to: u8) -> bool {
    let Some(piece) = pos.piece_at(from) else {
        return false;
    };
    let df = sq_file(to) as i32 - sq_file(from) as i32;
    let dr = sq_rank(to) as i32 - sq_rank(from) as i32;
    let straight = (df == 0) != (dr == 0);
    let diagonal = df != 0 && df.abs() == dr.abs();
    let on_line = match piece.kind {
        PieceKind::Pawn => {
            return df.abs() == 1 && dr == if piece.color == Color::White { 1 } else { -1 }
        }
        PieceKind::Knight => return df.abs() * dr.abs() == 2,
        PieceKind::King => return df.abs().max(dr.abs()) == 1,
        PieceKind::Bishop => diagonal,
        PieceKind::Rook => straight,
        PieceKind::Queen => straight || diagonal,
    };
    on_line && between(from, to).all(|s| pos.piece_at(s).is_none())
}

/// Squares strictly between two squares on the same line; empty if they share none.
fn between(a: u8, b: u8) -> impl Iterator<Item = u8> {
    let df = sq_file(b) as i32 - sq_file(a) as i32;
    let dr = sq_rank(b) as i32 - sq_rank(a) as i32;
    let aligned = df == 0 || dr == 0 || df.abs() == dr.abs();
    let steps = if aligned { df.abs().max(dr.abs()) } else { 0 };
    (1..steps).map(move |i| {
        let f = sq_file(a) as i32 + df.signum() * i;
        let r = sq_rank(a) as i32 + dr.signum() * i;
        sq_index(f as u8, r as u8)
    })
}

fn material(pos: &Position, color: Color) -> i32 {
    pos.board
        .iter()
        .flatten()
        .filter(|p| p.kind != PieceKind::King)
        .map(|p| if p.color == color { p.kind.value_cp() } else { -p.kind.value_cp() })
        .sum()
}

/// Material balance for the side to move once nobody has a capture left worth making. Catches
/// the piece the opponent takes in return somewhere else on the board.
/// Meaningless once `budget` reaches zero.
fn settled_material(pos: &Position, mut alpha: i32, beta: i32, budget: &mut u32) -> i32 {
    *budget = budget.saturating_sub(1);
    let stand = material(pos, pos.side_to_move);
    if stand >= beta || *budget == 0 {
        return stand;
    }
    alpha = alpha.max(stand);
    let mut captures = pos.generate_legal_moves();
    captures.retain(|m| match m.promotion {
        Some(kind) => kind == PieceKind::Queen,
        None => captured_piece(pos, *m).is_some(),
    });
    captures.sort_by_key(|m| -captured_value(pos, *m));
    for mv in captures {
        let score = -settled_material(&pos.make_move_unchecked(mv), -beta, -alpha, budget);
        if score >= beta {
            return score;
        }
        alpha = alpha.max(score);
    }
    alpha
}

/// Whether every answer in `after` leaves the other side a continuation that keeps at least
/// `target` in material. `false` too if that takes more than `PROOF_BUDGET` to find out.
fn forces_material(after: &Position, target: i32) -> bool {
    let mut budget = PROOF_BUDGET;
    after.generate_legal_moves().into_iter().all(|answer| {
        let answered = after.make_move_unchecked(answer);
        let mut follows = answered.generate_legal_moves();
        follows.sort_by_key(|m| -captured_value(&answered, *m));
        follows.into_iter().any(|follow| {
            let next = answered.make_move_unchecked(follow);
            -settled_material(&next, -target, 1 - target, &mut budget) >= target && budget > 0
        })
    })
}

/// Pieces of the side to move that a piece on `by` attacks and really threatens: the king, anything
/// worth more than the attacker, or anything left without a defender. Most valuable first.
fn threatened_by(pos: &Position, by: u8) -> Vec<Placed> {
    let victim = pos.side_to_move;
    let Some(attacker) = placed(pos, by) else {
        return Vec::new();
    };
    let mut targets: Vec<Placed> = (0..64u8)
        .filter(|&s| pos.piece_at(s).is_some_and(|p| p.color == victim) && attacks(pos, by, s))
        .filter_map(|s| placed(pos, s))
        .filter(|t| {
            t.kind.value_cp() > attacker.kind.value_cp() || !pos.square_attacked_by(t.sq, victim)
        })
        .collect();
    targets.sort_by_key(|t| -t.kind.value_cp());
    targets
}

/// Whether the piece on `by` threatens two pieces at once, and not just pawns.
pub fn is_double_attack(pos: &Position, by: u8) -> bool {
    let targets = threatened_by(pos, by);
    targets.len() > 1 && targets.iter().any(|t| t.kind != PieceKind::Pawn)
}

/// Pairs of enemy pieces on a line of the piece on `by`: the one it attacks, and the one that
/// would be attacked if the first were not there.
pub fn lined_up(pos: &Position, by: u8) -> Vec<(Placed, Placed)> {
    let Some(me) = pos.piece_at(by).map(|p| p.color) else {
        return Vec::new();
    };
    let enemies: Vec<Placed> = (0..64u8)
        .filter(|&s| pos.piece_at(s).is_some_and(|p| p.color != me))
        .filter_map(|s| placed(pos, s))
        .collect();
    let mut pairs = Vec::new();
    for front in enemies.iter().filter(|f| attacks(pos, by, f.sq)) {
        let mut without = pos.clone();
        without.board[front.sq as usize] = None;
        for behind in &enemies {
            if between(by, behind.sq).any(|s| s == front.sq) && attacks(&without, by, behind.sq) {
                pairs.push((*front, *behind));
            }
        }
    }
    pairs
}

/// Whether `mv` uncovers the attack of another piece on something worth more than a pawn.
pub fn opens_a_line(pos: &Position, mv: ChessMove) -> bool {
    let after = pos.make_move_unchecked(mv);
    let me = pos.side_to_move;
    let of = |color: Color| {
        (0..64u8).filter(|&s| after.piece_at(s).is_some_and(|p| p.color == color)).collect::<Vec<_>>()
    };
    let targets = of(me.opposite());
    of(me).into_iter().filter(|&s| s != mv.to).any(|s| {
        targets.iter().any(|&t| {
            after.piece_at(t).is_some_and(|p| p.kind != PieceKind::Pawn)
                && attacks(&after, s, t)
                && between(s, t).any(|b| b == mv.from)
        })
    })
}

/// Explains how `mv` wins material for the side to move in `pos`, if it does.
pub fn find_tactic(pos: &Position, mv: ChessMove) -> Option<Tactic> {
    let me = pos.side_to_move;
    let after = pos.make_move_unchecked(mv);
    if let Some(victim) = captured_piece(pos, mv) {
        if exchange_gain(pos, mv) >= WORTH_TELLING {
            let defended = cheapest_capture_on(&after, mv.to).is_some();
            return Some(Tactic::Capture { by: placed(pos, mv.from)?, victim, defended });
        }
    }

    // Play it out: the best answer, then the best continuation, which must be a winning capture.
    let answer = ai::analyze_position(&after, 3, 1_000).best_move?;
    let answered = after.make_move_unchecked(answer);
    let follow = ai::analyze_position(&answered, 2, 500).best_move?;
    let victim = captured_piece(&answered, follow)?;
    if exchange_gain(&answered, follow) < WORTH_TELLING
        || !forces_material(&after, material(pos, me) + WORTH_TELLING)
    {
        return None;
    }
    // The victim as it stood right after `mv`, before the answer.
    let was_at = if answer.to == victim.sq { answer.from } else { victim.sq };
    let victim = placed(&after, was_at).filter(|v| v.kind == victim.kind)?;

    let by = placed(&after, mv.to)?;
    if follow.from == mv.to {
        let targets = threatened_by(&after, mv.to);
        // Two pawns hit at once are no double attack worth the name.
        let only_pawns = targets.iter().all(|t| t.kind == PieceKind::Pawn);
        if targets.contains(&victim) && !only_pawns {
            if let Some(&other) = targets.iter().find(|t| **t != victim) {
                let pair = if other.kind.value_cp() >= victim.kind.value_cp() {
                    [other, victim]
                } else {
                    [victim, other]
                };
                return Some(Tactic::Fork { by, targets: pair });
            }
        }
        // Skewer: the victim was hidden behind a more valuable piece that had to move.
        let hidden: Vec<u8> =
            between(mv.to, victim.sq).filter(|&s| after.piece_at(s).is_some()).collect();
        if let [front] = hidden[..] {
            let front = placed(&after, front)?;
            let is_theirs = after.piece_at(front.sq).is_some_and(|p| p.color != me);
            if is_theirs
                && answer.from == front.sq
                && attacks(&after, mv.to, front.sq)
                && attacks(&answered, mv.to, victim.sq)
                && front.kind.value_cp() > victim.kind.value_cp()
            {
                return Some(Tactic::Skewer { front, behind: victim });
            }
        }
    }
    if attacks(&after, mv.to, victim.sq) && pinned_by(&after, victim.sq, mv.to) {
        return Some(Tactic::Pin { victim });
    }
    // Discovered: a piece that did not move now attacks the victim or the king through the
    // square just vacated.
    let king = pos.king_square(me.opposite())?;
    for s in 0..64u8 {
        let mine = s != mv.to && after.piece_at(s).is_some_and(|p| p.color == me);
        if !mine {
            continue;
        }
        let opened = |target: u8| {
            attacks(&after, s, target) && between(s, target).any(|b| b == mv.from)
        };
        if (opened(victim.sq) && follow.from == s)
            || (opened(king) && follow.from == mv.to && attacks(&after, mv.to, victim.sq))
        {
            return Some(Tactic::Discovered { by: placed(&after, s)?, victim });
        }
    }
    // With no pattern to point at, a mere pawn teaches little and is often won back later.
    (victim.kind != PieceKind::Pawn).then_some(Tactic::Wins { victim })
}

/// Whether the piece on `sq` cannot leave the line of `by` without exposing its king to it.
fn pinned_by(pos: &Position, sq: u8, by: u8) -> bool {
    let Some(piece) = pos.piece_at(sq).filter(|p| p.kind != PieceKind::King) else {
        return false;
    };
    let Some(king) = pos.king_square(piece.color) else {
        return false;
    };
    if piece.kind == PieceKind::Pawn && sq_file(sq) == sq_file(king) {
        return false; // It can still advance.
    }
    let mut without = pos.clone();
    without.board[sq as usize] = None;
    between(by, king).any(|s| s == sq) && attacks(&without, by, king)
}
