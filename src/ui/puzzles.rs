//! The exercises tab of the Chess Academy: Lichess puzzles at the player's level, with the failed
//! ones coming back until they are learned.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use eframe::egui::{self, Color32, RichText};

use super::job::{Job, JobState};
use super::{card_frame, theme, ChessAcademyApp};
use crate::games::chess::board::{ChessMove, Color, Position};
use crate::games::chess::puzzles::{all_puzzles, Puzzle, PuzzleTheme};
use crate::games::chess::reasons::{look_at, Reason};
use crate::games::chess::tactics::{self, Placed, Tactic};
use crate::games::chess::{ai, coach};
use crate::games::{AppMode, GameKind};
use crate::i18n::{Lang, LocalizedText, UiText};
use crate::ltext;
use crate::util::Rng;

/// Time to look at the board before the opponent moves.
const FIRST_MOVE_DELAY: Duration = Duration::from_millis(900);
const REPLY_DELAY: Duration = Duration::from_millis(450);

/// A puzzle on the board.
pub(super) struct PuzzleRun {
    index: usize,
    /// Moves of the puzzle already played.
    ply: usize,
    /// Set while the opponent is about to move.
    opponent_moves_at: Option<Instant>,
    /// No mistakes or hints so far.
    clean: bool,
    recorded: bool,
    hints: u8,
    /// What to look for this turn, once a hint is asked for.
    idea: Option<LocalizedText>,
    was_review: bool,
    feedback: Feedback,
    /// Works out why a wrong move fails, or what the right one does.
    explanation: Option<Job<Option<Reason>>>,
    reason: Option<Reason>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Feedback {
    None,
    Right,
    Wrong,
    Solved,
}

impl PuzzleRun {
    fn new(index: usize, was_review: bool) -> Self {
        Self {
            index,
            ply: 0,
            opponent_moves_at: Some(Instant::now() + FIRST_MOVE_DELAY),
            clean: true,
            recorded: false,
            hints: 0,
            idea: None,
            was_review,
            feedback: Feedback::None,
            explanation: None,
            reason: None,
        }
    }

    fn puzzle(&self) -> &'static Puzzle {
        &all_puzzles()[self.index]
    }

    /// Whether the player may move.
    pub(super) fn awaits_player(&self) -> bool {
        self.opponent_moves_at.is_none() && self.feedback != Feedback::Solved
    }
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

const TITLE: LocalizedText = ltext!("Exercises", "Ejercicios", "練習問題", "练习");
const INTRO: LocalizedText = ltext!(
    "Real positions from Lichess games, at your level. The ones you miss come back later until you master them.",
    "Posiciones reales de partidas de Lichess, a tu nivel. Las que falles vuelven más adelante hasta que las domines.",
    "Lichessの実戦局面をあなたのレベルに合わせて出題します。間違えた問題は、身につくまで後日また出ます。",
    "来自Lichess实战的局面，符合你的水平。做错的题以后会再次出现，直到你掌握为止。"
);
const YOUR_LEVEL: LocalizedText = ltext!("Your level", "Tu nivel", "あなたのレベル", "你的水平");
const TO_REVIEW: LocalizedText = ltext!("To review", "Por repasar", "復習待ち", "待复习");
const DUE_NOW: LocalizedText = ltext!("Due now", "Para ahora", "今すぐ", "现在到期");
const ALL_THEMES: LocalizedText = ltext!("All themes", "Todos los temas", "すべてのテーマ", "所有主题");
const REVIEW_BADGE: LocalizedText = ltext!("Review", "Repaso", "復習", "复习");
const DIFFICULTY: LocalizedText = ltext!("Difficulty", "Dificultad", "難易度", "难度");
const WHITE_TO_PLAY: LocalizedText = ltext!(
    "You play White. Find the best move.",
    "Juegas con blancas. Encuentra la mejor jugada.",
    "あなたは白番です。最善手を見つけましょう。",
    "你执白。找出最佳走法。"
);
const BLACK_TO_PLAY: LocalizedText = ltext!(
    "You play Black. Find the best move.",
    "Juegas con negras. Encuentra la mejor jugada.",
    "あなたは黒番です。最善手を見つけましょう。",
    "你执黑。找出最佳走法。"
);
const WATCH: LocalizedText = ltext!(
    "Watch your opponent's move…",
    "Fíjate en la jugada de tu rival…",
    "相手の手をよく見ましょう…",
    "注意对手的走法…"
);
const RIGHT: LocalizedText = ltext!(
    "That's it! Keep going.",
    "¡Eso es! Sigue.",
    "その通り！続けましょう。",
    "正确！继续。"
);
const WRONG: LocalizedText = ltext!(
    "That's not it. Try again.",
    "No es esa. Inténtalo otra vez.",
    "違います。もう一度考えましょう。",
    "不对。再试一次。"
);
const SOLVED_CLEAN: LocalizedText = ltext!(
    "Solved at the first try!",
    "¡Resuelto a la primera!",
    "一回で正解！",
    "一次就做对了！"
);
const SOLVED_WITH_HELP: LocalizedText = ltext!(
    "Solved. It will come back in a while, so that it sticks.",
    "Resuelto. Volverá a salir dentro de un rato para que se te quede.",
    "解けました。定着するように、しばらくしてからもう一度出題します。",
    "已解出。过一会儿会再次出现，帮助你记牢。"
);
const THEME_DONE: LocalizedText = ltext!(
    "You have finished this theme! Choose another one.",
    "¡Has terminado este tema! Elige otro.",
    "このテーマは終了です！別のテーマを選びましょう。",
    "你已完成这个主题！请选择另一个。"
);
/// Followed by the number of exercises and the time until the first one.
const THEME_WAITS: LocalizedText = ltext!(
    "You have seen every exercise here. Some will come back for review.",
    "Ya has visto todos los ejercicios de aquí. Algunos volverán para repasarlos.",
    "ここの問題はすべて見ました。いくつかは復習のためにまた出ます。",
    "这里的练习你都做过了。其中一些会再次出现供你复习。"
);
const FIRST_ONE_IN: LocalizedText =
    ltext!("First one in", "El primero, en", "最初の復習まで", "距离第一题");
const NEXT: LocalizedText = ltext!("Next exercise", "Siguiente ejercicio", "次の問題", "下一题");

/// "10 min", "5 h", "3 d".
fn short_time(seconds: u64, lang: Lang) -> String {
    let minutes = seconds.div_ceil(60).max(1);
    let (amount, [western, ja, zh]) = match minutes {
        0..=90 => (minutes, ["min", "分", "分钟"]),
        91..=2_160 => ((minutes + 30) / 60, ["h", "時間", "小时"]),
        _ => ((minutes + 720) / 1_440, ["d", "日", "天"]),
    };
    let unit = LocalizedText::new(western, western, ja, zh).get(lang);
    format!("{amount} {unit}")
}

const GREEN: Color32 = Color32::from_rgb(46, 204, 113);
const ORANGE: Color32 = Color32::from_rgb(245, 130, 56);

impl ChessAcademyApp {
    pub(super) fn next_puzzle(&mut self) {
        let next = self.trainer.next(now_secs(), &mut Rng::from_entropy());
        self.puzzles_open = true;
        self.puzzle = next.map(|i| PuzzleRun::new(i, self.trainer.is_review(&all_puzzles()[i])));
        self.set_up_puzzle();
    }

    /// Puts the current puzzle on the board again, keeping what is known about the attempt.
    pub(super) fn resume_puzzle(&mut self) {
        match self.puzzle.take() {
            Some(old) if old.feedback != Feedback::Solved => {
                self.puzzle = Some(PuzzleRun {
                    clean: old.clean,
                    recorded: old.recorded,
                    ..PuzzleRun::new(old.index, old.was_review)
                });
                self.set_up_puzzle();
            }
            _ => self.next_puzzle(),
        }
    }

    fn set_up_puzzle(&mut self) {
        self.chess_selected = None;
        self.chess_dragging = None;
        self.chess_last_move = None;
        self.chess_hint_arrow = None;
        self.chess_promo_pending = None;
        let Some(run) = &self.puzzle else {
            return;
        };
        self.chess_pos = Position::from_fen(run.puzzle().fen).expect("valid puzzle");
        // The opponent moves first.
        self.chess_flipped = self.chess_pos.side_to_move == Color::White;
        self.chess_eval_white_cp = ai::evaluate_white_pov(&self.chess_pos);
    }

    fn play_on_puzzle_board(&mut self, mv: ChessMove) {
        self.chess_pos = self.chess_pos.make_move_unchecked(mv);
        self.chess_last_move = Some((mv.from, mv.to));
        self.chess_eval_white_cp = ai::evaluate_white_pov(&self.chess_pos);
    }

    /// Plays the opponent's moves when their time comes, and picks up explanations.
    pub(super) fn poll_puzzle(&mut self, ctx: &egui::Context) {
        // In any other place, the chess board holds something else. Coming back sets the exercise
        // up again.
        if self.mode != AppMode::Academy || self.game != GameKind::Chess || !self.puzzles_open {
            return;
        }
        let Some(run) = &mut self.puzzle else {
            return;
        };
        match Job::poll(&mut run.explanation) {
            Some(JobState::Running) => ctx.request_repaint(),
            Some(JobState::Done(reason)) => {
                run.reason = reason;
                ctx.request_repaint();
            }
            Some(JobState::Failed) | None => {}
        }
        let Some(at) = run.opponent_moves_at else {
            return;
        };
        let wait = at.saturating_duration_since(Instant::now());
        if !wait.is_zero() {
            ctx.request_repaint_after(wait);
            return;
        }
        let uci = run.puzzle().moves[run.ply];
        run.ply += 1;
        run.opponent_moves_at = None;
        match self.chess_pos.find_legal_move_uci(uci) {
            Some(mv) => self.play_on_puzzle_board(mv),
            None => self.resume_puzzle(), // Not its position, so start again.
        }
        ctx.request_repaint();
    }

    pub(super) fn handle_puzzle_move(&mut self, mv: ChessMove) {
        self.chess_selected = None;
        self.chess_hint_arrow = None;
        self.chess_promo_pending = None;
        let Some(run) = self.puzzle.as_mut().filter(|r| r.awaits_player()) else {
            return;
        };
        let puzzle = run.puzzle();
        let before = self.chess_pos.clone();
        let after = before.make_move_unchecked(mv);
        // As on Lichess, any mate is as good as the one in the solution.
        let mates = after.is_in_check(after.side_to_move) && after.generate_legal_moves().is_empty();
        run.reason = None;
        run.explanation = None;

        if !mates && !mv.matches_uci(puzzle.moves[run.ply]) {
            run.clean = false;
            run.feedback = Feedback::Wrong;
            run.explanation = Some(Job::start(move || coach::why_it_fails(&before, mv)));
            self.record_puzzle();
            return;
        }

        run.ply += 1;
        run.hints = 0;
        if mates || run.ply >= puzzle.moves.len() {
            run.feedback = Feedback::Solved;
            run.explanation = Some(Job::start(move || explain_solution(puzzle)));
            self.record_puzzle();
        } else {
            run.feedback = Feedback::Right;
            run.opponent_moves_at = Some(Instant::now() + REPLY_DELAY);
        }
        self.play_on_puzzle_board(mv);
    }

    /// Only the first outcome of an attempt counts.
    fn record_puzzle(&mut self) {
        if let Some(run) = self.puzzle.as_mut().filter(|r| !r.recorded) {
            run.recorded = true;
            self.trainer.record(run.puzzle(), run.clean, now_secs());
        }
    }

    /// First the idea, then the piece to move, then the move itself.
    fn puzzle_hint(&mut self) {
        let Some(run) = self.puzzle.as_mut().filter(|r| r.awaits_player()) else {
            return;
        };
        run.hints = (run.hints + 1).min(3);
        run.clean = false;
        run.feedback = Feedback::None;
        run.reason = None;
        run.explanation = None;
        run.idea = Some(run.puzzle().hint(run.ply, &self.chess_pos));
        if run.hints == 3 {
            let uci = run.puzzle().moves[run.ply];
            self.chess_hint_arrow = self.chess_pos.find_legal_move_uci(uci).map(|m| (m.from, m.to));
        }
        self.record_puzzle();
    }

    pub(super) fn render_puzzle_panel(&mut self, ui: &mut egui::Ui, palette: theme::Palette) {
        let lang = self.lang;
        card_frame(palette).show(ui, |ui| {
            ui.label(RichText::new(TITLE.get(lang)).strong().color(palette.accent));
            ui.label(RichText::new(INTRO.get(lang)).small().color(palette.muted));
            ui.add_space(6.0);
            let (pending, due) = self.trainer.review_counts(now_secs());
            ui.label(
                RichText::new(format!("{}: {}", YOUR_LEVEL.get(lang), self.trainer.rating()))
                    .strong()
                    .size(15.0),
            );
            ui.label(
                RichText::new(format!(
                    "{}: {pending}  ·  {}: {due}",
                    TO_REVIEW.get(lang),
                    DUE_NOW.get(lang)
                ))
                .small(),
            );
            ui.add_space(6.0);

            let name = |theme: Option<PuzzleTheme>| {
                theme.map_or(ALL_THEMES, PuzzleTheme::label).get(lang)
            };
            let mut chosen = self.trainer.theme;
            egui::ComboBox::from_id_salt("puzzle_theme")
                .width(260.0)
                .height(400.0)
                .selected_text(name(chosen))
                .show_ui(ui, |ui| {
                    for theme in std::iter::once(None).chain(PuzzleTheme::ALL.map(Some)) {
                        let (seen, total) = self.trainer.progress(theme);
                        let label = format!("{}  {seen}/{total}", name(theme));
                        ui.selectable_value(&mut chosen, theme, label);
                    }
                });
            if chosen != self.trainer.theme {
                self.trainer.theme = chosen;
                self.next_puzzle();
            }
        });
        ui.add_space(10.0);

        card_frame(palette).show(ui, |ui| {
            let Some(run) = &self.puzzle else {
                let Some((count, wait)) = self.trainer.next_reviews(now_secs()) else {
                    ui.label(RichText::new(THEME_DONE.get(lang)).strong().size(15.0));
                    return;
                };
                if wait == 0 {
                    self.next_puzzle();
                    return;
                }
                ui.label(RichText::new(THEME_WAITS.get(lang)).strong().size(15.0));
                let first = format!("{}: {}", FIRST_ONE_IN.get(lang), short_time(wait, lang));
                ui.label(format!("{}: {count}  ·  {first}", TO_REVIEW.get(lang)));
                ui.ctx().request_repaint_after(Duration::from_secs(wait.min(30)));
                return;
            };
            let puzzle = run.puzzle();
            let solved = run.feedback == Feedback::Solved;

            // With mixed themes, finding out the theme is part of the exercise.
            if solved || self.trainer.theme.is_some() {
                ui.label(RichText::new(puzzle.theme.label().get(lang)).strong().size(16.0));
            }
            let black = Position::from_fen(puzzle.fen)
                .is_ok_and(|start| start.side_to_move == Color::White);
            let goal = if run.ply == 0 {
                WATCH
            } else if black {
                BLACK_TO_PLAY
            } else {
                WHITE_TO_PLAY
            };
            if !solved {
                ui.label(RichText::new(goal.get(lang)).strong().size(14.0));
            }
            let mut details = format!("{}: {}", DIFFICULTY.get(lang), puzzle.rating);
            if run.was_review {
                details = format!("{} · {details}", REVIEW_BADGE.get(lang));
            }
            ui.horizontal(|ui| {
                ui.label(RichText::new(details).small().color(palette.muted));
                if solved {
                    let url = format!("https://lichess.org/training/{}", puzzle.id);
                    ui.hyperlink_to(RichText::new("Lichess").small(), url);
                }
            });
            ui.add_space(6.0);

            let reason = run.reason.as_ref().map(|r| r.text(lang));
            match run.feedback {
                Feedback::None => {}
                Feedback::Right => {
                    ui.label(RichText::new(RIGHT.get(lang)).strong().color(GREEN));
                }
                Feedback::Wrong => {
                    ui.label(RichText::new(WRONG.get(lang)).strong().color(ORANGE));
                    if let Some(reason) = reason {
                        ui.label(RichText::new(reason).size(13.0));
                    }
                }
                Feedback::Solved => {
                    let text = if run.clean { SOLVED_CLEAN } else { SOLVED_WITH_HELP };
                    ui.label(RichText::new(text.get(lang)).strong().color(GREEN));
                    // "It wins the rook" does not tell how: the idea of the theme does.
                    let names_theme =
                        !matches!(run.reason, None | Some(Reason::Plays(Tactic::Wins { .. })));
                    if !names_theme && run.explanation.is_none() {
                        ui.label(RichText::new(puzzle.theme.idea().get(lang)).size(13.0));
                    }
                    if let Some(reason) = reason {
                        ui.label(RichText::new(reason).size(13.0));
                    }
                }
            }
            if let Some(idea) = run.idea.filter(|_| run.hints >= 1) {
                ui.label(RichText::new(idea.get(lang)).size(13.0));
            }
            if run.hints >= 2 {
                if let Some(piece) = self.piece_to_move(run) {
                    ui.label(RichText::new(look_at(piece, lang)).size(13.0));
                }
            }
            ui.add_space(8.0);
            let can_move = run.awaits_player();
            ui.horizontal(|ui| {
                if solved {
                    if ui.button(RichText::new(NEXT.get(lang)).strong()).clicked() {
                        self.next_puzzle();
                    }
                } else if ui
                    .add_enabled(can_move, egui::Button::new(UiText::BTN_HINT.get(lang)))
                    .clicked()
                {
                    self.puzzle_hint();
                }
            });
        });
    }

    fn piece_to_move(&self, run: &PuzzleRun) -> Option<Placed> {
        let mv = self.chess_pos.find_legal_move_uci(run.puzzle().moves.get(run.ply)?)?;
        Some(Placed { kind: self.chess_pos.piece_at(mv.from)?.kind, sq: mv.from })
    }

    pub(super) fn puzzles_label(lang: Lang) -> &'static str {
        TITLE.get(lang)
    }
}

/// What the player's first move in the solution achieves, when it can be named and it is what the
/// puzzle is about.
fn explain_solution(puzzle: &Puzzle) -> Option<Reason> {
    let start = Position::from_fen(puzzle.fen).ok()?;
    let pos = start.make_move_unchecked(start.find_legal_move_uci(puzzle.moves[0])?);
    let mv = pos.find_legal_move_uci(puzzle.moves[1])?;
    let tactic = match puzzle.theme {
        // The mate on the board speaks for itself.
        PuzzleTheme::MateIn1 | PuzzleTheme::MateIn2 => return None,
        _ => tactics::find_tactic(&pos, mv)?,
    };
    let fits = match tactic {
        Tactic::Wins { .. } => true,
        Tactic::Capture { .. } => puzzle.theme == PuzzleTheme::HangingPiece,
        Tactic::Fork { .. } => puzzle.theme == PuzzleTheme::Fork,
        Tactic::Pin { .. } => puzzle.theme == PuzzleTheme::Pin,
        Tactic::Skewer { .. } => puzzle.theme == PuzzleTheme::Skewer,
        Tactic::Discovered { .. } => puzzle.theme == PuzzleTheme::DiscoveredAttack,
    };
    fits.then_some(Reason::Plays(tactic))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::chess::academy::ChessTrack;

    fn open(id: &str) -> ChessAcademyApp {
        let mut app = ChessAcademyApp::new();
        app.enter_academy_mode();
        app.next_puzzle();
        let index = all_puzzles().iter().position(|p| p.id == id).unwrap();
        app.puzzle = Some(PuzzleRun::new(index, false));
        app.set_up_puzzle();
        opponent_moves(&mut app);
        app
    }

    /// Lets the opponent's move happen without waiting.
    fn opponent_moves(app: &mut ChessAcademyApp) {
        if let Some(at) = app.puzzle.as_mut().and_then(|r| r.opponent_moves_at.as_mut()) {
            *at = Instant::now();
        }
        app.poll_puzzle(&egui::Context::default());
    }

    fn play(app: &mut ChessAcademyApp, uci: &str) {
        let mv = app.chess_pos.find_legal_move_uci(uci).expect("legal move");
        app.apply_chess_player_move(mv);
    }

    fn solve(app: &mut ChessAcademyApp) {
        while let Some(run) = app.puzzle.as_ref().filter(|r| r.feedback != Feedback::Solved) {
            let uci = run.puzzle().moves[run.ply];
            play(app, uci);
            opponent_moves(app);
        }
    }

    fn first_with(theme: PuzzleTheme) -> &'static str {
        all_puzzles().iter().find(|p| p.theme == theme).unwrap().id
    }

    #[test]
    fn every_puzzle_can_be_solved_on_the_board() {
        let mut app = open(first_with(PuzzleTheme::Fork));
        for (index, puzzle) in all_puzzles().iter().enumerate() {
            app.puzzle = Some(PuzzleRun::new(index, false));
            app.set_up_puzzle();
            assert!(!app.puzzle.as_ref().unwrap().awaits_player());
            opponent_moves(&mut app);
            // The player sits at the bottom.
            assert_eq!(app.chess_flipped, app.chess_pos.side_to_move == Color::Black);
            solve(&mut app);
            assert!(app.puzzle.as_ref().unwrap().clean, "{}", puzzle.id);
        }
        assert_eq!(app.trainer.progress(None).0, all_puzzles().len());
        assert_eq!(app.trainer.review_counts(u64::MAX), (0, 0));
    }

    #[test]
    fn a_mistake_is_explained_and_comes_back() {
        let mut app = open(first_with(PuzzleTheme::MateIn1));
        let before = app.chess_pos.clone();
        let solution = app.puzzle.as_ref().unwrap().puzzle().moves[1];
        let wrong = before
            .generate_legal_moves()
            .into_iter()
            .find(|m| {
                let next = before.make_move_unchecked(*m);
                !m.matches_uci(solution) && !next.generate_legal_moves().is_empty()
            })
            .unwrap();
        app.apply_chess_player_move(wrong);
        assert_eq!(app.puzzle.as_ref().unwrap().feedback, Feedback::Wrong);
        assert_eq!(app.chess_pos.to_fen(), before.to_fen(), "the board must not change");
        assert_eq!(app.trainer.review_counts(0).0, 1);
        let level = app.trainer.rating();

        // Solving it afterwards neither erases the mistake nor counts twice.
        solve(&mut app);
        let run = app.puzzle.as_ref().unwrap();
        assert!(run.feedback == Feedback::Solved && !run.clean);
        assert_eq!((app.trainer.review_counts(0).0, app.trainer.rating()), (1, level));
    }

    #[test]
    fn hints_go_step_by_step_and_mean_a_review() {
        let mut app = open(first_with(PuzzleTheme::Fork));
        app.puzzle_hint();
        app.puzzle_hint();
        assert!(app.chess_hint_arrow.is_none());
        app.puzzle_hint();
        let uci = app.puzzle.as_ref().unwrap().puzzle().moves[1];
        let mv = app.chess_pos.find_legal_move_uci(uci).unwrap();
        assert_eq!(app.chess_hint_arrow, Some((mv.from, mv.to)));
        assert_eq!(app.trainer.review_counts(0).0, 1);
    }

    #[test]
    fn leaving_and_coming_back_does_not_wipe_a_mistake() {
        let mut app = open(first_with(PuzzleTheme::Pin));
        app.puzzle_hint();
        let index = app.puzzle.as_ref().unwrap().index;
        app.enter_play_mode();
        assert_eq!(app.chess_pos.to_fen(), Position::starting().to_fen());
        app.poll_puzzle(&egui::Context::default());
        app.enter_academy_mode();
        let run = app.puzzle.as_ref().unwrap();
        assert!(run.index == index && !run.clean && run.recorded);
        opponent_moves(&mut app);
        solve(&mut app);
        assert_eq!(app.trainer.review_counts(0).0, 1);

        // Back to the lessons.
        let lesson = crate::games::chess::academy::lessons_in_track(ChessTrack::Tactics)[0].0;
        app.load_chess_lesson(lesson);
        assert!(!app.puzzles_open);
    }

    #[test]
    fn explanations_of_solutions_fit_their_puzzles() {
        let mut named = 0;
        let mut total = 0;
        for puzzle in all_puzzles().iter().filter(|p| p.theme == PuzzleTheme::Fork).step_by(4) {
            total += 1;
            if let Some(Reason::Plays(Tactic::Fork { by, .. })) = explain_solution(puzzle) {
                assert!(puzzle.moves[1].ends_with(&crate::games::chess::board::sq_name(by.sq)));
                named += 1;
            }
        }
        assert!(named * 2 > total, "only {named} of {total} forks were recognized");
    }

    #[test]
    fn waiting_times_are_short_and_round() {
        let shown = [1, 600, 3 * 3_600, 86_400, 3 * 86_400, 7 * 86_400 - 5];
        let texts = shown.map(|s| short_time(s, Lang::Es));
        assert_eq!(texts, ["1 min", "10 min", "3 h", "24 h", "3 d", "7 d"]);
    }

    #[test]
    fn the_opponent_only_moves_on_the_board_of_the_exercise() {
        let mut app = open(first_with(PuzzleTheme::Pin));
        app.next_puzzle();
        // The exercise is left halfway, and the academy visited again for another game: the chess
        // board holds the game in progress.
        app.enter_play_mode();
        app.game = GameKind::Go;
        app.enter_academy_mode();
        opponent_moves(&mut app);
        assert_eq!(app.chess_pos.to_fen(), Position::starting().to_fen());
        app.game = GameKind::Chess;
        app.resume_chess_academy();
        opponent_moves(&mut app);
        solve(&mut app);
        assert_eq!(app.puzzle.as_ref().unwrap().feedback, Feedback::Solved);
    }
}
