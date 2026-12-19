//! Checks that what the chess coach says is true: known positions with a known reason, and games
//! full of errors where every statement is verified by code that shares nothing with the coach.

use crate::games::chess::ai;
use crate::games::chess::board::{parse_sq, sq_index, ChessMove, Color, PieceKind, Position};
use crate::games::chess::coach::{evaluate_player_move, why_it_fails, CoachFeedback, MoveQuality};
use crate::games::chess::reasons::{Blame, Reason};
use crate::games::chess::tactics::{can_be_captured, find_tactic, Placed, Tactic};
use crate::i18n::Lang;

fn grade(fen: &str, uci: &str) -> CoachFeedback {
    let pos = Position::from_fen(fen).unwrap();
    let mv = pos.find_legal_move_uci(uci).unwrap_or_else(|| panic!("{uci} is illegal in {fen}"));
    // The history only feeds the opening book, so any non-book line will do.
    evaluate_player_move(&pos, mv, &["a2a3".into(), "h7h6".into(), uci.into()])
}

fn at(kind: PieceKind, sq: &str) -> Placed {
    Placed { kind, sq: parse_sq(sq).unwrap() }
}

#[track_caller]
fn assert_says(fb: &CoachFeedback, spanish: &str) {
    assert!(fb.message(Lang::Es).contains(spanish), "{:?}: {}", fb.quality, fb.message(Lang::Es));
}

#[test]
fn names_the_piece_given_away() {
    let fb = grade("rnbqkbnr/ppp2ppp/3p4/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq - 0 3", "f1a6");
    assert!(
        matches!(fb.reason, Reason::Loses { victim, .. } if victim == at(PieceKind::Bishop, "a6")),
        "{:?}",
        fb.reason
    );
    assert_says(&fb, "tu alfil de a6");
}

#[test]
fn notices_a_piece_that_was_already_in_danger() {
    let fb = grade("4k3/ppp2ppp/8/3r4/8/2N5/PPP2PPP/6K1 b - - 0 1", "a7a6");
    assert!(
        matches!(fb.reason, Reason::Loses { blame: Blame::StillInDanger, .. }),
        "{:?}",
        fb.reason
    );
    assert_says(&fb, "Tu torre de d5 ya estaba en peligro");
}

#[test]
fn a_greedy_capture_does_not_hide_the_piece_left_in_danger() {
    // Rxa7 wins a pawn, but the knight on d4 was already attacked by the pawn on e5.
    let fb = grade("6k1/p4pp1/7p/4p3/3N4/8/5PPP/R5K1 w - - 0 1", "a1a7");
    assert!(
        matches!(fb.reason, Reason::Loses { blame: Blame::StillInDanger, .. }),
        "{:?}",
        fb.reason
    );
    assert_says(&fb, "Tu caballo de d4 ya estaba en peligro");
}

#[test]
fn notices_the_defender_that_left() {
    // The knight on f3 is all that protects the bishop on d4.
    let fb = grade("3r2k1/5ppp/8/8/3B4/5N2/5PPP/6K1 w - - 0 1", "f3g5");
    assert!(
        matches!(
            fb.reason,
            Reason::Loses { blame: Blame::Unguarded { defender: PieceKind::Knight }, .. }
        ),
        "{:?}",
        fb.reason
    );
    assert_says(&fb, "Tu caballo defendía tu alfil de d4");
}

#[test]
fn warns_about_mate() {
    // 1.f3 e5 2.g4?? Qh4#
    let fb = grade("rnbqkbnr/pppp1ppp/8/4p3/8/5P2/PPPPP1PP/RNBQKBNR w KQkq - 0 2", "g2g4");
    assert_eq!(fb.quality, MoveQuality::Blunder);
    assert!(matches!(fb.reason, Reason::AllowsMate { moves: 1, .. }), "{:?}", fb.reason);
    assert_says(&fb, "Permites mate en 1, empezando por Dh4#");
}

#[test]
fn mentions_a_missed_mate_and_celebrates_a_found_one() {
    let back_rank = "6k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 0 1";
    let fb = grade(back_rank, "h2h3");
    assert!(matches!(fb.reason, Reason::MissedMate { moves: 1, .. }), "{:?}", fb.reason);
    assert_says(&fb, "Tenías mate en 1, empezando por Td8#");
    // The move is in the reason already: it must not be repeated.
    assert!(!fb.message(Lang::Es).contains("Era mejor"));

    let fb = grade(back_rank, "d1d8");
    assert_says(&fb, "¡Jaque mate!");
}

#[test]
fn recognizes_forks() {
    // Nc7+ hits king and rook.
    let fork = "r3k3/pp3ppp/8/3N4/8/8/PPP2PPP/6K1 w - - 0 1";
    let fb = grade(fork, "d5c7");
    let expected = [at(PieceKind::King, "e8"), at(PieceKind::Rook, "a8")];
    assert!(
        matches!(fb.reason, Reason::Plays(Tactic::Fork { targets, .. }) if targets == expected),
        "{:?}",
        fb.reason
    );
    assert_says(&fb, "ataca a la vez al rey y a la torre de a8");

    let fb = grade(fork, "a2a3");
    assert!(
        matches!(fb.reason, Reason::Missed { tactic: Tactic::Fork { .. }, .. }),
        "{:?}",
        fb.reason
    );
    assert_says(&fb, "Tenías un doble ataque: Cc7+");
}

#[test]
fn recognizes_pins_and_skewers() {
    let fb = grade("4k3/6pp/8/4np2/8/8/5PPP/R5K1 w - - 0 1", "a1e1");
    assert!(matches!(fb.reason, Reason::Plays(Tactic::Pin { .. })), "{:?}", fb.reason);
    let fb = grade("8/8/8/q2k4/8/8/8/5RK1 w - - 0 1", "f1f5");
    assert!(matches!(fb.reason, Reason::Plays(Tactic::Skewer { .. })), "{:?}", fb.reason);
}

// ---------------------------------------------------------------------------------------------
// Independent verification
// ---------------------------------------------------------------------------------------------

/// Whether the side to move can force mate in `n` moves. Exhaustive.
fn can_mate_in(pos: &Position, n: i32) -> bool {
    pos.generate_legal_moves().into_iter().any(|mv| {
        let next = pos.make_move_unchecked(mv);
        let replies = next.generate_legal_moves();
        if replies.is_empty() {
            return next.is_in_check(next.side_to_move);
        }
        n > 1 && replies.into_iter().all(|r| can_mate_in(&next.make_move_unchecked(r), n - 1))
    })
}

fn is_mated_within(pos: &Position, n: i32) -> bool {
    let replies = pos.generate_legal_moves();
    if replies.is_empty() {
        return pos.is_in_check(pos.side_to_move);
    }
    n > 0 && replies.into_iter().all(|r| can_mate_in(&pos.make_move_unchecked(r), n))
}

/// Whether the piece on `from`, alone with its target on the line, reaches `to`.
fn hits(pos: &Position, from: u8, to: u8) -> bool {
    let attacker = pos.piece_at(from).expect("attacker on its square");
    let mut only = pos.clone();
    for sq in 0..64u8 {
        if sq != from && only.piece_at(sq).is_some_and(|p| p.color == attacker.color) {
            // Keep blockers, but make them harmless: opposing kings' pawns never matter here.
            only.board[sq as usize] = pos.piece_at(sq).map(|mut p| {
                p.color = attacker.color.opposite();
                p
            });
        }
    }
    only.square_attacked_by(to, attacker.color)
}

fn legal_captures(pos: &Position, sq: u8) -> Vec<ChessMove> {
    pos.generate_legal_moves().into_iter().filter(|m| m.to == sq).collect()
}

fn gain(pos: &Position, mv: ChessMove) -> i32 {
    let taken = if mv.is_en_passant { 100 } else { pos.piece_at(mv.to).map_or(0, |p| p.kind.value_cp()) };
    taken + mv.promotion.map_or(0, |k| k.value_cp() - 100)
}

/// What `mv` wins if both sides then take on its square whenever it suits them, trying every
/// order of capture.
fn exchange(pos: &Position, mv: ChessMove) -> i32 {
    let next = pos.make_move_unchecked(mv);
    let answers = legal_captures(&next, mv.to).into_iter().map(|m| exchange(&next, m));
    gain(pos, mv) - answers.max().unwrap_or(0).max(0)
}

/// `tactic` is what `mv` does in `pos`. Panics with the reason if any part of it is false.
fn check_tactic(pos: &Position, mv: ChessMove, tactic: Tactic) {
    let after = pos.make_move_unchecked(mv);
    let me = pos.side_to_move;
    let theirs = |p: Placed, b: &Position| {
        let there = b.piece_at(p.sq).expect("piece named by the coach is missing");
        assert_eq!(there.kind, p.kind);
        assert_eq!(there.color, me.opposite());
    };
    match tactic {
        Tactic::Capture { by, victim, defended } => {
            theirs(victim, pos);
            assert_eq!(by.sq, mv.from);
            assert_eq!(defended, !legal_captures(&after, mv.to).is_empty());
            assert!(exchange(pos, mv) >= 80, "the capture wins nothing");
        }
        Tactic::Fork { by, targets } => {
            assert_eq!(by.sq, mv.to);
            assert_ne!(targets[0], targets[1]);
            for t in targets {
                theirs(t, &after);
                assert!(hits(&after, by.sq, t.sq), "does not hit {t:?}");
            }
        }
        Tactic::Pin { victim } => {
            theirs(victim, &after);
            let mut without = after.clone();
            without.board[victim.sq as usize] = None;
            assert!(without.is_in_check(me.opposite()), "not pinned to its king");
            // "It cannot leave the line of its king": squares it can go to are on that line.
            let king = after.king_square(me.opposite()).unwrap();
            let line = |s: u8| (s % 8) as i32 - (king % 8) as i32;
            let rise = |s: u8| (s / 8) as i32 - (king / 8) as i32;
            for m in after.generate_legal_moves().iter().filter(|m| m.from == victim.sq) {
                let cross = line(m.to) * rise(victim.sq) - rise(m.to) * line(victim.sq);
                assert_eq!(cross, 0, "{} leaves the line", m.to_uci());
            }
        }
        Tactic::Skewer { front, behind } => {
            theirs(front, &after);
            theirs(behind, &after);
            assert!(hits(&after, mv.to, front.sq));
            assert!(!hits(&after, mv.to, behind.sq));
            let mut without = after.clone();
            without.board[front.sq as usize] = None;
            assert!(hits(&without, mv.to, behind.sq), "nothing behind");
        }
        Tactic::Discovered { by, victim } => {
            theirs(victim, &after);
            let king = after.king_square(me.opposite()).unwrap();
            let opened = |t: u8| hits(&after, by.sq, t) && !hits(pos, by.sq, t);
            assert!(opened(victim.sq) || opened(king), "opens no line");
        }
        Tactic::Wins { victim } => theirs(victim, &after),
    }
}

fn check_feedback(pos: &Position, mv: ChessMove, fb: &CoachFeedback) {
    let after = pos.make_move_unchecked(mv);
    let me = pos.side_to_move;
    let find = |p: &Position, san: &str| {
        p.generate_legal_moves().into_iter().find(|m| p.move_to_san(*m) == san).expect("legal SAN")
    };
    match &fb.reason {
        Reason::AllowsMate { moves, san } => {
            let next = after.make_move_unchecked(find(&after, san));
            assert!(*moves > 2 || is_mated_within(&next, moves - 1), "no mate");
        }
        Reason::MissedMate { moves, san } => {
            let next = pos.make_move_unchecked(find(pos, san));
            assert!(*moves > 2 || is_mated_within(&next, moves - 1), "no mate");
        }
        Reason::ForcesMate { moves } => {
            assert!(*moves > 1 || is_mated_within(&after, *moves), "no mate");
        }
        Reason::Loses { by, victim, defended, blame } => {
            let owner = |p: &Placed| after.piece_at(p.sq).map(|q| (q.kind, q.color));
            assert_eq!(owner(victim), Some((victim.kind, me)));
            assert_eq!(owner(by), Some((by.kind, me.opposite())));
            let capture = after
                .generate_legal_moves()
                .into_iter()
                .find(|m| m.from == by.sq && (m.to == victim.sq || m.is_en_passant))
                .expect("the capture is illegal");
            let taken = after.make_move_unchecked(capture);
            assert_eq!(*defended, !legal_captures(&taken, capture.to).is_empty());
            assert!(exchange(&after, capture) - gain(pos, mv) >= 80, "nothing is lost on balance");
            match blame {
                Blame::Moved => assert_eq!(victim.sq, mv.to),
                Blame::BadTrade { won } => {
                    assert_eq!(victim.sq, mv.to);
                    let there = pos.piece_at(mv.to).map_or(PieceKind::Pawn, |p| p.kind);
                    assert_eq!(*won, there);
                }
                Blame::Unguarded { defender } => {
                    assert_eq!(pos.piece_at(mv.from).unwrap().kind, *defender);
                    assert!(hits(pos, mv.from, victim.sq));
                }
                Blame::StillInDanger => {
                    assert!(pos.square_attacked_by(victim.sq, me.opposite()));
                }
                Blame::Exposed => {}
            }
        }
        Reason::Allows { san, tactic } => check_tactic(&after, find(&after, san), *tactic),
        Reason::Missed { san, tactic } => check_tactic(pos, find(pos, san), *tactic),
        Reason::Plays(tactic) => check_tactic(pos, mv, *tactic),
        Reason::General(_) => {}
    }
}

/// Material balance for the side to move with best play: `depth` full plies, then captures only.
fn material_search(pos: &Position, depth: i32, mut alpha: i32, beta: i32) -> i32 {
    let mut moves = pos.generate_legal_moves();
    let in_check = pos.is_in_check(pos.side_to_move);
    if moves.is_empty() {
        return if in_check { -50_000 - depth } else { 0 };
    }
    if depth <= 0 && !in_check {
        let sign = if pos.side_to_move == Color::White { 1 } else { -1 };
        let stand: i32 = pos
            .board
            .iter()
            .flatten()
            .filter(|p| p.kind != PieceKind::King)
            .map(|p| if p.color == Color::White { p.kind.value_cp() } else { -p.kind.value_cp() })
            .sum::<i32>()
            * sign;
        if stand >= beta || depth < -6 {
            return stand;
        }
        alpha = alpha.max(stand);
        moves.retain(|m| pos.piece_at(m.to).is_some() || m.promotion.is_some());
    }
    moves.sort_by_key(|m| -pos.piece_at(m.to).map_or(0, |p| p.kind.value_cp()));
    for mv in moves {
        let score = -material_search(&pos.make_move_unchecked(mv), depth - 1, -beta, -alpha);
        if score >= beta {
            return score;
        }
        alpha = alpha.max(score);
    }
    alpha
}

/// Whether `mv` really wins most of a pawn or more for the side to move.
fn wins_material(pos: &Position, mv: ChessMove) -> bool {
    let now = {
        let mut sum = 0;
        for p in pos.board.iter().flatten().filter(|p| p.kind != PieceKind::King) {
            sum += if p.color == pos.side_to_move { p.kind.value_cp() } else { -p.kind.value_cp() };
        }
        sum
    };
    let target = now + 80;
    -material_search(&pos.make_move_unchecked(mv), 3, -target, 1 - target) >= target
}

struct Survey {
    graded: usize,
    concrete: usize,
    tactics: usize,
    unsound: Vec<String>,
    slowest: std::time::Duration,
}

/// Plays games where one move in three is random, and checks every verdict of the coach.
fn survey(seed: u64, games: usize, plies: usize) -> Survey {
    let mut state = seed;
    let mut random = move |n: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % n as u64) as usize
    };
    let mut out = Survey { graded: 0, concrete: 0, tactics: 0, unsound: Vec::new(), slowest: Default::default() };
    for _ in 0..games {
        let mut pos = Position::starting();
        let mut history: Vec<String> = Vec::new();
        for _ in 0..plies {
            let moves = pos.generate_legal_moves();
            if moves.is_empty() {
                break;
            }
            let mv = if random(3) == 0 {
                moves[random(moves.len())]
            } else {
                ai::analyze_position(&pos, 2, 1_000).best_move.unwrap()
            };
            history.push(mv.to_uci());
            let start = std::time::Instant::now();
            let fb = evaluate_player_move(&pos, mv, &history);
            out.slowest = out.slowest.max(start.elapsed());
            let context = format!("{} {}: {}", pos.to_fen(), mv.to_uci(), fb.message(Lang::Es));
            let checked = std::panic::catch_unwind(|| check_feedback(&pos, mv, &fb));
            assert!(checked.is_ok(), "false statement in {context}");
            out.graded += 1;
            out.concrete += usize::from(!matches!(fb.reason, Reason::General(_)));

            let after = pos.make_move_unchecked(mv);
            let by_san = |p: &Position, san: &str| {
                p.generate_legal_moves().into_iter().find(|m| p.move_to_san(*m) == san).unwrap()
            };
            // Plain captures are verified above; the rest promise to win material later.
            let sound = match &fb.reason {
                Reason::Plays(Tactic::Capture { .. })
                | Reason::Missed { tactic: Tactic::Capture { .. }, .. } => None,
                Reason::Plays(_) => Some(wins_material(&pos, mv)),
                Reason::Missed { san, .. } => Some(wins_material(&pos, by_san(&pos, san))),
                Reason::Allows { san, .. } => Some(wins_material(&after, by_san(&after, san))),
                _ => None,
            };
            if let Some(sound) = sound {
                out.tactics += 1;
                if !sound {
                    out.unsound.push(context);
                }
            }
            pos = after;
        }
    }
    out
}

#[test]
fn everything_the_coach_says_is_true() {
    let workers: Vec<_> =
        (1..=8u64).map(|w| std::thread::spawn(move || survey(w * 0x9E37_79B9, 1, 24))).collect();
    for w in workers {
        let s = w.join().expect("a worker found a false statement");
        assert!(s.unsound.is_empty(), "wins nothing: {:#?}", s.unsound);
    }
}

/// Long version: `cargo test --release coach_survey -- --ignored --nocapture`. Set `COACH_SEED`
/// to any number to play different games.
#[test]
#[ignore]
fn coach_survey() {
    let seed: u64 = std::env::var("COACH_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(7_919);
    let workers: Vec<_> =
        (1..=8u64).map(|w| std::thread::spawn(move || survey(w * seed, 2, 70))).collect();
    let (mut graded, mut concrete, mut tactics, mut unsound) = (0, 0, 0, Vec::new());
    for w in workers {
        let s = w.join().expect("a worker found a false statement");
        graded += s.graded;
        concrete += s.concrete;
        tactics += s.tactics;
        unsound.extend(s.unsound);
        println!("slowest verdict: {:?}", s.slowest);
    }
    println!("{graded} graded, {concrete} concrete, {tactics} tactics, {} unsound", unsound.len());
    for u in &unsound {
        println!("{u}");
    }
}

#[test]
fn a_pinned_piece_is_not_called_motionless() {
    // The queen is pinned on the third rank, but can move along it, even taking the pinner.
    let pos = Position::from_fen("8/p2r1k2/1p1r1p2/5P2/6P1/2P1Q1K1/PP6/8 b - - 3 44").unwrap();
    let tactic = find_tactic(&pos, pos.find_legal_move_uci("d6d3").unwrap()).unwrap();
    assert!(matches!(tactic, Tactic::Pin { .. }), "{tactic:?}");
    let san = "Rd3".to_string();
    for reason in [
        Reason::Plays(tactic),
        Reason::Allows { san: san.clone(), tactic },
        Reason::Missed { san, tactic },
    ] {
        for (lang, forbidden) in [
            (Lang::En, &["stuck", "freezes", "winning pin"][..]),
            (Lang::Es, &["inmóvil", "inmoviliza", "ganadora"][..]),
            (Lang::Ja, &["動けない", "動けなく", "動けません", "決定的"][..]),
            (Lang::Zh, &["制胜", "无法移动"][..]),
        ] {
            let text = reason.text(lang);
            assert!(!text.contains("E3"), "{text}");
            let text = text.to_lowercase();
            assert!(forbidden.iter().all(|w| !text.contains(w)), "{text}");
        }
    }
}

#[test]
fn a_promotion_counts_as_material_won() {
    // Taking the rook and promoting gives up a pawn for a rook, even if the new queen falls.
    let pos = Position::from_fen("1kr4r/pP1q1pn1/8/6p1/8/5PPp/P6P/3Q1R1K w - - 0 32").unwrap();
    let mv = pos.find_legal_move_uci("b7c8q").unwrap();
    let reason = why_it_fails(&pos, mv);
    assert!(!matches!(reason, Some(Reason::Loses { .. })), "{}", reason.unwrap().text(Lang::Es));
}

#[test]
fn a_pawn_that_can_be_taken_in_passing_is_not_safe() {
    let pos = Position::from_fen("8/8/8/8/3p4/8/4P3/1K5k w - - 0 1").unwrap();
    let after = |uci: &str| pos.make_move_unchecked(pos.find_legal_move_uci(uci).unwrap());
    assert!(can_be_captured(&after("e2e4"), sq_index(4, 3)));
    assert!(can_be_captured(&after("e2e3"), sq_index(4, 2)));
    // A pinned attacker is no danger.
    let pos = Position::from_fen("3k4/3n4/8/8/8/8/4N3/K2R4 w - - 0 1").unwrap();
    let next = pos.make_move_unchecked(pos.find_legal_move_uci("a1a2").unwrap());
    assert!(!can_be_captured(&next, sq_index(3, 0)));
}
