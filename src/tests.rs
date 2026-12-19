use crate::games::checkers::{checkers_lessons, CheckersBoard, CheckersColor, CheckersPiece};
use crate::games::chess::academy::all_lessons;
use crate::games::chess::ai;
use crate::games::chess::board::{sq_index, Color, GameStatus, Position, STARTING_FEN};
use crate::games::chess::coach;
use crate::games::chinese_checkers::{all_holes, cc_lessons, CcBoard, CcPlayer};
use crate::games::go::{go_lessons, GoBoard, Stone};
use crate::games::gomoku::{gomoku_lessons, GomokuBoard, GomokuStatus, GomokuStone};
use crate::games::Difficulty;
use crate::i18n::{Lang, UiText};

#[test]
fn chess_perft_starting_position() {
    let pos = Position::starting();
    assert_eq!(pos.perft(1), 20, "perft(1) must be 20");
    assert_eq!(pos.perft(2), 400, "perft(2) must be 400");
    assert_eq!(pos.perft(3), 8902, "perft(3) must be 8902");
}

#[test]
fn chess_fen_round_trip() {
    let start = Position::starting();
    assert_eq!(start.to_fen(), STARTING_FEN);

    let complex_fen = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
    let parsed = Position::from_fen(complex_fen).expect("valid FEN");
    assert_eq!(parsed.to_fen(), complex_fen);
}

#[test]
fn chess_castling_rules_and_rook_capture_invalidation() {
    // Valid both-sides castling.
    let pos = Position::from_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();
    assert!(pos.find_legal_move_uci("e1g1").is_some());
    assert!(pos.find_legal_move_uci("e1c1").is_some());

    // Cannot castle through attacked f1 square.
    let attacked = Position::from_fen("4k3/8/8/8/8/8/5r2/R3K2R w KQ - 0 1").unwrap();
    assert!(attacked.find_legal_move_uci("e1g1").is_none());

    // Capturing the h8 rook removes Black's kingside castling right.
    let cap_rook = Position::from_fen("4k2r/8/8/8/8/8/8/4K2R w Kk - 0 1").unwrap();
    let mv = cap_rook.find_legal_move_uci("h1h8").expect("rook capture legal");
    let after = cap_rook.make_move_unchecked(mv);
    assert_eq!(after.castling, 0);
}

#[test]
fn chess_en_passant_and_discovered_check_prevention() {
    // En passant normally legal.
    let ep = Position::from_fen("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1").unwrap();
    let mv = ep.find_legal_move_uci("e5d6").expect("en passant legal");
    let after = ep.make_move_unchecked(mv);
    assert!(after.piece_at(sq_index(3, 4)).is_none(), "d5 pawn must be removed");

    // En passant illegal if it exposes own king horizontally to an enemy rook.
    let pinned_ep = Position::from_fen("4k3/8/8/K2pP2r/8/8/8/8 w - d6 0 1").unwrap();
    assert!(pinned_ep.find_legal_move_uci("e5d6").is_none(), "horizontal discovered check must block EP");
}

#[test]
fn chess_checkmate_and_stalemate() {
    let mate = Position::from_fen("7k/6Q1/6K1/8/8/8/8/8 b - - 0 1").unwrap();
    assert_eq!(mate.game_status(), GameStatus::Checkmate(Color::White));

    let stalemate = Position::from_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").unwrap();
    assert_eq!(stalemate.game_status(), GameStatus::Stalemate);
}

#[test]
fn chess_ai_finds_mate_in_one() {
    let pos = Position::from_fen("6k1/5ppp/8/8/8/8/5PPP/R5K1 w - - 0 1").unwrap();
    let res = ai::analyze_position(&pos, 2, 200);
    let mv = res.best_move.expect("best move exists");
    let after = pos.make_move_unchecked(mv);
    assert_eq!(after.game_status(), GameStatus::Checkmate(Color::White));
}

#[test]
fn chess_coach_opening_and_hanging_detection() {
    let uci = vec![
        "e2e4".to_string(),
        "e7e5".to_string(),
        "g1f3".to_string(),
        "b8c6".to_string(),
        "f1c4".to_string(),
    ];
    let op = coach::recognize_opening(&uci).expect("Italian Game recognized");
    assert_eq!(op.name.get(Lang::En), "Italian Game");

    let pos = Position::from_fen("4k3/8/8/3r4/8/8/8/3Q2K1 w - - 0 1").unwrap();
    let hanging = coach::find_hanging_squares(&pos, Color::White);
    assert!(hanging.contains(&sq_index(3, 0)));
}

#[test]
fn all_chess_academy_lessons_are_valid_and_solvable() {
    for lesson in all_lessons() {
        let mut pos = Position::from_fen(lesson.fen)
            .unwrap_or_else(|e| panic!("Lesson '{}' has invalid FEN: {e}", lesson.id));
        assert_eq!(
            pos.side_to_move, lesson.player_color,
            "Lesson '{}' side_to_move mismatch",
            lesson.id
        );
        for (si, step) in lesson.steps.iter().enumerate() {
            let mv = pos.find_legal_move_uci(step.expected_uci).unwrap_or_else(|| {
                panic!(
                    "Lesson '{}' step {si}: expected move '{}' is ILLEGAL in FEN '{}'",
                    lesson.id,
                    step.expected_uci,
                    pos.to_fen()
                )
            });
            pos = pos.make_move_unchecked(mv);
            if let Some(reply_uci) = step.auto_reply_uci {
                let reply = pos.find_legal_move_uci(reply_uci).unwrap_or_else(|| {
                    panic!(
                        "Lesson '{}' step {si}: auto_reply '{}' is ILLEGAL in FEN '{}'",
                        lesson.id,
                        reply_uci,
                        pos.to_fen()
                    )
                });
                pos = pos.make_move_unchecked(reply);
            }
        }
    }
}

#[test]
fn checkers_rules_and_lessons() {
    let start = CheckersBoard::new();
    assert_eq!(start.piece_count(CheckersColor::Red), 12);
    assert_eq!(start.piece_count(CheckersColor::Cream), 12);
    assert!(start.choose_ai_move(Difficulty::Club).is_some());

    // Mandatory capture enforcement.
    let mut b = CheckersBoard::empty(CheckersColor::Red);
    b.cells[5][2] = Some(CheckersPiece {
        color: CheckersColor::Red,
        is_king: false,
    });
    b.cells[4][3] = Some(CheckersPiece {
        color: CheckersColor::Cream,
        is_king: false,
    });
    let moves = b.legal_moves();
    assert!(!moves.is_empty());
    assert!(moves.iter().all(|m| m.is_capture()), "all moves must be captures when capture exists");

    // Verify all Checkers Academy lessons.
    for lesson in checkers_lessons() {
        let board = (lesson.board_setup)();
        let found = board
            .legal_moves()
            .into_iter()
            .any(|m| m.from() == lesson.expected_from && m.to() == lesson.expected_to);
        assert!(found, "Checkers lesson '{}' move must be legal", lesson.id);
    }
}

#[test]
fn chinese_checkers_geometry_and_lessons() {
    let holes = all_holes();
    assert_eq!(holes.len(), 121, "Chinese Checkers star must have exactly 121 holes");

    let start = CcBoard::new();
    assert_eq!(
        start.marbles.values().filter(|&&p| p == CcPlayer::South).count(),
        10
    );
    assert_eq!(
        start.marbles.values().filter(|&&p| p == CcPlayer::North).count(),
        10
    );
    assert!(start.choose_ai_move(Difficulty::Club).is_some());

    for lesson in cc_lessons() {
        let board = (lesson.setup)();
        let found = board
            .legal_moves_from(lesson.expected_from)
            .into_iter()
            .any(|m| m.to() == lesson.expected_to);
        assert!(found, "Chinese Checkers lesson '{}' move must be legal", lesson.id);
    }
}

#[test]
fn go_rules_ko_capture_and_lessons() {
    // Single stone capture.
    let mut b = GoBoard::new();
    b.cells[4][4] = Some(Stone::White);
    b.cells[3][4] = Some(Stone::Black);
    b.cells[5][4] = Some(Stone::Black);
    b.cells[4][3] = Some(Stone::Black);
    let after = b.play(4, 5).expect("capture legal");
    assert!(after.cells[4][4].is_none(), "captured stone must be removed");
    assert_eq!(after.black_captures, 1);

    // Suicide rejected.
    let mut s = GoBoard::new();
    s.turn = Stone::White;
    s.cells[0][1] = Some(Stone::Black);
    s.cells[1][0] = Some(Stone::Black);
    assert!(s.play(0, 0).is_err(), "suicide must be rejected");

    // Simple Ko enforcement: Black plays (2,3) capturing White at (2,2); immediate recapture at (2,2) must be rejected.
    let mut kf = GoBoard::new();
    kf.cells[1][2] = Some(Stone::Black);
    kf.cells[2][1] = Some(Stone::Black);
    kf.cells[3][2] = Some(Stone::Black);
    kf.cells[1][3] = Some(Stone::White);
    kf.cells[2][4] = Some(Stone::White);
    kf.cells[3][3] = Some(Stone::White);
    kf.cells[2][2] = Some(Stone::White);
    let after_ko = kf.play(2, 3).expect("ko capture legal");
    assert_eq!(after_ko.ko_point, Some((2, 2)));
    assert!(after_ko.play(2, 2).is_err(), "immediate Ko recapture must be rejected");

    // Verify all Go Academy lessons.
    for lesson in go_lessons() {
        let board = (lesson.setup)();
        assert!(
            board.play(lesson.expected.0, lesson.expected.1).is_ok(),
            "Go lesson '{}' move must be legal",
            lesson.id
        );
    }
}

#[test]
fn gomoku_win_detection_and_lessons() {
    let mut b = GomokuBoard::new();
    for c in 3..8 {
        b.cells[7][c] = Some(GomokuStone::Black);
    }
    assert!(matches!(
        b.status(),
        GomokuStatus::Won {
            winner: GomokuStone::Black,
            ..
        }
    ));

    // AI blocks immediate win.
    let mut threat = GomokuBoard::new();
    threat.turn = GomokuStone::White;
    threat.cells[7][5] = Some(GomokuStone::Black);
    threat.cells[7][6] = Some(GomokuStone::Black);
    threat.cells[7][7] = Some(GomokuStone::Black);
    threat.cells[7][8] = Some(GomokuStone::Black);
    threat.cells[7][4] = Some(GomokuStone::White);
    let ai_mv = threat.choose_ai_move(Difficulty::Master).expect("AI move");
    assert_eq!(ai_mv, (7, 9), "AI must block Black's winning four");

    for lesson in gomoku_lessons() {
        let board = (lesson.setup)();
        assert!(
            board.play(lesson.expected.0, lesson.expected.1).is_ok(),
            "Gomoku lesson '{}' move must be legal",
            lesson.id
        );
    }
}

#[test]
fn i18n_all_languages_non_empty() {
    for lang in Lang::ALL {
        assert!(!UiText::APP_TITLE.get(lang).is_empty());
        assert!(!UiText::MODE_ACADEMY.get(lang).is_empty());
        assert!(!UiText::WELCOME_CHESS.get(lang).is_empty());
        assert!(!UiText::GO_ATARI_ALERT.get(lang).is_empty());
        assert!(!UiText::VIEW_3D.get(lang).is_empty());
        assert!(!UiText::VIEW_2D.get(lang).is_empty());
    }
}

#[test]
fn sprites_3d_all_chess_pieces_valid() {
    use crate::games::chess::board::{Piece, PieceKind};
    use crate::ui::sprites_3d::render_chess_piece_rgba;

    let size = 48usize;
    let opaque_top_row = |rgba: &[u8]| -> usize {
        for y in 0..size {
            for x in 0..size {
                if rgba[(y * size + x) * 4 + 3] > 200 {
                    return y;
                }
            }
        }
        size
    };

    let mut pawn_top = 0;
    let mut king_top = 0;
    for color in [Color::White, Color::Black] {
        for kind in [
            PieceKind::Pawn,
            PieceKind::Rook,
            PieceKind::Knight,
            PieceKind::Bishop,
            PieceKind::Queen,
            PieceKind::King,
        ] {
            let rgba = render_chess_piece_rgba(Piece::new(color, kind), size);
            assert_eq!(rgba.len(), size * size * 4);
            let opaque = rgba.chunks(4).filter(|px| px[3] > 200).count();
            assert!(opaque > 120, "3D sprite for {color:?} {kind:?} must contain opaque pixels");
            if color == Color::White && kind == PieceKind::Pawn {
                pawn_top = opaque_top_row(&rgba);
            }
            if color == Color::White && kind == PieceKind::King {
                king_top = opaque_top_row(&rgba);
            }
        }
    }
    assert!(king_top < pawn_top, "3D King must render taller than 3D Pawn (king_top={king_top}, pawn_top={pawn_top})");
}

#[test]
fn chess_3d_projection_round_trip() {
    use crate::ui::chess_renderer::BoardProjection;

    for proj in [
        BoardProjection::new_3d(400.0, 80.0, 600.0),
        BoardProjection::new_2d(400.0, 80.0, 560.0),
    ] {
        for r in 0..8 {
            for c in 0..8 {
                let u = (c as f32 + 0.5) / 8.0;
                let v = (r as f32 + 0.5) / 8.0;
                let p = proj.uv_to_screen(u, v);
                let (u2, v2) = proj.screen_to_uv(p).expect("square center must invert");
                assert!((u - u2).abs() < 1e-4, "u round-trip mismatch: {u} vs {u2}");
                assert!((v - v2).abs() < 1e-4, "v round-trip mismatch: {v} vs {v2}");
            }
        }
    }
}

#[test]
fn coach_never_praises_an_error() {
    use crate::games::chess::coach::MoveQuality;
    // (moves already played, error to grade)
    let errors: [(&[&str], &str); 4] = [
        (&["e2e4", "e7e5", "g1f3", "d7d6"], "f1a6"), // bishop for free
        (&["e2e4", "e7e5", "d1h5", "b8c6"], "h5f7"), // queen for a pawn, with check
        (&["e2e4", "e7e5", "g1f3", "b8c6"], "f3e5"), // knight for a pawn
        (&["e2e4", "e7e5", "a2a4", "d7d5"], "a1a3"), // rook into the bishop's diagonal
    ];
    for (before, error) in errors {
        let mut pos = Position::starting();
        let mut history: Vec<String> = Vec::new();
        for uci in before {
            pos = pos.make_move_unchecked(pos.find_legal_move_uci(uci).unwrap());
            history.push(uci.to_string());
        }
        history.push(error.to_string());
        let mv = pos.find_legal_move_uci(error).unwrap();
        let fb = coach::evaluate_player_move(&pos, mv, &history);
        assert!(
            matches!(fb.quality, MoveQuality::Mistake | MoveQuality::Blunder),
            "{error} graded {:?}",
            fb.quality
        );
        for lang in Lang::ALL {
            let message = fb.message(lang);
            for praise in ["¡Buen", "¡Captura activa", "¡Jaque directo", "Solid", "Good ", "Active capture", "Strong forcing"] {
                assert!(!message.contains(praise), "{error}: {message}");
            }
        }
    }
}

#[test]
fn spanish_notation_uses_spanish_piece_letters() {
    use crate::games::chess::board::localize_san;
    for (en, es) in [("Nf3", "Cf3"), ("Bxc6+", "Axc6+"), ("Rad1", "Tad1"), ("Kb1", "Rb1"), ("bxa8=Q#", "bxa8=D#"), ("O-O-O", "O-O-O"), ("e4", "e4")] {
        assert_eq!(localize_san(en, Lang::Es), es);
        assert_eq!(localize_san(en, Lang::En), en);
    }
}

#[test]
fn chinese_checkers_win_rules() {
    use crate::games::chinese_checkers::{is_north_home, CcStatus};
    let start = CcBoard::new();
    assert_eq!(start.status(), CcStatus::Ongoing);

    // `own` South marbles in the goal, the rest of it still held by North.
    let goal = |own: usize| {
        let mut b = CcBoard::empty(CcPlayer::South);
        for (i, h) in all_holes().into_iter().filter(|h| is_north_home(*h)).enumerate() {
            b.marbles.insert(h, if i < own { CcPlayer::South } else { CcPlayer::North });
        }
        b.status()
    };
    assert_eq!(goal(10), CcStatus::Won(CcPlayer::South));
    assert_eq!(goal(8), CcStatus::Won(CcPlayer::South));
    assert_eq!(goal(7), CcStatus::Ongoing);
}

/// Runs `games` games of the stronger level against the weaker one, half of them moving first,
/// and returns how many the stronger one won. `play(first, second)` tells who won.
fn wins_of(strong: Difficulty, weak: Difficulty, games: usize, play: fn(Difficulty, Difficulty) -> Option<bool>) -> usize {
    let threads: Vec<_> = (0..games)
        .map(|i| {
            std::thread::spawn(move || {
                if i % 2 == 0 {
                    play(strong, weak) == Some(true)
                } else {
                    play(weak, strong) == Some(false)
                }
            })
        })
        .collect();
    threads.into_iter().map(|t| t.join().unwrap()).filter(|&won| won).count()
}

#[test]
fn harder_chinese_checkers_levels_play_better() {
    let wins = wins_of(Difficulty::Master, Difficulty::Novice, 8, |south, north| {
        use crate::games::chinese_checkers::CcStatus;
        let mut board = CcBoard::new();
        for _ in 0..300 {
            if let CcStatus::Won(winner) = board.status() {
                return Some(winner == CcPlayer::South);
            }
            let level = if board.turn == CcPlayer::South { south } else { north };
            board = board.apply_move(&board.choose_ai_move(level).expect("a move"));
        }
        None
    });
    assert!(wins >= 7, "Master won only {wins} of 8 against Novice");
}

#[test]
fn harder_go_levels_play_better() {
    let wins = wins_of(Difficulty::Tactical, Difficulty::Novice, 8, |black, white| {
        let mut board = GoBoard::new();
        for _ in 0..120 {
            if board.is_over() {
                break;
            }
            let level = if board.turn == Stone::Black { black } else { white };
            board = match board.choose_ai_move(level) {
                Some((r, c)) => board.play(r, c).expect("the AI only plays legal moves"),
                None => board.pass(),
            };
        }
        let score = board.score();
        Some(score.black_total() > score.white_total())
    });
    assert!(wins >= 6, "Tactical won only {wins} of 8 against Novice");
}

#[test]
fn chess_search_always_has_a_score() {
    // With no time at all, depth 1 still completes and sees the free queen.
    let pos = Position::from_fen("3q2k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 0 1").unwrap();
    let res = ai::analyze_position(&pos, 4, 0);
    assert!(res.depth >= 1);
    assert_eq!(res.best_move.unwrap().to_uci(), "d1d8");
    assert!(res.score_cp > 300, "{}", res.score_cp);
}

#[test]
fn go_ai_accepts_a_won_game() {
    for level in [Difficulty::Novice, Difficulty::Club, Difficulty::Tactical, Difficulty::Master] {
        // White stands alone on the board and Black passes.
        let won = GoBoard::new().pass().play(4, 4).unwrap().pass();
        assert_eq!(won.choose_ai_move(level), None, "{level:?} kept playing");
    }
}

#[test]
fn chess_perft_reference_positions() {
    // https://www.chessprogramming.org/Perft_Results
    for (fen, depth, nodes) in [
        ("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1", 3, 97_862),
        ("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 4, 43_238),
        ("r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1", 3, 9_467),
        ("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8", 3, 62_379),
        ("r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10", 3, 89_890),
    ] {
        assert_eq!(Position::from_fen(fen).unwrap().perft(depth), nodes, "{fen}");
    }
}

#[test]
fn chess_is_only_a_dead_draw_when_nobody_can_mate() {
    for (fen, dead) in [
        ("k1B5/n1K5/8/8/8/8/8/8 w - - 0 1", false), // Bb7 is mate
        ("7k/8/8/8/8/2N5/8/K4n2 w - - 0 1", false),
        ("7k/8/8/8/8/2N5/1N6/K7 w - - 0 1", false),
        ("7k/8/8/8/8/3BB3/8/K7 w - - 0 1", false), // one on each color
        ("7k/8/8/8/8/4B3/8/K1B5 w - - 0 55", true), // both on dark squares
        ("5b1k/8/8/8/8/4B3/8/K7 w - - 0 1", true),
        ("7k/8/8/8/8/4B3/8/K7 w - - 0 1", true),
        ("7k/8/8/8/8/4N3/8/K7 w - - 0 1", true),
        ("7k/8/8/8/8/8/8/K7 w - - 0 1", true),
        ("7k/7p/8/8/8/8/8/K7 w - - 0 1", false),
    ] {
        let status = Position::from_fen(fen).unwrap().game_status();
        assert_eq!(status == GameStatus::DrawInsufficientMaterial, dead, "{fen}");
    }
}

#[test]
fn chess_mate_comes_before_the_fifty_move_draw() {
    let pos = Position::from_fen("6k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 99 51").unwrap();
    let res = ai::analyze_position(&pos, 3, 1_000);
    assert_eq!(res.best_move.unwrap().to_uci(), "d1d8");
    assert_eq!(ai::mate_in(res.score_cp), Some(1));
}

#[test]
fn chess_repetition_ignores_an_impossible_en_passant() {
    let play = |fen: &str, moves: &str| {
        let mut pos = Position::from_fen(fen).unwrap();
        for uci in moves.split(' ') {
            assert_eq!(pos.game_status(), GameStatus::Ongoing, "{fen} before {uci}");
            pos = pos.make_move_unchecked(pos.find_legal_move_uci(uci).unwrap());
        }
        pos.game_status()
    };
    let shuffle = "g8f6 g1f3 f6g8 f3g1 g8f6 g1f3 f6g8 f3g1";
    assert_eq!(play(STARTING_FEN, &format!("e2e4 {shuffle}")), GameStatus::DrawRepetition);
    // Here Black could take in passing the first time: that position was a different one.
    let pawn_on_d4 = "rnbqkbnr/ppp1pppp/8/8/3p4/8/PPPPPPPP/RNBQKBNR w KQkq - 0 3";
    assert_eq!(play(pawn_on_d4, &format!("e2e4 {shuffle}")), GameStatus::Ongoing);
    // And here it could not, as the pawn is pinned to its king.
    let pinned = "3k2n1/8/8/8/3p4/8/4P3/3RK1N1 w - - 0 1";
    assert_eq!(play(pinned, &format!("e2e4 {shuffle}")), GameStatus::DrawRepetition);
}

/// `cargo test --release perft_deep -- --ignored`
#[test]
#[ignore]
fn chess_perft_deep() {
    for (fen, depth, nodes) in [
        (STARTING_FEN, 5, 4_865_609),
        ("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1", 4, 4_085_603),
        ("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 5, 674_624),
        ("r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1", 4, 422_333),
        ("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8", 4, 2_103_487),
        ("r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10", 4, 3_894_594),
    ] {
        assert_eq!(Position::from_fen(fen).unwrap().perft(depth), nodes, "{fen}");
    }
}
