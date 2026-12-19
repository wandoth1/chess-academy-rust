//! Checks that every chess lesson teaches something TRUE, not merely that its moves are legal.
//!
//! `every_chess_lesson_claim_holds` matches on the lesson id and has no silent default, so a new
//! lesson fails the suite until its claims are written down here.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::games::checkers::{checkers_lessons, CheckersColor};
use crate::games::chess::academy::{all_lessons, ChessLesson};
use crate::games::chess::board::{
    parse_sq, sq_file, sq_rank, ChessMove, Color, GameStatus, PieceKind, Position,
};
use crate::games::chess::coach;
use crate::games::chinese_checkers::cc_lessons;
use crate::games::go::go_lessons;
use crate::games::gomoku::{gomoku_lessons, GomokuStatus, GomokuStone};
use crate::i18n::Lang;

struct Played {
    before: Position,
    mv: ChessMove,
    after: Position,
}

/// Replays the player's moves of a lesson, applying the scripted replies in between.
fn replay(lesson: &ChessLesson) -> Vec<Played> {
    let mut pos = Position::from_fen(lesson.fen).expect("valid FEN");
    let mut out = Vec::new();
    for step in lesson.steps {
        let mv = pos.find_legal_move_uci(step.expected_uci).expect("legal lesson move");
        let after = pos.make_move_unchecked(mv);
        out.push(Played { before: pos, mv, after: after.clone() });
        pos = match step.auto_reply_uci {
            Some(reply) => {
                let r = after.find_legal_move_uci(reply).expect("legal scripted reply");
                after.make_move_unchecked(r)
            }
            None => after,
        };
    }
    out
}

fn sq(name: &str) -> u8 {
    parse_sq(name).expect("square name")
}

fn is_dark(square: u8) -> bool {
    (sq_file(square) + sq_rank(square)).is_multiple_of(2)
}

/// Whether the piece standing on `from` attacks `to`.
fn attacks(pos: &Position, from: &str, to: &str) -> bool {
    let (from, to) = (sq(from), sq(to));
    let piece = pos.piece_at(from).expect("attacker present");
    let df = sq_file(to) as i32 - sq_file(from) as i32;
    let dr = sq_rank(to) as i32 - sq_rank(from) as i32;
    let straight = (df == 0) != (dr == 0);
    let diagonal = df != 0 && df.abs() == dr.abs();
    let clear = || {
        let n = df.abs().max(dr.abs());
        (1..n).all(|i| {
            let f = sq_file(from) as i32 + df.signum() * i;
            let r = sq_rank(from) as i32 + dr.signum() * i;
            pos.piece_at((r * 8 + f) as u8).is_none()
        })
    };
    match piece.kind {
        PieceKind::Pawn => df.abs() == 1 && dr == if piece.color == Color::White { 1 } else { -1 },
        PieceKind::Knight => df.abs() * dr.abs() == 2,
        PieceKind::King => df.abs().max(dr.abs()) == 1,
        PieceKind::Bishop => diagonal && clear(),
        PieceKind::Rook => straight && clear(),
        PieceKind::Queen => (straight || diagonal) && clear(),
    }
}

fn kind_at(pos: &Position, name: &str) -> Option<PieceKind> {
    pos.piece_at(sq(name)).map(|p| p.kind)
}

fn captured(p: &Played) -> Option<PieceKind> {
    p.before.piece_at(p.mv.to).map(|x| x.kind)
}

fn opponent_can_capture_on(p: &Played, name: &str) -> bool {
    p.after.generate_legal_moves().iter().any(|m| m.to == sq(name))
}

fn is_mate(p: &Played) -> bool {
    p.after.game_status() == GameStatus::Checkmate(Color::White)
}

fn gives_check(p: &Played) -> bool {
    p.after.is_in_check(p.after.side_to_move)
}

fn opening_name(lesson: &ChessLesson, prefix: &[&str]) -> &'static str {
    let mut uci: Vec<String> = prefix.iter().map(|s| s.to_string()).collect();
    for step in lesson.steps {
        uci.push(step.expected_uci.to_string());
        uci.extend(step.auto_reply_uci.map(str::to_string));
    }
    coach::recognize_opening(&uci).expect("known opening").name.en
}

// --- King + pawn vs king, solved exhaustively -------------------------------

/// (white king, black king, pawn, white to move)
type Kpk = (u8, u8, u8, bool);

fn king_steps(k: u8) -> impl Iterator<Item = u8> {
    let (f, r) = (sq_file(k) as i32, sq_rank(k) as i32);
    (-1..=1)
        .flat_map(move |df| (-1..=1).map(move |dr| (f + df, r + dr)))
        .filter(move |&(nf, nr)| (nf, nr) != (f, r) && (0..8).contains(&nf) && (0..8).contains(&nr))
        .map(|(nf, nr)| (nr * 8 + nf) as u8)
}

fn near(a: u8, b: u8) -> bool {
    (sq_file(a) as i32 - sq_file(b) as i32).abs() <= 1
        && (sq_rank(a) as i32 - sq_rank(b) as i32).abs() <= 1
}

fn pawn_hits(p: u8, target: u8) -> bool {
    sq_rank(target) == sq_rank(p) + 1 && (sq_file(target) as i32 - sq_file(p) as i32).abs() == 1
}

/// Every position White wins by promoting to a queen that Black cannot capture at once.
fn kpk_wins() -> &'static HashMap<Kpk, ()> {
    static WINS: OnceLock<HashMap<Kpk, ()>> = OnceLock::new();
    WINS.get_or_init(|| {
        let mut won = vec![false; 64 * 64 * 64 * 2];
        let idx = |(wk, bk, p, w): Kpk| {
            ((wk as usize * 64 + bk as usize) * 64 + p as usize) * 2 + w as usize
        };
        let mut all = Vec::new();
        for wk in 0..64u8 {
            for bk in (0..64u8).filter(|&bk| !near(wk, bk)) {
                for p in (8..56u8).filter(|&p| p != wk && p != bk) {
                    all.push((wk, bk, p, false));
                    if !pawn_hits(p, bk) {
                        all.push((wk, bk, p, true));
                    }
                }
            }
        }
        loop {
            let mut changed = false;
            for &s in &all {
                if won[idx(s)] {
                    continue;
                }
                let (wk, bk, p, white) = s;
                let win = if white {
                    let ahead = p + 8;
                    let free = ahead != wk && ahead != bk;
                    let push = free
                        && if sq_rank(ahead) == 7 {
                            !near(bk, ahead) || near(wk, ahead)
                        } else {
                            won[idx((wk, bk, ahead, false))]
                                || (sq_rank(p) == 1
                                    && ahead + 8 != wk
                                    && ahead + 8 != bk
                                    && won[idx((wk, bk, ahead + 8, false))])
                        };
                    push || king_steps(wk)
                        .any(|k| k != p && !near(k, bk) && won[idx((k, bk, p, false))])
                } else {
                    let mut moves = king_steps(bk)
                        .filter(|&k| !near(k, wk) && !pawn_hits(p, k))
                        .peekable();
                    moves.peek().is_some() && moves.all(|k| k != p && won[idx((wk, k, p, true))])
                };
                if win {
                    won[idx(s)] = true;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        all.into_iter().filter(|&s| won[idx(s)]).map(|s| (s, ())).collect()
    })
}

/// Whether a king-and-pawn position is a win for White. A pawn already promoted counts as won only
/// if the new queen cannot be captured.
fn kpk_is_win(pos: &Position) -> bool {
    let wk = pos.king_square(Color::White).unwrap();
    let bk = pos.king_square(Color::Black).unwrap();
    let pawn = (0..64u8).find(|&s| pos.piece_at(s).map(|p| p.kind) == Some(PieceKind::Pawn));
    match pawn {
        Some(p) => kpk_wins().contains_key(&(wk, bk, p, pos.side_to_move == Color::White)),
        None => {
            let queen = (0..64u8)
                .find(|&s| pos.piece_at(s).map(|p| p.kind) == Some(PieceKind::Queen))
                .expect("queen after promotion");
            !pos.generate_legal_moves().iter().any(|m| m.to == queen)
        }
    }
}

#[test]
fn kpk_solver_agrees_with_textbook_positions() {
    // Same position, opposite side to move: the textbook example of the opposition.
    let black_to_move = Position::from_fen("8/4k3/8/4K3/4P3/8/8/8 b - - 0 1").unwrap();
    let white_to_move = Position::from_fen("8/4k3/8/4K3/4P3/8/8/8 w - - 0 1").unwrap();
    assert!(kpk_is_win(&black_to_move));
    assert!(!kpk_is_win(&white_to_move));
    // A rook pawn with the defender in the corner is always a draw.
    let rook_pawn = Position::from_fen("k7/8/1K6/P7/8/8/8/8 w - - 0 1").unwrap();
    assert!(!kpk_is_win(&rook_pawn));
}

// --- Claims -----------------------------------------------------------------

#[test]
fn every_chess_lesson_starts_from_a_legal_position() {
    for l in all_lessons() {
        let pos = Position::from_fen(l.fen).unwrap();
        assert!(
            !pos.is_in_check(pos.side_to_move.opposite()),
            "Lesson '{}' starts with the opponent already in check",
            l.id
        );
    }
}

#[test]
fn every_chess_lesson_claim_holds() {
    for l in all_lessons() {
        let p = replay(l);
        let last = p.last().unwrap();
        match l.id {
            "mov_pawn_ep" => {
                assert!(last.mv.is_en_passant);
                assert!(last.after.piece_at(sq("d5")).is_none());
            }
            "mov_knight_fork" => {
                assert!(attacks(&p[0].after, "c7", "e8") && attacks(&p[0].after, "c7", "a8"));
                assert!(gives_check(&p[0]) && !opponent_can_capture_on(&p[0], "c7"));
                assert_eq!(captured(&p[1]), Some(PieceKind::Rook));
            }
            "mov_bishop_diag" => {
                assert!(is_dark(last.mv.from), "text says dark-squared bishop");
                assert_eq!(captured(last), Some(PieceKind::Rook));
                assert!(!opponent_can_capture_on(last, "h8"), "text says undefended rook");
            }
            "mov_rook_file" | "end_back_rank" => {
                assert!(is_mate(last));
                for pawn in ["f7", "g7", "h7"] {
                    assert_eq!(kind_at(&last.after, pawn), Some(PieceKind::Pawn));
                }
            }
            "mov_queen_coord" => {
                assert!(is_mate(last) && attacks(&last.after, "f6", "g7"));
            }
            "mov_castling" => {
                assert!(last.mv.is_castle);
                assert_eq!(kind_at(&last.after, "f1"), Some(PieceKind::Rook));
            }
            "open_italian" => {
                assert_eq!(opening_name(l, &[]), "Italian Game");
                assert!(attacks(&p[1].after, "f3", "e5") && attacks(&last.after, "c4", "f7"));
            }
            "open_ruy_lopez" => {
                assert!(opening_name(l, &[]).starts_with("Ruy Lopez"));
                assert!(attacks(&last.after, "b5", "c6") && attacks(&last.after, "c6", "e5"));
            }
            "open_sicilian" => {
                assert_eq!(opening_name(l, &["e2e4"]), "Sicilian Defense");
                assert!(attacks(&last.after, "d6", "e5"));
                assert!(!is_dark(sq("c8")) && attacks(&last.after, "c8", "g4"));
            }
            "open_queens_gambit" => {
                assert_eq!(opening_name(l, &[]), "Queen's Gambit");
                assert!(attacks(&last.after, "c4", "d5"));
            }
            "open_london" => {
                assert_eq!(opening_name(l, &[]), "London System");
                assert!(is_dark(sq("f4")) && kind_at(&last.after, "f4") == Some(PieceKind::Bishop));
            }
            "open_french" => {
                assert_eq!(opening_name(l, &["e2e4"]), "French Defense");
                assert!(attacks(&last.after, "d5", "e4") && attacks(&last.after, "e6", "d5"));
            }
            "end_ladder_mate" => assert!(is_mate(last) && attacks(&last.after, "g7", "e7")),
            "end_kq_mate" => {
                assert!(is_mate(last));
                for s in ["f7", "g7", "h7"] {
                    assert!(attacks(&last.after, "g6", s));
                }
            }
            "end_pawn_promo" => {
                let too_early = p[0].before.find_legal_move_uci("d7d8q").unwrap();
                let blunder = p[0].before.make_move_unchecked(too_early);
                assert!(!kpk_is_win(&blunder), "text says promoting at once only draws");
                assert!(attacks(&p[0].after, "c7", "d8") && kpk_is_win(&p[0].after));
                assert_eq!(last.mv.promotion, Some(PieceKind::Queen));
                assert!(attacks(&last.after, "c7", "d8") && kpk_is_win(&last.after));
            }
            "end_opposition" => {
                let wk = p[0].after.king_square(Color::White).unwrap();
                let bk = p[0].after.king_square(Color::Black).unwrap();
                assert_eq!(sq_file(wk), sq_file(bk), "kings must face each other");
                assert_eq!(sq_rank(bk) - sq_rank(wk), 2, "with one square between them");
                for step in &p {
                    let winning: Vec<String> = step
                        .before
                        .generate_legal_moves()
                        .into_iter()
                        .filter(|&m| kpk_is_win(&step.before.make_move_unchecked(m)))
                        .map(|m| m.to_uci())
                        .collect();
                    assert!(winning.contains(&step.mv.to_uci()), "{winning:?}");
                }
            }
            "tac_fork" => {
                assert!(attacks(&p[0].after, "d6", "e8") && attacks(&p[0].after, "d6", "c8"));
                assert!(!opponent_can_capture_on(&p[0], "d6"));
                assert_eq!(captured(&p[1]), Some(PieceKind::Queen));
            }
            "tac_pin" => {
                let knight_moves = |pos: &Position| {
                    pos.generate_legal_moves().iter().filter(|m| m.from == sq("c6")).count()
                };
                let mut black_first = p[0].before.clone();
                black_first.side_to_move = Color::Black;
                assert!(knight_moves(&black_first) > 0, "must not be pinned beforehand");
                assert_eq!(knight_moves(&p[0].after), 0, "the bishop must create the pin");
                assert_eq!(knight_moves(&last.after), 0, "and it must still hold");
                assert!(attacks(&last.after, "d5", "c6"));
                for reply in last.after.generate_legal_moves() {
                    let next = last.after.make_move_unchecked(reply);
                    let wins_it = next.generate_legal_moves().iter().any(|m| {
                        next.piece_at(m.to).map(|x| x.kind) == Some(PieceKind::Knight)
                    });
                    assert!(wins_it, "text says the knight is lost, but {} saves it", reply.to_uci());
                }
            }
            "tac_skewer" => {
                assert!(gives_check(&p[0]) && !opponent_can_capture_on(&p[0], "a8"));
                assert_eq!(captured(&p[1]), Some(PieceKind::Queen));
            }
            "tac_mate_in_1" => assert!(is_mate(last) && attacks(&last.after, "c4", "f7")),
            "tac_discovered" => {
                assert!(attacks(&p[0].after, "e1", "e8") && attacks(&p[0].after, "c6", "b8"));
                assert!(!attacks(&p[0].after, "c6", "e8"), "the check must come from the rook");
                assert!(!opponent_can_capture_on(&p[0], "c6"));
                assert_eq!(captured(&p[1]), Some(PieceKind::Queen));
            }
            other => panic!("Lesson '{other}' has no claim check; add one here"),
        }
    }
}

/// Spanish lesson text must use Spanish piece letters (C, A, T, D, R), never N, B, Q or K.
#[test]
fn spanish_lessons_use_spanish_notation() {
    for l in all_lessons() {
        let mut texts = vec![l.title, l.summary, l.principle];
        for s in l.steps {
            texts.extend([s.explanation, s.hint]);
        }
        for t in texts {
            let words = t.get(Lang::Es).split(|c: char| !c.is_ascii_alphanumeric() && c != '=');
            for w in words {
                let b = w.as_bytes();
                let promotes = ["=Q", "=N", "=B"].iter().any(|x| w.ends_with(x));
                let moves = b.len() >= 3
                    && b"NBQK".contains(&b[0])
                    && b[b.len() - 1].is_ascii_digit()
                    && b[b.len() - 2].is_ascii_lowercase();
                assert!(!promotes && !moves, "'{w}' in lesson '{}'", l.id);
            }
        }
    }
}

#[test]
fn other_games_lesson_claims_hold() {
    for l in checkers_lessons() {
        let board = (l.board_setup)();
        let mv = board
            .legal_moves()
            .into_iter()
            .find(|m| m.from() == l.expected_from && m.to() == l.expected_to)
            .unwrap();
        let taken = board.piece_count(CheckersColor::Cream)
            - board.apply_move(&mv).piece_count(CheckersColor::Cream);
        let (r, c) = l.expected_to;
        let crowned = board.apply_move(&mv).cells[r][c].unwrap().is_king;
        match l.id {
            "chk_diag" => assert_eq!((taken, l.expected_to), (0, (4, 3))),
            "chk_capture" => assert_eq!(taken, 1),
            "chk_multijump" => assert_eq!(taken, 2),
            "chk_king" => assert!(crowned),
            other => panic!("Checkers lesson '{other}' has no claim check"),
        }
    }

    for l in cc_lessons() {
        let board = (l.setup)();
        let find = |from, to| {
            board.legal_moves_from(from).into_iter().find(|m| m.to() == to).unwrap()
        };
        let mv = find(l.expected_from, l.expected_to);
        let hops = mv.path.len() - 1;
        match l.id {
            "cc_single_hop" => assert!(mv.is_jump() && hops == 1),
            "cc_chain_jump" => assert!(mv.is_jump() && hops == 3),
            "cc_bridge" => {
                let mut next = board.apply_move(&mv);
                next.turn = board.turn;
                let chain = next.legal_moves_from(l.expected_to);
                assert!(chain.iter().any(|m| m.path.len() > 2), "must set up a chain jump");
            }
            other => panic!("Chinese Checkers lesson '{other}' has no claim check"),
        }
    }

    for l in go_lessons() {
        let board = (l.setup)();
        let (r, c) = l.expected;
        let after = board.play(r, c).unwrap();
        match l.id {
            "go_atari" => assert_eq!(after.black_captures, 1),
            "go_capture_group" => assert_eq!(after.black_captures, 2),
            "go_escape" => {
                assert_eq!(board.group_and_liberties(4, 4).1.len(), 1);
                assert_eq!(after.group_and_liberties(4, 4).1.len(), 3);
            }
            "go_two_eyes" => {
                let stones = after.cells.iter().flatten().filter(|s| **s == Some(board.turn)).count();
                assert_eq!(after.group_and_liberties(r, c).0.len(), stones, "one single group");
                assert!(after.play(0, 0).is_err() && after.play(0, 2).is_err(), "two real eyes");
            }
            other => panic!("Go lesson '{other}' has no claim check"),
        }
    }

    for l in gomoku_lessons() {
        let board = (l.setup)();
        let (r, c) = l.expected;
        let after = board.play(r, c).unwrap();
        // Empty points where `color` would make an open four, per direction handled by the engine.
        let wins_for = |b: &crate::games::gomoku::GomokuBoard, color| {
            let mut n = 0;
            for r in 0..15 {
                for c in 0..15 {
                    if b.cells[r][c].is_none() {
                        let mut t = b.clone();
                        t.cells[r][c] = Some(color);
                        n += matches!(t.status(), GomokuStatus::Won { .. }) as usize;
                    }
                }
            }
            n
        };
        let open_four_points = |b: &crate::games::gomoku::GomokuBoard| {
            let mut pts = Vec::new();
            for r in 0..15 {
                for c in 0..15 {
                    if b.cells[r][c].is_none() {
                        let mut t = b.clone();
                        t.cells[r][c] = Some(GomokuStone::Black);
                        if wins_for(&t, GomokuStone::Black) >= 2 {
                            pts.push((r, c));
                        }
                    }
                }
            }
            pts
        };
        match l.id {
            "gm_open_three" => assert!(!open_four_points(&after).is_empty()),
            "gm_block_four" => {
                assert_eq!(wins_for(&board, GomokuStone::White), 1);
                assert_eq!(wins_for(&after, GomokuStone::White), 0);
            }
            "gm_double_three" => {
                let pts = open_four_points(&after);
                assert!(pts.iter().any(|p| p.0 == r) && pts.iter().any(|p| p.1 == c), "{pts:?}");
            }
            other => panic!("Gomoku lesson '{other}' has no claim check"),
        }
    }
}
