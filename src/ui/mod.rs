pub mod board_renderers;
pub mod chess_renderer;
pub mod fit;
mod job;
mod persistence;
mod puzzles;
pub mod sprites_3d;
pub mod theme;

use std::collections::HashSet;
use std::time::Instant;

use eframe::egui::{self, Color32, RichText, Rounding, Stroke, Vec2};

use crate::games::checkers::{checkers_lessons, CheckersBoard, CheckersColor, CheckersMove, CheckersStatus};
use crate::games::chess::academy::{all_lessons, lessons_in_track, ChessTrack};
use crate::games::chess::ai;
use crate::games::chess::board::{localize_san, ChessMove, Color, GameStatus, PieceKind, Position};
use crate::games::chess::coach::{self, CoachFeedback};
use crate::games::chess::puzzles::Trainer;
use crate::games::chinese_checkers::{cc_lessons, CcBoard, CcMove, CcPlayer, CcStatus, Hex};
use crate::games::go::{go_lessons, GoBoard, Stone};
use crate::games::gomoku::{gomoku_lessons, GomokuBoard, GomokuStatus, GomokuStone};
use crate::games::{AppMode, Difficulty, GameKind};
use crate::i18n::{Lang, UiText};
use crate::ui::board_renderers::BoardPointerAction;
use crate::ui::chess_renderer::{draw_piece_preview, render_chess_board, ArrowKind, ChessBoardAction, ChessRenderOptions};
use crate::ui::sprites_3d::{SpriteImages, Sprites3D};
use crate::ui::job::{Job, JobState};
use crate::ui::puzzles::PuzzleRun;
use crate::ui::theme::ThemeKind;

/// Position, SAN and UCI move lists, and last move, as they were before a move.
type ChessUndo = (Position, Vec<String>, Vec<String>, Option<(u8, u8)>);

type SavedChessPlay = (
    Position,
    Vec<ChessUndo>,
    Vec<String>,
    Vec<String>,
    Option<(u8, u8)>,
    bool,
    i32,
    Option<CoachFeedback>,
);

pub struct ChessAcademyApp {
    lang: Lang,
    theme: ThemeKind,
    game: GameKind,
    mode: AppMode,
    difficulty: Difficulty,
    show_coach_overlays: bool,
    show_safe_dots: bool,
    view_3d: bool,
    sprites: Option<Sprites3D>,
    /// Size of the sprites in use or on their way.
    sprites_size: usize,
    sprites_job: Option<Job<SpriteImages>>,
    /// Size that the sprites should have for the current window, and since when.
    sprites_wanted: (usize, Instant),
    /// Zoom in use, once the size of the window is known.
    zoom: Option<f32>,
    /// What the player's own zoom (Ctrl and + or -) multiplies the one for the window by.
    user_zoom: f32,
    /// Smallest window asked for, and the scale of the monitor it was asked on.
    min_window: Option<(Vec2, f32)>,

    // --- Chess state ---
    chess_pos: Position,
    chess_undo: Vec<ChessUndo>,
    chess_san_history: Vec<String>,
    chess_uci_history: Vec<String>,
    chess_selected: Option<u8>,
    chess_dragging: Option<u8>,
    chess_last_move: Option<(u8, u8)>,
    chess_flipped: bool,
    chess_eval_white_cp: i32,
    chess_coach_feedback: Option<CoachFeedback>,
    /// Verdict on the last move, still being worked out.
    chess_coach_job: Option<Job<CoachFeedback>>,
    chess_hint_arrow: Option<(u8, u8)>,
    chess_promo_pending: Option<(u8, u8)>,
    chess_ai_job: Option<Job<Option<ChessMove>>>,
    chess_hint_job: Option<Job<Option<ChessMove>>>,
    chess_track: ChessTrack,
    chess_lesson_idx: usize,
    chess_lesson_step: usize,
    chess_lesson_hint_level: u8,
    chess_lesson_done: bool,
    chess_lesson_msg: Option<(bool, String)>,
    /// The Academy shows the exercises instead of a lesson.
    puzzles_open: bool,
    /// `None` when the chosen theme has no exercises left.
    puzzle: Option<PuzzleRun>,
    trainer: Trainer,

    // --- Checkers state ---
    chk_board: CheckersBoard,
    chk_selected: Option<(usize, usize)>,
    chk_dragging: Option<(usize, usize)>,
    chk_hint: Option<CheckersMove>,
    chk_lesson_idx: usize,
    chk_lesson_done: bool,
    chk_msg: Option<(bool, String)>,

    // --- Chinese Checkers state ---
    cc_board: CcBoard,
    cc_selected: Option<Hex>,
    cc_dragging: Option<Hex>,
    cc_hint: Option<CcMove>,
    cc_ai_job: Option<Job<Option<CcMove>>>,
    cc_hint_job: Option<Job<Option<CcMove>>>,
    cc_lesson_idx: usize,
    cc_lesson_done: bool,
    cc_msg: Option<(bool, String)>,

    // --- Go 9x9 state ---
    go_board: GoBoard,
    go_hint: Option<(usize, usize)>,
    go_ai_job: Option<Job<Option<(usize, usize)>>>,
    go_hint_job: Option<Job<Option<(usize, usize)>>>,
    go_lesson_idx: usize,
    go_lesson_done: bool,
    go_msg: Option<(bool, String)>,

    // --- Gomoku 15x15 state ---
    gm_board: GomokuBoard,
    gm_hint: Option<(usize, usize)>,
    gm_lesson_idx: usize,
    gm_lesson_done: bool,
    gm_msg: Option<(bool, String)>,

    // Saved Play-vs-AI snapshots when switching into Academy mode.
    saved_chess_play: Option<SavedChessPlay>,
    saved_chk_play: Option<CheckersBoard>,
    saved_cc_play: Option<CcBoard>,
    saved_go_play: Option<GoBoard>,
    saved_gm_play: Option<GomokuBoard>,

    // Completed lesson IDs across all games.
    completed_lessons: HashSet<&'static str>,
}

impl Default for ChessAcademyApp {
    fn default() -> Self {
        Self::new()
    }
}

impl ChessAcademyApp {
    pub fn new() -> Self {
        Self {
            lang: Lang::Es,
            theme: ThemeKind::Walnut,
            game: GameKind::Chess,
            mode: AppMode::PlayVsAi,
            difficulty: Difficulty::Club,
            show_coach_overlays: true,
            show_safe_dots: true,
            view_3d: true,
            sprites: None,
            sprites_size: 0,
            sprites_job: None,
            sprites_wanted: (0, Instant::now()),
            zoom: None,
            user_zoom: 1.0,
            min_window: None,

            chess_pos: Position::starting(),
            chess_undo: Vec::new(),
            chess_san_history: Vec::new(),
            chess_uci_history: Vec::new(),
            chess_selected: None,
            chess_dragging: None,
            chess_last_move: None,
            chess_flipped: false,
            chess_eval_white_cp: 0,
            chess_coach_feedback: None,
            chess_coach_job: None,
            chess_hint_arrow: None,
            chess_promo_pending: None,
            chess_ai_job: None,
            chess_hint_job: None,
            chess_track: ChessTrack::Movements,
            chess_lesson_idx: 0,
            chess_lesson_step: 0,
            chess_lesson_hint_level: 0,
            chess_lesson_done: false,
            chess_lesson_msg: None,
            puzzles_open: false,
            puzzle: None,
            trainer: Trainer::default(),

            chk_board: CheckersBoard::new(),
            chk_selected: None,
            chk_dragging: None,
            chk_hint: None,
            chk_lesson_idx: 0,
            chk_lesson_done: false,
            chk_msg: None,

            cc_board: CcBoard::new(),
            cc_selected: None,
            cc_dragging: None,
            cc_hint: None,
            cc_ai_job: None,
            cc_hint_job: None,
            cc_lesson_idx: 0,
            cc_lesson_done: false,
            cc_msg: None,

            go_board: GoBoard::new(),
            go_hint: None,
            go_ai_job: None,
            go_hint_job: None,
            go_lesson_idx: 0,
            go_lesson_done: false,
            go_msg: None,

            gm_board: GomokuBoard::new(),
            gm_hint: None,
            gm_lesson_idx: 0,
            gm_lesson_done: false,
            gm_msg: None,

            saved_chess_play: None,
            saved_chk_play: None,
            saved_cc_play: None,
            saved_go_play: None,
            saved_gm_play: None,

            completed_lessons: HashSet::new(),
        }
    }

    fn clear_active_pointers(&mut self) {
        self.chess_selected = None;
        self.chess_dragging = None;
        self.chk_selected = None;
        self.chk_dragging = None;
        self.cc_selected = None;
        self.cc_dragging = None;
    }

    fn enter_academy_mode(&mut self) {
        if self.mode == AppMode::Academy {
            return;
        }
        self.saved_chess_play = Some((
            self.chess_pos.clone(),
            self.chess_undo.clone(),
            self.chess_san_history.clone(),
            self.chess_uci_history.clone(),
            self.chess_last_move,
            self.chess_flipped,
            self.chess_eval_white_cp,
            self.chess_coach_feedback.clone(),
        ));
        self.saved_chk_play = Some(self.chk_board.clone());
        self.saved_cc_play = Some(self.cc_board.clone());
        self.saved_go_play = Some(self.go_board.clone());
        self.saved_gm_play = Some(self.gm_board.clone());
        self.clear_active_pointers();
        // The saved games may be waiting for the AI; its reply is requested again on return.
        self.chess_ai_job = None;
        self.cc_ai_job = None;
        self.go_ai_job = None;
        self.chess_hint_job = None;
        self.cc_hint_job = None;
        self.go_hint_job = None;
        self.mode = AppMode::Academy;
        match self.game {
            GameKind::Chess => self.resume_chess_academy(),
            GameKind::Checkers => self.load_checkers_lesson(self.chk_lesson_idx),
            GameKind::ChineseCheckers => self.load_cc_lesson(self.cc_lesson_idx),
            GameKind::Go => self.load_go_lesson(self.go_lesson_idx),
            GameKind::Gomoku => self.load_gomoku_lesson(self.gm_lesson_idx),
        }
    }

    fn enter_play_mode(&mut self) {
        if self.mode == AppMode::PlayVsAi {
            return;
        }
        if let Some((pos, undo, san, uci, last, flipped, eval_cp, fb)) = self.saved_chess_play.take() {
            self.chess_pos = pos;
            self.chess_undo = undo;
            self.chess_san_history = san;
            self.chess_uci_history = uci;
            self.chess_last_move = last;
            self.chess_flipped = flipped;
            self.chess_eval_white_cp = eval_cp;
            self.chess_coach_feedback = fb;
        }
        if let Some(b) = self.saved_chk_play.take() {
            self.chk_board = b;
        }
        if let Some(b) = self.saved_cc_play.take() {
            self.cc_board = b;
        }
        if let Some(b) = self.saved_go_play.take() {
            self.go_board = b;
        }
        if let Some(b) = self.saved_gm_play.take() {
            self.gm_board = b;
        }
        self.chess_hint_arrow = None;
        self.chk_hint = None;
        self.cc_hint = None;
        self.go_hint = None;
        self.gm_hint = None;
        self.chess_promo_pending = None;
        self.clear_active_pointers();
        self.mode = AppMode::PlayVsAi;
    }

    // -------------------------------------------------------------------------
    // Chess actions
    // -------------------------------------------------------------------------
    fn new_chess_game(&mut self) {
        self.chess_pos = Position::starting();
        self.chess_undo.clear();
        self.chess_san_history.clear();
        self.chess_uci_history.clear();
        self.chess_selected = None;
        self.chess_dragging = None;
        self.chess_last_move = None;
        self.chess_eval_white_cp = 0;
        self.chess_coach_feedback = None;
        self.chess_coach_job = None;
        self.chess_hint_arrow = None;
        self.chess_hint_job = None;
        self.chess_promo_pending = None;
        self.chess_ai_job = None;
    }

    /// Back to the exercise or lesson the player was at.
    fn resume_chess_academy(&mut self) {
        if self.puzzles_open {
            self.resume_puzzle();
        } else {
            self.load_chess_lesson(self.chess_lesson_idx);
        }
    }

    fn load_chess_lesson(&mut self, idx: usize) {
        self.puzzles_open = false;
        self.puzzle = None;
        let lessons = all_lessons();
        let clamped = idx.min(lessons.len() - 1);
        let lesson = &lessons[clamped];
        self.chess_lesson_idx = clamped;
        self.chess_track = lesson.track;
        self.chess_lesson_step = 0;
        self.chess_lesson_hint_level = 0;
        self.chess_lesson_done = false;
        self.chess_lesson_msg = None;
        self.chess_selected = None;
        self.chess_last_move = None;
        self.chess_hint_arrow = None;
        self.chess_promo_pending = None;
        self.chess_ai_job = None;
        self.chess_pos = Position::from_fen(lesson.fen).unwrap_or_else(|_| Position::starting());
        self.chess_flipped = lesson.player_color == Color::Black;
        self.chess_eval_white_cp = ai::evaluate_white_pov(&self.chess_pos);
    }

    fn apply_chess_player_move(&mut self, mv: ChessMove) {
        if self.mode == AppMode::Academy {
            self.handle_chess_academy_move(mv);
            return;
        }

        let pos_before = self.chess_pos.clone();
        let san = pos_before.move_to_san(mv);
        let uci = mv.to_uci();

        self.chess_undo.push((
            pos_before.clone(),
            self.chess_san_history.clone(),
            self.chess_uci_history.clone(),
            self.chess_last_move,
        ));

        self.chess_san_history.push(san);
        self.chess_uci_history.push(uci);
        self.chess_pos = pos_before.make_move_unchecked(mv);
        self.chess_last_move = Some((mv.from, mv.to));
        self.chess_selected = None;
        self.chess_hint_arrow = None;
        self.chess_hint_job = None;
        self.chess_promo_pending = None;

        // The coach studies the player's move on its own thread.
        self.chess_coach_feedback = None;
        let history = self.chess_uci_history.clone();
        self.chess_coach_job =
            Some(Job::start(move || coach::evaluate_player_move(&pos_before, mv, &history)));
        self.chess_eval_white_cp = ai::evaluate_white_pov(&self.chess_pos);

        self.request_chess_ai_reply();
    }

    /// Starts the AI's search on a background thread whenever a game is waiting for Black's move
    /// and nobody is thinking about it yet.
    fn request_chess_ai_reply(&mut self) {
        if self.mode != AppMode::PlayVsAi
            || self.chess_ai_job.is_some()
            || self.chess_pos.side_to_move != Color::Black
            || self.chess_pos.game_status() != GameStatus::Ongoing
        {
            return;
        }
        let ai_pos = self.chess_pos.clone();
        let diff = self.difficulty;
        self.chess_ai_job = Some(Job::start(move || ai::choose_move(&ai_pos, diff)));
    }

    fn handle_chess_academy_move(&mut self, mv: ChessMove) {
        if self.puzzles_open {
            self.handle_puzzle_move(mv);
            return;
        }
        let lesson = &all_lessons()[self.chess_lesson_idx];
        if self.chess_lesson_done || self.chess_lesson_step >= lesson.steps.len() {
            return;
        }
        let step = &lesson.steps[self.chess_lesson_step];
        if mv.matches_uci(step.expected_uci) {
            self.chess_pos = self.chess_pos.make_move_unchecked(mv);
            self.chess_last_move = Some((mv.from, mv.to));
            self.chess_selected = None;
            self.chess_hint_arrow = None;
            self.chess_promo_pending = None;
            self.chess_lesson_hint_level = 0;

            let exp = step.explanation.get(self.lang).to_string();
            if let Some(reply_uci) = step.auto_reply_uci {
                if let Some(reply_mv) = self.chess_pos.find_legal_move_uci(reply_uci) {
                    self.chess_pos = self.chess_pos.make_move_unchecked(reply_mv);
                    self.chess_last_move = Some((reply_mv.from, reply_mv.to));
                }
            }

            self.chess_lesson_step += 1;
            if self.chess_lesson_step >= lesson.steps.len() {
                self.chess_lesson_done = true;
                self.completed_lessons.insert(lesson.id);
            }
            self.chess_eval_white_cp = ai::evaluate_white_pov(&self.chess_pos);
            self.chess_lesson_msg = Some((true, exp));
        } else {
            self.chess_selected = None;
            self.chess_promo_pending = None;
            self.chess_lesson_msg = Some((false, UiText::LESSON_WRONG_MOVE.get(self.lang).to_string()));
        }
    }

    /// Takes back the player's last move. If it was an error, points at the better one, now that
    /// the board is again the one it was meant for.
    fn undo_chess_move(&mut self) {
        let Some((prev_pos, prev_san, prev_uci, prev_last)) = self.chess_undo.pop() else {
            return;
        };
        self.chess_pos = prev_pos;
        self.chess_san_history = prev_san;
        self.chess_uci_history = prev_uci;
        self.chess_last_move = prev_last;
        self.chess_selected = None;
        self.chess_dragging = None;
        self.chess_promo_pending = None;
        self.chess_coach_job = None;
        self.chess_hint_job = None;
        self.chess_hint_arrow = self
            .chess_coach_feedback
            .take()
            .filter(|_| self.show_coach_overlays)
            .and_then(|fb| fb.better)
            .map(|better| (better.from, better.to));
        self.chess_eval_white_cp = ai::evaluate_white_pov(&self.chess_pos);
    }

    /// Picks up the coach's verdict. During a lesson it waits, as it belongs to the paused game.
    fn poll_chess_coach(&mut self, ctx: &egui::Context) {
        if self.mode != AppMode::PlayVsAi {
            return;
        }
        match Job::poll(&mut self.chess_coach_job) {
            Some(JobState::Running) => ctx.request_repaint(),
            Some(JobState::Done(feedback)) => self.chess_coach_feedback = Some(feedback),
            Some(JobState::Failed) | None => {}
        }
    }

    fn poll_chess_ai(&mut self, ctx: &egui::Context) {
        self.request_chess_ai_reply();
        let reply = match Job::poll(&mut self.chess_ai_job) {
            Some(JobState::Running) => {
                ctx.request_repaint();
                None
            }
            Some(JobState::Done(reply)) => reply,
            // Any move keeps the game going.
            Some(JobState::Failed) => self.chess_pos.generate_legal_moves().pop(),
            None => None,
        };
        if let Some(mv) = reply {
            self.chess_san_history.push(self.chess_pos.move_to_san(mv));
            self.chess_uci_history.push(mv.to_uci());
            self.chess_pos = self.chess_pos.make_move_unchecked(mv);
            self.chess_last_move = Some((mv.from, mv.to));
            self.chess_eval_white_cp = ai::evaluate_white_pov(&self.chess_pos);
            ctx.request_repaint();
        }
    }

    /// Same as `request_chess_ai_reply`, for North in Chinese Checkers and White in Go.
    fn request_board_ai_replies(&mut self) {
        if self.mode != AppMode::PlayVsAi {
            return;
        }
        let diff = self.difficulty;
        if self.cc_ai_job.is_none()
            && self.cc_board.turn == CcPlayer::North
            && self.cc_board.status() == CcStatus::Ongoing
        {
            let board = self.cc_board.clone();
            self.cc_ai_job = Some(Job::start(move || board.choose_ai_move(diff)));
        }
        if self.go_ai_job.is_none() && self.go_board.turn == Stone::White && !self.go_board.is_over()
        {
            let board = self.go_board.clone();
            self.go_ai_job = Some(Job::start(move || board.choose_ai_move(diff)));
        }
    }

    fn poll_board_ais(&mut self, ctx: &egui::Context) {
        self.request_board_ai_replies();
        match Job::poll(&mut self.cc_ai_job) {
            Some(JobState::Running) => ctx.request_repaint(),
            Some(JobState::Done(Some(mv))) => {
                self.cc_board = self.cc_board.apply_move(&mv);
                ctx.request_repaint();
            }
            // Any move keeps the game going.
            Some(JobState::Failed) => {
                if let Some(mv) = self.cc_board.choose_ai_move(Difficulty::Novice) {
                    self.cc_board = self.cc_board.apply_move(&mv);
                }
            }
            Some(JobState::Done(None)) | None => {}
        }
        match Job::poll(&mut self.go_ai_job) {
            Some(JobState::Running) => ctx.request_repaint(),
            Some(JobState::Done(reply)) => {
                let played = reply.and_then(|(r, c)| self.go_board.play(r, c).ok());
                self.go_board = played.unwrap_or_else(|| self.go_board.pass());
                ctx.request_repaint();
            }
            Some(JobState::Failed) => self.go_board = self.go_board.pass(),
            None => {}
        }
    }

    /// Shows the hints asked for once they are ready.
    fn poll_hints(&mut self, ctx: &egui::Context) {
        match Job::poll(&mut self.chess_hint_job) {
            Some(JobState::Running) => ctx.request_repaint(),
            Some(JobState::Done(Some(mv))) => self.chess_hint_arrow = Some((mv.from, mv.to)),
            _ => {}
        }
        match Job::poll(&mut self.cc_hint_job) {
            Some(JobState::Running) => ctx.request_repaint(),
            Some(JobState::Done(Some(mv))) => {
                self.cc_selected = Some(mv.from());
                self.cc_hint = Some(mv);
            }
            _ => {}
        }
        match Job::poll(&mut self.go_hint_job) {
            Some(JobState::Running) => ctx.request_repaint(),
            Some(JobState::Done(point)) => self.go_hint = point,
            _ => {}
        }
    }

    fn handle_chess_action(&mut self, action: ChessBoardAction) {
        if self.chess_ai_job.is_some() || self.chess_promo_pending.is_some() {
            self.chess_dragging = None;
            return;
        }
        if self.mode == AppMode::PlayVsAi && self.chess_pos.game_status() != GameStatus::Ongoing {
            self.chess_dragging = None;
            return;
        }
        if self.mode == AppMode::Academy && !self.chess_academy_awaits_player() {
            self.chess_dragging = None;
            return;
        }

        match action {
            ChessBoardAction::None => {}
            ChessBoardAction::Cancel => {
                self.chess_selected = None;
                self.chess_dragging = None;
            }
            ChessBoardAction::Press(sq) => {
                // If clicking a legal target of an already-selected piece, move immediately.
                if let Some(from) = self.chess_selected {
                    if self.try_chess_move(from, sq) {
                        self.chess_dragging = None;
                        return;
                    }
                }
                // Otherwise select & start dragging an own piece.
                if let Some(p) = self.chess_pos.piece_at(sq) {
                    if p.color == self.chess_pos.side_to_move {
                        self.chess_selected = Some(sq);
                        self.chess_dragging = Some(sq);
                        return;
                    }
                }
                self.chess_selected = None;
                self.chess_dragging = None;
            }
            ChessBoardAction::Release(maybe_to) => {
                if let Some(from) = self.chess_dragging.take() {
                    if let Some(to) = maybe_to {
                        if to != from {
                            self.try_chess_move(from, to);
                        }
                    }
                    // If dropped on the same square or illegal square, keep selected for click-to-move!
                }
            }
        }
    }

    fn chess_academy_awaits_player(&self) -> bool {
        if self.puzzles_open {
            self.puzzle.as_ref().is_some_and(PuzzleRun::awaits_player)
        } else {
            !self.chess_lesson_done
        }
    }

    fn try_chess_move(&mut self, from: u8, to: u8) -> bool {
        let matching: Vec<ChessMove> = self
            .chess_pos
            .generate_legal_moves()
            .into_iter()
            .filter(|m| m.from == from && m.to == to)
            .collect();

        if matching.is_empty() {
            return false;
        }
        if matching.len() > 1 && matching[0].promotion.is_some() {
            self.chess_promo_pending = Some((from, to));
            return true;
        }
        self.apply_chess_player_move(matching[0]);
        true
    }

    // -------------------------------------------------------------------------
    // Other games actions
    // -------------------------------------------------------------------------
    fn load_checkers_lesson(&mut self, idx: usize) {
        let lessons = checkers_lessons();
        let clamped = idx.min(lessons.len() - 1);
        self.chk_lesson_idx = clamped;
        self.chk_board = (lessons[clamped].board_setup)();
        self.chk_selected = None;
        self.chk_hint = None;
        self.chk_lesson_done = false;
        self.chk_msg = None;
    }

    fn handle_checkers_action(&mut self, action: BoardPointerAction<(usize, usize)>) {
        if self.mode == AppMode::PlayVsAi && self.chk_board.status() != CheckersStatus::Ongoing {
            self.chk_dragging = None;
            return;
        }
        if self.mode == AppMode::Academy && self.chk_lesson_done {
            self.chk_dragging = None;
            return;
        }

        let legal = self.chk_board.legal_moves();
        match action {
            BoardPointerAction::None => {}
            BoardPointerAction::Cancel => {
                self.chk_selected = None;
                self.chk_dragging = None;
            }
            BoardPointerAction::Press(sq) => {
                if let Some(from) = self.chk_selected {
                    if self.try_checkers_move(from, sq, &legal) {
                        self.chk_dragging = None;
                        return;
                    }
                }
                if let Some(p) = self.chk_board.cells[sq.0][sq.1] {
                    if p.color == self.chk_board.turn && legal.iter().any(|m| m.from() == sq) {
                        self.chk_selected = Some(sq);
                        self.chk_dragging = Some(sq);
                        return;
                    }
                }
                self.chk_selected = None;
                self.chk_dragging = None;
            }
            BoardPointerAction::Release(maybe_to) => {
                if let Some(from) = self.chk_dragging.take() {
                    if let Some(to) = maybe_to {
                        if to != from {
                            self.try_checkers_move(from, to, &legal);
                        }
                    }
                }
            }
        }
    }

    fn try_checkers_move(&mut self, from: (usize, usize), to: (usize, usize), legal: &[CheckersMove]) -> bool {
        let Some(mv) = legal.iter().find(|m| m.from() == from && m.to() == to) else {
            return false;
        };
        if self.mode == AppMode::Academy {
            let lesson = &checkers_lessons()[self.chk_lesson_idx];
            if mv.from() == lesson.expected_from && mv.to() == lesson.expected_to {
                self.chk_board = self.chk_board.apply_move(mv);
                self.chk_lesson_done = true;
                self.completed_lessons.insert(lesson.id);
                self.chk_msg = Some((true, UiText::LESSON_COMPLETE.get(self.lang).to_string()));
            } else {
                self.chk_msg = Some((false, UiText::LESSON_WRONG_MOVE.get(self.lang).to_string()));
            }
            self.chk_selected = None;
            self.chk_hint = None;
            return true;
        }

        self.chk_board = self.chk_board.apply_move(mv);
        self.chk_selected = None;
        self.chk_hint = None;
        if self.chk_board.status() == CheckersStatus::Ongoing && self.chk_board.turn == CheckersColor::Cream {
            if let Some(ai_mv) = self.chk_board.choose_ai_move(self.difficulty) {
                self.chk_board = self.chk_board.apply_move(&ai_mv);
            }
        }
        true
    }

    fn load_cc_lesson(&mut self, idx: usize) {
        let lessons = cc_lessons();
        let clamped = idx.min(lessons.len() - 1);
        self.cc_lesson_idx = clamped;
        self.cc_board = (lessons[clamped].setup)();
        self.cc_selected = None;
        self.cc_hint = None;
        self.cc_lesson_done = false;
        self.cc_msg = None;
    }

    fn handle_cc_action(&mut self, action: BoardPointerAction<Hex>) {
        if self.mode == AppMode::PlayVsAi
            && (self.cc_board.status() != CcStatus::Ongoing || self.cc_board.turn != CcPlayer::South)
        {
            self.cc_selected = None;
            self.cc_dragging = None;
            return;
        }
        if self.mode == AppMode::Academy && self.cc_lesson_done {
            self.cc_dragging = None;
            return;
        }

        match action {
            BoardPointerAction::None => {}
            BoardPointerAction::Cancel => {
                self.cc_selected = None;
                self.cc_dragging = None;
            }
            BoardPointerAction::Press(h) => {
                if let Some(from) = self.cc_selected {
                    if self.try_cc_move(from, h) {
                        self.cc_dragging = None;
                        return;
                    }
                }
                if self.cc_board.marbles.get(&h) == Some(&self.cc_board.turn) {
                    self.cc_selected = Some(h);
                    self.cc_dragging = Some(h);
                } else {
                    self.cc_selected = None;
                    self.cc_dragging = None;
                }
            }
            BoardPointerAction::Release(maybe_to) => {
                if let Some(from) = self.cc_dragging.take() {
                    if let Some(to) = maybe_to {
                        if to != from {
                            self.try_cc_move(from, to);
                        }
                    }
                }
            }
        }
    }

    fn try_cc_move(&mut self, from: Hex, to: Hex) -> bool {
        let moves = self.cc_board.legal_moves_from(from);
        let Some(mv) = moves.iter().find(|m| m.to() == to) else {
            return false;
        };
        if self.mode == AppMode::Academy {
            let lesson = &cc_lessons()[self.cc_lesson_idx];
            if mv.from() == lesson.expected_from && mv.to() == lesson.expected_to {
                self.cc_board = self.cc_board.apply_move(mv);
                self.cc_lesson_done = true;
                self.completed_lessons.insert(lesson.id);
                self.cc_msg = Some((true, UiText::LESSON_COMPLETE.get(self.lang).to_string()));
            } else {
                self.cc_msg = Some((false, UiText::LESSON_WRONG_MOVE.get(self.lang).to_string()));
            }
            self.cc_selected = None;
            self.cc_hint = None;
            return true;
        }

        self.cc_board = self.cc_board.apply_move(mv);
        self.cc_selected = None;
        self.cc_hint = None;
        self.cc_hint_job = None;
        self.request_board_ai_replies();
        true
    }

    fn load_go_lesson(&mut self, idx: usize) {
        let lessons = go_lessons();
        let clamped = idx.min(lessons.len() - 1);
        self.go_lesson_idx = clamped;
        self.go_board = (lessons[clamped].setup)();
        self.go_hint = None;
        self.go_lesson_done = false;
        self.go_msg = None;
    }

    fn handle_go_click(&mut self, rc: (usize, usize)) {
        if self.mode == AppMode::PlayVsAi
            && (self.go_board.is_over() || self.go_board.turn != Stone::Black)
        {
            return;
        }
        if self.mode == AppMode::Academy && self.go_lesson_done {
            return;
        }

        if self.mode == AppMode::Academy {
            let lesson = &go_lessons()[self.go_lesson_idx];
            if rc == lesson.expected {
                if let Ok(next) = self.go_board.play(rc.0, rc.1) {
                    self.go_board = next;
                }
                self.go_lesson_done = true;
                self.completed_lessons.insert(lesson.id);
                self.go_hint = None;
                self.go_msg = Some((true, UiText::LESSON_COMPLETE.get(self.lang).to_string()));
            } else {
                self.go_msg = Some((false, UiText::LESSON_WRONG_MOVE.get(self.lang).to_string()));
            }
            return;
        }

        match self.go_board.play(rc.0, rc.1) {
            Ok(next) => {
                self.go_board = next;
                self.go_hint = None;
                self.go_hint_job = None;
                self.go_msg = None;
                self.request_board_ai_replies();
            }
            Err(err) => {
                self.go_msg = Some((false, err.get(self.lang).to_string()));
            }
        }
    }

    fn load_gomoku_lesson(&mut self, idx: usize) {
        let lessons = gomoku_lessons();
        let clamped = idx.min(lessons.len() - 1);
        self.gm_lesson_idx = clamped;
        self.gm_board = (lessons[clamped].setup)();
        self.gm_hint = None;
        self.gm_lesson_done = false;
        self.gm_msg = None;
    }

    fn handle_gomoku_click(&mut self, rc: (usize, usize)) {
        if self.mode == AppMode::PlayVsAi && !matches!(self.gm_board.status(), GomokuStatus::Ongoing) {
            return;
        }
        if self.mode == AppMode::Academy && self.gm_lesson_done {
            return;
        }

        if self.mode == AppMode::Academy {
            let lesson = &gomoku_lessons()[self.gm_lesson_idx];
            if rc == lesson.expected {
                if let Ok(next) = self.gm_board.play(rc.0, rc.1) {
                    self.gm_board = next;
                }
                self.gm_lesson_done = true;
                self.completed_lessons.insert(lesson.id);
                self.gm_hint = None;
                self.gm_msg = Some((true, UiText::LESSON_COMPLETE.get(self.lang).to_string()));
            } else {
                self.gm_msg = Some((false, UiText::LESSON_WRONG_MOVE.get(self.lang).to_string()));
            }
            return;
        }

        if let Ok(next) = self.gm_board.play(rc.0, rc.1) {
            self.gm_board = next;
            self.gm_hint = None;
            if matches!(self.gm_board.status(), GomokuStatus::Ongoing)
                && self.gm_board.turn == GomokuStone::White
            {
                if let Some((ar, ac)) = self.gm_board.choose_ai_move(self.difficulty) {
                    if let Ok(after_ai) = self.gm_board.play(ar, ac) {
                        self.gm_board = after_ai;
                    }
                }
            }
        }
    }
}

impl eframe::App for ChessAcademyApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.store(storage);
    }

    fn auto_save_interval(&self) -> std::time::Duration {
        std::time::Duration::from_secs(5)
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.draw(ctx);
    }
}

impl ChessAcademyApp {
    fn draw(&mut self, ctx: &egui::Context) {
        self.poll_chess_ai(ctx);
        self.poll_chess_coach(ctx);
        self.poll_board_ais(ctx);
        self.poll_hints(ctx);
        self.poll_puzzle(ctx);
        self.fit_to_window(ctx);

        let palette = self.theme.palette();
        let mut visuals = if palette.is_dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.panel_fill = palette.panel;
        visuals.window_fill = palette.card;
        visuals.override_text_color = Some(palette.text);
        visuals.widgets.inactive.bg_fill = palette.card;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, palette.border);
        visuals.widgets.hovered.bg_fill = palette.accent.linear_multiply(0.32);
        visuals.selection.bg_fill = palette.accent;
        ctx.set_visuals(visuals);

        // Top Navigation Bar.
        egui::TopBottomPanel::top("top_bar")
            .frame(
                egui::Frame::none()
                    .fill(palette.panel)
                    .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                    .stroke(Stroke::new(1.0_f32, palette.border)),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    // In a narrow window, the space is for the buttons.
                    if ui.available_width() > 1180.0 {
                        ui.label(
                            RichText::new(UiText::APP_TITLE.get(self.lang))
                                .strong()
                                .size(18.0)
                                .color(palette.accent),
                        );
                        ui.separator();
                    }

                    for kind in GameKind::ALL {
                        let active = self.game == kind;
                        if ui.selectable_label(active, kind.label(self.lang)).clicked() {
                            self.game = kind;
                            self.clear_active_pointers();
                            if self.mode == AppMode::Academy {
                                match kind {
                                    GameKind::Chess => self.resume_chess_academy(),
                                    GameKind::Checkers => self.load_checkers_lesson(self.chk_lesson_idx),
                                    GameKind::ChineseCheckers => self.load_cc_lesson(self.cc_lesson_idx),
                                    GameKind::Go => self.load_go_lesson(self.go_lesson_idx),
                                    GameKind::Gomoku => self.load_gomoku_lesson(self.gm_lesson_idx),
                                }
                            }
                        }
                    }

                    ui.separator();

                    if ui
                        .selectable_label(self.mode == AppMode::PlayVsAi, UiText::MODE_PLAY.get(self.lang))
                        .clicked()
                    {
                        self.enter_play_mode();
                    }
                    if ui
                        .selectable_label(self.mode == AppMode::Academy, UiText::MODE_ACADEMY.get(self.lang))
                        .clicked()
                    {
                        self.enter_academy_mode();
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Language switcher.
                        egui::ComboBox::from_id_salt("lang_select")
                            .width(88.0)
                            .selected_text(self.lang.label())
                            .show_ui(ui, |ui| {
                                for l in Lang::ALL {
                                    ui.selectable_value(&mut self.lang, l, l.label());
                                }
                            });

                        // Theme switcher.
                        egui::ComboBox::from_id_salt("theme_select")
                            .width(96.0)
                            .selected_text(self.theme.label(self.lang))
                            .show_ui(ui, |ui| {
                                for t in ThemeKind::ALL {
                                    ui.selectable_value(&mut self.theme, t, t.label(self.lang));
                                }
                            });

                        // 3D / 2D board view toggle.
                        let view_label = if self.view_3d {
                            UiText::VIEW_3D.get(self.lang)
                        } else {
                            UiText::VIEW_2D.get(self.lang)
                        };
                        if ui.selectable_label(self.view_3d, view_label).clicked() {
                            self.view_3d = !self.view_3d;
                        }

                        // Difficulty switcher (Play mode).
                        if self.mode == AppMode::PlayVsAi {
                            egui::ComboBox::from_id_salt("diff_select")
                                .width(100.0)
                                .selected_text(self.difficulty.label(self.lang))
                                .show_ui(ui, |ui| {
                                    for d in Difficulty::ALL {
                                        ui.selectable_value(&mut self.difficulty, d, d.label(self.lang));
                                    }
                                });
                        }
                    });
                });
            });

        // Right Coaching & Academy Panel.
        egui::SidePanel::right("side_panel")
            .default_width(350.0)
            .min_width(300.0)
            .max_width(430.0)
            .frame(
                egui::Frame::none()
                    .fill(palette.panel)
                    .inner_margin(egui::Margin::same(14.0))
                    .stroke(Stroke::new(1.0_f32, palette.border)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    match self.game {
                        GameKind::Chess => self.render_chess_panel(ui, palette),
                        GameKind::Checkers => self.render_checkers_panel(ui, palette),
                        GameKind::ChineseCheckers => self.render_cc_panel(ui, palette),
                        GameKind::Go => self.render_go_panel(ui, palette),
                        GameKind::Gomoku => self.render_gomoku_panel(ui, palette),
                    }
                });
            });

        // Central Board Canvas.
        let mut pending_chess_action = ChessBoardAction::None;
        let mut pending_promo_mv: Option<ChessMove> = None;
        let mut pending_chk_action = BoardPointerAction::None;
        let mut pending_cc_action = BoardPointerAction::None;
        let mut pending_go_click: Option<(usize, usize)> = None;
        let mut pending_gm_click: Option<(usize, usize)> = None;

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(palette.bg).inner_margin(egui::Margin::same(10.0)))
            .show(ctx, |ui| {
                let sprites = self.sprites.as_ref().expect("sprites baked");
                match self.game {
                    GameKind::Chess => {
                        let legal_targets: Vec<ChessMove> = self
                            .chess_selected
                            .map(|sel| {
                                self.chess_pos
                                    .generate_legal_moves()
                                    .into_iter()
                                    .filter(|m| m.from == sel)
                                    .collect()
                            })
                            .unwrap_or_default();

                        let hanging = if self.show_coach_overlays && self.mode == AppMode::PlayVsAi {
                            coach::find_hanging_squares(&self.chess_pos, self.chess_pos.side_to_move)
                        } else {
                            Vec::new()
                        };

                        let mut arrows = Vec::new();
                        if let Some((f, t)) = self.chess_hint_arrow {
                            let kind = if self.mode == AppMode::Academy {
                                ArrowKind::AcademyGuide
                            } else {
                                ArrowKind::CoachBest
                            };
                            arrows.push((f, t, kind));
                        }

                        pending_chess_action = render_chess_board(
                            ui,
                            &ChessRenderOptions {
                                pos: &self.chess_pos,
                                flipped: self.chess_flipped,
                                view_3d: self.view_3d,
                                sprites,
                                selected_sq: self.chess_selected,
                                dragging_sq: self.chess_dragging,
                                legal_targets: &legal_targets,
                                last_move: self.chess_last_move,
                                hanging_squares: &hanging,
                                arrows: &arrows,
                                show_safe_dots: self.show_safe_dots,
                                eval_white_cp: self.chess_eval_white_cp,
                                interactive: self.chess_ai_job.is_none(),
                                palette,
                            },
                        );

                        // Promotion picker modal with 3D piece previews.
                        if let Some((from, to)) = self.chess_promo_pending {
                            let promo_color = self.chess_pos.side_to_move;
                            egui::Window::new(UiText::LABEL_CHOOSE_PROMOTION.get(self.lang))
                                .collapsible(false)
                                .resizable(false)
                                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                                .show(ctx, |ui| {
                                    ui.horizontal(|ui| {
                                        for pk in [
                                            PieceKind::Queen,
                                            PieceKind::Rook,
                                            PieceKind::Bishop,
                                            PieceKind::Knight,
                                        ] {
                                            let (rect, resp) = ui.allocate_exact_size(
                                                Vec2::splat(64.0),
                                                egui::Sense::click(),
                                            );
                                            let bg = if resp.hovered() {
                                                palette.accent.linear_multiply(0.35)
                                            } else {
                                                palette.card
                                            };
                                            ui.painter().rect_filled(rect, 8.0, bg);
                                            draw_piece_preview(ui.painter(), sprites, rect.shrink(4.0), promo_color, pk);
                                            if resp.clicked() {
                                                pending_promo_mv = Some(ChessMove {
                                                    from,
                                                    to,
                                                    promotion: Some(pk),
                                                    is_en_passant: false,
                                                    is_castle: false,
                                                });
                                            }
                                        }
                                    });
                                });
                        }
                    }
                    GameKind::Checkers => {
                        let legal = self.chk_board.legal_moves();
                        pending_chk_action = board_renderers::render_checkers_board(
                            ui,
                            &self.chk_board,
                            sprites,
                            self.chk_selected,
                            self.chk_dragging,
                            &legal,
                            self.chk_hint.as_ref(),
                            palette,
                        );
                    }
                    GameKind::ChineseCheckers => {
                        let legal_from = self
                            .cc_selected
                            .map(|h| self.cc_board.legal_moves_from(h))
                            .unwrap_or_default();
                        pending_cc_action = board_renderers::render_chinese_checkers_board(
                            ui,
                            &self.cc_board,
                            sprites,
                            self.cc_selected,
                            self.cc_dragging,
                            &legal_from,
                            self.cc_hint.as_ref(),
                            palette,
                        );
                    }
                    GameKind::Go => {
                        pending_go_click = board_renderers::render_go_board(
                            ui,
                            &self.go_board,
                            sprites,
                            self.show_coach_overlays,
                            self.go_hint,
                            palette,
                        );
                    }
                    GameKind::Gomoku => {
                        pending_gm_click = board_renderers::render_gomoku_board(
                            ui,
                            &self.gm_board,
                            sprites,
                            self.show_coach_overlays,
                            self.gm_hint,
                            palette,
                        );
                    }
                }
            });

        if let Some(mv) = pending_promo_mv {
            self.chess_promo_pending = None;
            // The panel may have changed the board in this very frame.
            if self.chess_pos.generate_legal_moves().contains(&mv) {
                self.apply_chess_player_move(mv);
            }
        } else if pending_chess_action != ChessBoardAction::None {
            self.handle_chess_action(pending_chess_action);
        }
        if pending_chk_action != BoardPointerAction::None {
            self.handle_checkers_action(pending_chk_action);
        }
        if pending_cc_action != BoardPointerAction::None {
            self.handle_cc_action(pending_cc_action);
        }
        if let Some(rc) = pending_go_click {
            self.handle_go_click(rc);
        }
        if let Some(rc) = pending_gm_click {
            self.handle_gomoku_click(rc);
        }
    }
}

// =============================================================================
// Side Panel Builders
// =============================================================================
impl ChessAcademyApp {
    fn render_chess_panel(&mut self, ui: &mut egui::Ui, palette: theme::Palette) {
        if self.mode == AppMode::Academy {
            self.render_chess_academy_panel(ui, palette);
            return;
        }

        // Status banner.
        let status_text = match self.chess_pos.game_status() {
            GameStatus::Ongoing => {
                if self.chess_ai_job.is_some() {
                    UiText::LABEL_AI_THINKING.get(self.lang).to_string()
                } else {
                    let turn = match self.chess_pos.side_to_move {
                        Color::White => UiText::WHITE_TURN.get(self.lang),
                        Color::Black => UiText::BLACK_TURN.get(self.lang),
                    };
                    if self.chess_pos.is_in_check(self.chess_pos.side_to_move) {
                        format!("{turn}  {}", UiText::CHECK.get(self.lang))
                    } else {
                        turn.to_string()
                    }
                }
            }
            GameStatus::Checkmate(Color::White) => UiText::CHECKMATE_WHITE.get(self.lang).to_string(),
            GameStatus::Checkmate(Color::Black) => UiText::CHECKMATE_BLACK.get(self.lang).to_string(),
            GameStatus::Stalemate => UiText::STALEMATE.get(self.lang).to_string(),
            GameStatus::DrawFiftyMove => UiText::DRAW_FIFTY.get(self.lang).to_string(),
            GameStatus::DrawInsufficientMaterial => UiText::DRAW_INSUFFICIENT.get(self.lang).to_string(),
            GameStatus::DrawRepetition => UiText::DRAW_REPETITION.get(self.lang).to_string(),
        };

        card_frame(palette).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(status_text).strong().size(15.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let eval_str = ai::format_eval_score(self.chess_eval_white_cp);
                    ui.label(RichText::new(eval_str).monospace().color(palette.accent).strong());
                });
            });
            let mat = self.chess_pos.material_diff_white();
            let mat_label = if mat > 0 {
                format!("{} +{mat}", UiText::WHITE.get(self.lang))
            } else if mat < 0 {
                format!("{} +{}", UiText::BLACK.get(self.lang), -mat)
            } else {
                "=".to_string()
            };
            ui.label(RichText::new(format!("{}: {mat_label}", UiText::LABEL_MATERIAL.get(self.lang))).small().color(palette.muted));
        });
        ui.add_space(8.0);

        // Action buttons.
        ui.horizontal_wrapped(|ui| {
            if ui.button(UiText::BTN_HINT.get(self.lang)).clicked() && self.chess_ai_job.is_none() {
                let pos = self.chess_pos.clone();
                self.chess_hint_job =
                    Some(Job::start(move || ai::analyze_position(&pos, 3, 250).best_move));
            }
            if ui.button(UiText::BTN_UNDO.get(self.lang)).clicked() && self.chess_ai_job.is_none() {
                self.undo_chess_move();
            }
            if ui.button(UiText::BTN_FLIP.get(self.lang)).clicked() {
                self.chess_flipped = !self.chess_flipped;
            }
            if ui.button(UiText::BTN_NEW_GAME.get(self.lang)).clicked() {
                self.new_chess_game();
            }
        });
        ui.add_space(8.0);

        // Coach toggles.
        ui.checkbox(&mut self.show_coach_overlays, UiText::LABEL_COACH_OVERLAYS.get(self.lang));
        ui.checkbox(&mut self.show_safe_dots, UiText::LABEL_SAFE_SQUARES.get(self.lang));
        ui.add_space(8.0);

        // Live AI Coach Card.
        card_frame(palette).show(ui, |ui| {
            ui.label(
                RichText::new(UiText::LABEL_LIVE_COACH.get(self.lang))
                    .strong()
                    .color(palette.accent),
            );
            ui.separator();

            if let Some(opening) = coach::recognize_opening(&self.chess_uci_history) {
                ui.label(
                    RichText::new(format!(
                        "{}: {}",
                        UiText::LABEL_OPENING.get(self.lang),
                        opening.name.get(self.lang)
                    ))
                    .strong()
                    .size(13.0),
                );
                ui.label(RichText::new(opening.idea.get(self.lang)).small().color(palette.muted));
                ui.add_space(6.0);
            }

            if let Some(ref fb) = self.chess_coach_feedback {
                let badge_col = match fb.quality {
                    coach::MoveQuality::Book => Color32::from_rgb(138, 174, 242),
                    coach::MoveQuality::Best => Color32::from_rgb(46, 204, 113),
                    coach::MoveQuality::Good => Color32::from_rgb(120, 210, 148),
                    coach::MoveQuality::Inaccuracy => Color32::from_rgb(245, 202, 72),
                    coach::MoveQuality::Mistake => Color32::from_rgb(242, 140, 62),
                    coach::MoveQuality::Blunder => Color32::from_rgb(235, 72, 68),
                };
                ui.label(RichText::new(fb.quality.label(self.lang)).strong().color(badge_col));
                ui.label(RichText::new(fb.message(self.lang)).size(13.0));
            } else if self.chess_coach_job.is_some() {
                ui.label(RichText::new(UiText::COACH_THINKING.get(self.lang)).size(13.0).color(palette.muted));
            } else {
                ui.label(RichText::new(UiText::WELCOME_CHESS.get(self.lang)).size(13.0));
            }
        });

        ui.add_space(10.0);

        // Move History.
        ui.label(RichText::new(UiText::LABEL_MOVE_HISTORY.get(self.lang)).strong());
        card_frame(palette).show(ui, |ui| {
            let mut text = String::new();
            for (i, pair) in self.chess_san_history.chunks(2).enumerate() {
                let white = localize_san(&pair[0], self.lang);
                if let Some(black) = pair.get(1) {
                    let black = localize_san(black, self.lang);
                    text.push_str(&format!("{}. {white}  {black}   ", i + 1));
                } else {
                    text.push_str(&format!("{}. {white}", i + 1));
                }
                if (i + 1) % 3 == 0 {
                    text.push('\n');
                }
            }
            if text.is_empty() {
                ui.label(RichText::new("—").color(palette.muted));
            } else {
                ui.label(RichText::new(text).monospace().size(12.5));
            }
        });
    }

    fn render_chess_academy_panel(&mut self, ui: &mut egui::Ui, palette: theme::Palette) {
        // Track Tabs.
        ui.horizontal_wrapped(|ui| {
            for tr in ChessTrack::ALL {
                let selected = !self.puzzles_open && self.chess_track == tr;
                if ui.selectable_label(selected, tr.label(self.lang)).clicked() {
                    self.chess_track = tr;
                    if let Some((first_idx, _)) = lessons_in_track(tr).first() {
                        self.load_chess_lesson(*first_idx);
                    }
                }
            }
            let label = Self::puzzles_label(self.lang);
            if ui.selectable_label(self.puzzles_open, label).clicked() && !self.puzzles_open {
                self.next_puzzle();
            }
        });
        ui.separator();
        if self.puzzles_open {
            self.render_puzzle_panel(ui, palette);
            return;
        }

        // Lesson selector list for current track.
        let list = lessons_in_track(self.chess_track);
        card_frame(palette).show(ui, |ui| {
            ui.label(RichText::new(UiText::LABEL_LESSONS.get(self.lang)).strong().color(palette.accent));
            for (idx, lesson) in list {
                let done = self.completed_lessons.contains(lesson.id);
                let prefix = if done { "✓ " } else { "• " };
                let label = format!("{prefix}{}", lesson.title.get(self.lang));
                if ui.selectable_label(self.chess_lesson_idx == idx, label).clicked() {
                    self.load_chess_lesson(idx);
                }
            }
        });
        ui.add_space(10.0);

        let lessons = all_lessons();
        let lesson = &lessons[self.chess_lesson_idx];

        // Active Lesson Card.
        card_frame(palette).show(ui, |ui| {
            ui.label(RichText::new(lesson.title.get(self.lang)).strong().size(16.0));
            ui.add_space(4.0);
            ui.label(RichText::new(UiText::LABEL_OBJECTIVE.get(self.lang)).strong().color(palette.accent));
            ui.label(RichText::new(lesson.summary.get(self.lang)).size(13.0));
            ui.add_space(6.0);
            ui.label(RichText::new(UiText::LABEL_PRINCIPLE.get(self.lang)).strong().color(palette.accent));
            ui.label(RichText::new(lesson.principle.get(self.lang)).small().color(palette.muted));
            ui.add_space(6.0);

            let total = lesson.steps.len();
            let cur = self.chess_lesson_step.min(total);
            ui.label(
                RichText::new(format!("{}: {cur}/{total}", UiText::LABEL_STEP.get(self.lang)))
                    .monospace()
                    .strong(),
            );

            if let Some((ok, ref msg)) = self.chess_lesson_msg {
                ui.add_space(6.0);
                let col = if ok {
                    Color32::from_rgb(46, 204, 113)
                } else {
                    Color32::from_rgb(245, 130, 56)
                };
                ui.label(RichText::new(msg).color(col).strong());
            }

            if self.chess_lesson_done {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(UiText::LESSON_COMPLETE.get(self.lang))
                        .color(Color32::from_rgb(46, 204, 113))
                        .strong(),
                );
            }

            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if !self.chess_lesson_done && ui.button(UiText::BTN_HINT.get(self.lang)).clicked() {
                    let step = &lesson.steps[self.chess_lesson_step];
                    self.chess_lesson_hint_level = (self.chess_lesson_hint_level + 1).min(3);
                    self.chess_lesson_msg = Some((true, step.hint.get(self.lang).to_string()));
                    if let Some(target_mv) = self.chess_pos.find_legal_move_uci(step.expected_uci) {
                        if self.chess_lesson_hint_level >= 2 {
                            self.chess_selected = Some(target_mv.from);
                        }
                        if self.chess_lesson_hint_level >= 3 {
                            self.chess_hint_arrow = Some((target_mv.from, target_mv.to));
                        }
                    }
                }
                if ui.button(UiText::BTN_RETRY.get(self.lang)).clicked() {
                    self.load_chess_lesson(self.chess_lesson_idx);
                }
                if self.chess_lesson_idx + 1 < lessons.len()
                    && ui.button(UiText::BTN_NEXT_LESSON.get(self.lang)).clicked()
                {
                    self.load_chess_lesson(self.chess_lesson_idx + 1);
                }
            });
        });
    }

    fn render_checkers_panel(&mut self, ui: &mut egui::Ui, palette: theme::Palette) {
        if self.mode == AppMode::Academy {
            let lessons = checkers_lessons();
            card_frame(palette).show(ui, |ui| {
                ui.label(RichText::new(UiText::LABEL_LESSONS.get(self.lang)).strong().color(palette.accent));
                for (i, l) in lessons.iter().enumerate() {
                    let p = if self.completed_lessons.contains(l.id) { "✓ " } else { "• " };
                    if ui.selectable_label(self.chk_lesson_idx == i, format!("{p}{}", l.title.get(self.lang))).clicked() {
                        self.load_checkers_lesson(i);
                    }
                }
            });
            ui.add_space(8.0);
            let l = &lessons[self.chk_lesson_idx];
            card_frame(palette).show(ui, |ui| {
                ui.label(RichText::new(l.title.get(self.lang)).strong().size(16.0));
                ui.label(RichText::new(l.objective.get(self.lang)).size(13.0));
                ui.add_space(4.0);
                ui.label(RichText::new(l.principle.get(self.lang)).small().color(palette.muted));
                if let Some((ok, ref m)) = self.chk_msg {
                    ui.add_space(6.0);
                    ui.label(RichText::new(m).strong().color(if ok { Color32::from_rgb(46, 204, 113) } else { Color32::from_rgb(245, 130, 56) }));
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(UiText::BTN_HINT.get(self.lang)).clicked() {
                        if let Some(mv) = self
                            .chk_board
                            .legal_moves()
                            .into_iter()
                            .find(|m| m.from() == l.expected_from && m.to() == l.expected_to)
                        {
                            self.chk_hint = Some(mv);
                        }
                    }
                    if ui.button(UiText::BTN_RETRY.get(self.lang)).clicked() {
                        self.load_checkers_lesson(self.chk_lesson_idx);
                    }
                    if self.chk_lesson_idx + 1 < lessons.len() && ui.button(UiText::BTN_NEXT_LESSON.get(self.lang)).clicked() {
                        self.load_checkers_lesson(self.chk_lesson_idx + 1);
                    }
                });
            });
            return;
        }

        let status = match self.chk_board.status() {
            CheckersStatus::Ongoing => {
                if self.chk_board.turn == CheckersColor::Red {
                    UiText::CHECKERS_YOUR_TURN.get(self.lang)
                } else {
                    UiText::CHECKERS_AI_TURN.get(self.lang)
                }
            }
            CheckersStatus::Won(CheckersColor::Red) => UiText::CHECKERS_YOU_WIN.get(self.lang),
            CheckersStatus::Won(CheckersColor::Cream) => UiText::CHECKERS_AI_WIN.get(self.lang),
        };
        card_frame(palette).show(ui, |ui| {
            ui.label(RichText::new(status).strong().size(15.0));
            ui.label(
                RichText::new(format!(
                    "{}: {}  |  {}: {}",
                    UiText::RED.get(self.lang),
                    self.chk_board.piece_count(CheckersColor::Red),
                    UiText::CREAM.get(self.lang),
                    self.chk_board.piece_count(CheckersColor::Cream)
                ))
                .small()
                .color(palette.muted),
            );
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button(UiText::BTN_HINT.get(self.lang)).clicked() {
                self.chk_hint = self.chk_board.choose_ai_move(Difficulty::Master);
            }
            if ui.button(UiText::BTN_NEW_GAME.get(self.lang)).clicked() {
                self.chk_board = CheckersBoard::new();
                self.chk_selected = None;
                self.chk_hint = None;
            }
        });
        ui.add_space(8.0);
        card_frame(palette).show(ui, |ui| {
            ui.label(RichText::new(UiText::LABEL_LIVE_COACH.get(self.lang)).strong().color(palette.accent));
            ui.label(RichText::new(UiText::CHECKERS_WELCOME.get(self.lang)).size(13.0));
        });
    }

    fn render_cc_panel(&mut self, ui: &mut egui::Ui, palette: theme::Palette) {
        if self.mode == AppMode::Academy {
            let lessons = cc_lessons();
            card_frame(palette).show(ui, |ui| {
                ui.label(RichText::new(UiText::LABEL_LESSONS.get(self.lang)).strong().color(palette.accent));
                for (i, l) in lessons.iter().enumerate() {
                    let p = if self.completed_lessons.contains(l.id) { "✓ " } else { "• " };
                    if ui.selectable_label(self.cc_lesson_idx == i, format!("{p}{}", l.title.get(self.lang))).clicked() {
                        self.load_cc_lesson(i);
                    }
                }
            });
            ui.add_space(8.0);
            let l = &lessons[self.cc_lesson_idx];
            card_frame(palette).show(ui, |ui| {
                ui.label(RichText::new(l.title.get(self.lang)).strong().size(16.0));
                ui.label(RichText::new(l.objective.get(self.lang)).size(13.0));
                ui.add_space(4.0);
                ui.label(RichText::new(l.principle.get(self.lang)).small().color(palette.muted));
                if let Some((ok, ref m)) = self.cc_msg {
                    ui.add_space(6.0);
                    ui.label(RichText::new(m).strong().color(if ok { Color32::from_rgb(46, 204, 113) } else { Color32::from_rgb(245, 130, 56) }));
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(UiText::BTN_HINT.get(self.lang)).clicked() {
                        if let Some(mv) = self
                            .cc_board
                            .legal_moves_from(l.expected_from)
                            .into_iter()
                            .find(|m| m.to() == l.expected_to)
                        {
                            self.cc_hint = Some(mv);
                            self.cc_selected = Some(l.expected_from);
                        }
                    }
                    if ui.button(UiText::BTN_RETRY.get(self.lang)).clicked() {
                        self.load_cc_lesson(self.cc_lesson_idx);
                    }
                    if self.cc_lesson_idx + 1 < lessons.len() && ui.button(UiText::BTN_NEXT_LESSON.get(self.lang)).clicked() {
                        self.load_cc_lesson(self.cc_lesson_idx + 1);
                    }
                });
            });
            return;
        }

        let status = match self.cc_board.status() {
            CcStatus::Ongoing => UiText::CC_YOUR_TURN.get(self.lang),
            CcStatus::Won(CcPlayer::South) => UiText::CC_YOU_WIN.get(self.lang),
            CcStatus::Won(CcPlayer::North) => UiText::CC_AI_WIN.get(self.lang),
        };
        card_frame(palette).show(ui, |ui| {
            ui.label(RichText::new(status).strong().size(15.0));
            ui.label(
                RichText::new(format!(
                    "{}: {}/10  |  {}: {}/10",
                    UiText::SOUTH.get(self.lang),
                    self.cc_board.progress_count(CcPlayer::South),
                    UiText::NORTH.get(self.lang),
                    self.cc_board.progress_count(CcPlayer::North)
                ))
                .small()
                .color(palette.muted),
            );
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button(UiText::BTN_HINT.get(self.lang)).clicked() {
                let my_turn = self.cc_board.turn == CcPlayer::South;
                if my_turn && self.cc_board.status() == CcStatus::Ongoing {
                    let board = self.cc_board.clone();
                    self.cc_hint_job = Some(Job::start(move || board.best_hint()));
                }
            }
            if ui.button(UiText::BTN_NEW_GAME.get(self.lang)).clicked() {
                self.cc_board = CcBoard::new();
                self.cc_selected = None;
                self.cc_hint = None;
                self.cc_ai_job = None;
                self.cc_hint_job = None;
            }
        });
        ui.add_space(8.0);
        card_frame(palette).show(ui, |ui| {
            ui.label(RichText::new(UiText::LABEL_LIVE_COACH.get(self.lang)).strong().color(palette.accent));
            ui.label(RichText::new(UiText::CC_WELCOME.get(self.lang)).size(13.0));
        });
    }

    fn render_go_panel(&mut self, ui: &mut egui::Ui, palette: theme::Palette) {
        if self.mode == AppMode::Academy {
            let lessons = go_lessons();
            card_frame(palette).show(ui, |ui| {
                ui.label(RichText::new(UiText::LABEL_LESSONS.get(self.lang)).strong().color(palette.accent));
                for (i, l) in lessons.iter().enumerate() {
                    let p = if self.completed_lessons.contains(l.id) { "✓ " } else { "• " };
                    if ui.selectable_label(self.go_lesson_idx == i, format!("{p}{}", l.title.get(self.lang))).clicked() {
                        self.load_go_lesson(i);
                    }
                }
            });
            ui.add_space(8.0);
            let l = &lessons[self.go_lesson_idx];
            card_frame(palette).show(ui, |ui| {
                ui.label(RichText::new(l.title.get(self.lang)).strong().size(16.0));
                ui.label(RichText::new(l.objective.get(self.lang)).size(13.0));
                ui.add_space(4.0);
                ui.label(RichText::new(l.principle.get(self.lang)).small().color(palette.muted));
                if let Some((ok, ref m)) = self.go_msg {
                    ui.add_space(6.0);
                    ui.label(RichText::new(m).strong().color(if ok { Color32::from_rgb(46, 204, 113) } else { Color32::from_rgb(245, 130, 56) }));
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(UiText::BTN_HINT.get(self.lang)).clicked() {
                        self.go_hint = Some(l.expected);
                    }
                    if ui.button(UiText::BTN_RETRY.get(self.lang)).clicked() {
                        self.load_go_lesson(self.go_lesson_idx);
                    }
                    if self.go_lesson_idx + 1 < lessons.len() && ui.button(UiText::BTN_NEXT_LESSON.get(self.lang)).clicked() {
                        self.load_go_lesson(self.go_lesson_idx + 1);
                    }
                });
            });
            return;
        }

        let sc = self.go_board.score();
        let status = if self.go_board.is_over() {
            UiText::GO_GAME_OVER.get(self.lang)
        } else if self.go_board.turn == Stone::Black {
            UiText::GO_YOUR_TURN.get(self.lang)
        } else {
            UiText::GO_AI_TURN.get(self.lang)
        };
        card_frame(palette).show(ui, |ui| {
            ui.label(RichText::new(status).strong().size(15.0));
            ui.label(
                RichText::new(format!(
                    "{}: {:.1} ({} {})  |  {}: {:.1} ({} {})",
                    UiText::BLACK.get(self.lang),
                    sc.black_total(),
                    UiText::CAPTURES.get(self.lang),
                    sc.black_captures,
                    UiText::WHITE.get(self.lang),
                    sc.white_total(),
                    UiText::CAPTURES.get(self.lang),
                    sc.white_captures
                ))
                .small()
                .color(palette.muted),
            );
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let my_turn = !self.go_board.is_over() && self.go_board.turn == Stone::Black;
            if ui.button(UiText::BTN_PASS.get(self.lang)).clicked() && my_turn {
                self.go_board = self.go_board.pass();
                self.go_hint = None;
                self.go_hint_job = None;
                self.request_board_ai_replies();
            }
            if ui.button(UiText::BTN_HINT.get(self.lang)).clicked() && my_turn {
                let board = self.go_board.clone();
                self.go_hint_job =
                    Some(Job::start(move || board.choose_ai_move(Difficulty::Master)));
            }
            if ui.button(UiText::BTN_NEW_GAME.get(self.lang)).clicked() {
                self.go_board = GoBoard::new();
                self.go_hint = None;
                self.go_ai_job = None;
                self.go_hint_job = None;
                self.go_msg = None;
            }
        });
        ui.add_space(6.0);
        ui.checkbox(&mut self.show_coach_overlays, UiText::LABEL_COACH_OVERLAYS.get(self.lang));
        ui.add_space(8.0);
        card_frame(palette).show(ui, |ui| {
            ui.label(RichText::new(UiText::LABEL_LIVE_COACH.get(self.lang)).strong().color(palette.accent));
            if !self.go_board.atari_stones().is_empty() {
                ui.label(
                    RichText::new(UiText::GO_ATARI_ALERT.get(self.lang))
                        .color(Color32::from_rgb(245, 92, 68))
                        .strong(),
                );
            }
            ui.label(RichText::new(UiText::GO_WELCOME.get(self.lang)).size(13.0));
        });
    }

    fn render_gomoku_panel(&mut self, ui: &mut egui::Ui, palette: theme::Palette) {
        if self.mode == AppMode::Academy {
            let lessons = gomoku_lessons();
            card_frame(palette).show(ui, |ui| {
                ui.label(RichText::new(UiText::LABEL_LESSONS.get(self.lang)).strong().color(palette.accent));
                for (i, l) in lessons.iter().enumerate() {
                    let p = if self.completed_lessons.contains(l.id) { "✓ " } else { "• " };
                    if ui.selectable_label(self.gm_lesson_idx == i, format!("{p}{}", l.title.get(self.lang))).clicked() {
                        self.load_gomoku_lesson(i);
                    }
                }
            });
            ui.add_space(8.0);
            let l = &lessons[self.gm_lesson_idx];
            card_frame(palette).show(ui, |ui| {
                ui.label(RichText::new(l.title.get(self.lang)).strong().size(16.0));
                ui.label(RichText::new(l.objective.get(self.lang)).size(13.0));
                ui.add_space(4.0);
                ui.label(RichText::new(l.principle.get(self.lang)).small().color(palette.muted));
                if let Some((ok, ref m)) = self.gm_msg {
                    ui.add_space(6.0);
                    ui.label(RichText::new(m).strong().color(if ok { Color32::from_rgb(46, 204, 113) } else { Color32::from_rgb(245, 130, 56) }));
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(UiText::BTN_HINT.get(self.lang)).clicked() {
                        self.gm_hint = Some(l.expected);
                    }
                    if ui.button(UiText::BTN_RETRY.get(self.lang)).clicked() {
                        self.load_gomoku_lesson(self.gm_lesson_idx);
                    }
                    if self.gm_lesson_idx + 1 < lessons.len() && ui.button(UiText::BTN_NEXT_LESSON.get(self.lang)).clicked() {
                        self.load_gomoku_lesson(self.gm_lesson_idx + 1);
                    }
                });
            });
            return;
        }

        let status = match self.gm_board.status() {
            GomokuStatus::Ongoing => UiText::GOMOKU_YOUR_TURN.get(self.lang),
            GomokuStatus::Won {
                winner: GomokuStone::Black,
                ..
            } => UiText::GOMOKU_YOU_WIN.get(self.lang),
            GomokuStatus::Won {
                winner: GomokuStone::White,
                ..
            } => UiText::GOMOKU_AI_WIN.get(self.lang),
            GomokuStatus::Draw => UiText::GOMOKU_DRAW.get(self.lang),
        };
        card_frame(palette).show(ui, |ui| {
            ui.label(RichText::new(status).strong().size(15.0));
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button(UiText::BTN_HINT.get(self.lang)).clicked() {
                self.gm_hint = self.gm_board.choose_ai_move(Difficulty::Master);
            }
            if ui.button(UiText::BTN_NEW_GAME.get(self.lang)).clicked() {
                self.gm_board = GomokuBoard::new();
                self.gm_hint = None;
            }
        });
        ui.add_space(6.0);
        ui.checkbox(&mut self.show_coach_overlays, UiText::LABEL_COACH_OVERLAYS.get(self.lang));
        ui.add_space(8.0);
        card_frame(palette).show(ui, |ui| {
            ui.label(RichText::new(UiText::LABEL_LIVE_COACH.get(self.lang)).strong().color(palette.accent));
            ui.label(RichText::new(UiText::GOMOKU_WELCOME.get(self.lang)).size(13.0));
        });
    }
}

fn card_frame(palette: theme::Palette) -> egui::Frame {
    egui::Frame::none()
        .fill(palette.card)
        .rounding(Rounding::same(10.0))
        .inner_margin(egui::Margin::same(13.0))
        .stroke(Stroke::new(1.0_f32, palette.border))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::chess::board::sq_index;
    use eframe::egui::{Pos2, Rect};
    use std::thread;

    fn play(app: &mut ChessAcademyApp, uci: &str) {
        let mv = app.chess_pos.find_legal_move_uci(uci).expect("legal move");
        app.apply_chess_player_move(mv);
    }

    fn wait_for_ai(app: &mut ChessAcademyApp) {
        let ctx = egui::Context::default();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while app.chess_pos.side_to_move == Color::Black {
            assert!(std::time::Instant::now() < deadline, "the AI never moved");
            app.poll_chess_ai(&ctx);
            thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    #[test]
    fn visiting_the_academy_while_the_ai_thinks_does_not_freeze_the_game() {
        for other_game in [GameKind::Chess, GameKind::Go] {
            let mut app = ChessAcademyApp::new();
            play(&mut app, "e2e4");
            app.game = other_game;
            app.enter_academy_mode();
            assert!(app.chess_ai_job.is_none());
            app.enter_play_mode();
            wait_for_ai(&mut app);
            assert_eq!(app.chess_uci_history.len(), 2);
            assert_eq!(app.chess_uci_history[0], "e2e4");
        }
    }

    #[test]
    fn the_ai_never_moves_during_a_lesson() {
        let mut app = ChessAcademyApp::new();
        app.enter_academy_mode();
        let black_lesson = all_lessons().iter().position(|l| l.player_color == Color::Black).unwrap();
        app.load_chess_lesson(black_lesson);
        app.poll_chess_ai(&egui::Context::default());
        assert!(app.chess_ai_job.is_none());
    }

    #[test]
    fn chinese_checkers_and_go_are_answered_in_the_background() {
        let ctx = egui::Context::default();
        let mut app = ChessAcademyApp::new();
        app.difficulty = Difficulty::Tactical;
        let mv = app.cc_board.choose_ai_move(Difficulty::Novice).unwrap();
        assert!(app.try_cc_move(mv.from(), mv.to()));
        app.handle_go_click((4, 4));
        // It is the AI's turn: clicks must not play for it.
        app.handle_go_click((0, 0));
        assert!(app.go_board.cells[0][0].is_none());
        assert!(app.cc_ai_job.is_some() && app.go_ai_job.is_some());

        // Leaving for a lesson drops both replies; coming back asks for them again.
        app.enter_academy_mode();
        app.poll_board_ais(&ctx);
        assert!(app.cc_ai_job.is_none() && app.go_ai_job.is_none());
        app.enter_play_mode();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while app.cc_board.turn == CcPlayer::North || app.go_board.turn == Stone::White {
            assert!(std::time::Instant::now() < deadline, "an AI never moved");
            app.poll_board_ais(&ctx);
            thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(app.go_board.cells.iter().flatten().flatten().count(), 2);
    }

    #[test]
    fn a_crashed_ai_thread_does_not_block_the_games() {
        let ctx = egui::Context::default();
        let mut app = ChessAcademyApp::new();
        play(&mut app, "e2e4");
        app.handle_go_click((4, 4));
        app.chess_ai_job = Some(Job::start(|| panic!("simulated crash")));
        app.go_ai_job = Some(Job::start(|| panic!("simulated crash")));
        wait_for_ai(&mut app);
        assert_eq!(app.chess_uci_history.len(), 2);
        while app.go_board.turn == Stone::White {
            app.poll_board_ais(&ctx);
            thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    #[test]
    fn the_coach_verdict_survives_a_visit_to_the_academy() {
        let ctx = egui::Context::default();
        let mut app = ChessAcademyApp::new();
        play(&mut app, "a2a4");
        app.enter_academy_mode();
        app.poll_chess_coach(&ctx);
        assert!(app.chess_coach_feedback.is_none());
        app.enter_play_mode();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while app.chess_coach_feedback.is_none() {
            assert!(std::time::Instant::now() < deadline, "the coach never answered");
            app.poll_chess_coach(&ctx);
            thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(app.chess_coach_job.is_none());

        // Taking an error back points at the better move, on the board it was meant for.
        app.new_chess_game();
        app.chess_pos = Position::from_fen("6k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 0 1").unwrap();
        play(&mut app, "h2h3");
        while app.chess_coach_feedback.is_none() {
            assert!(std::time::Instant::now() < deadline, "the coach never answered");
            app.poll_chess_coach(&ctx);
            thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(app.chess_hint_arrow.is_none());
        app.undo_chess_move();
        let mate = app.chess_pos.find_legal_move_uci("d1d8").expect("back to the player's turn");
        assert_eq!(app.chess_hint_arrow, Some((mate.from, mate.to)));

        // A verdict on a move that was taken back must never show up.
        app.new_chess_game();
        play(&mut app, "a2a4");
        app.new_chess_game();
        assert!(app.chess_coach_job.is_none());
    }

    #[test]
    fn taking_a_move_back_forgets_the_promotion_under_way() {
        let mut app = ChessAcademyApp::new();
        app.chess_pos = Position::from_fen("7k/8/P7/8/8/8/8/6K1 w - - 0 55").unwrap();
        play(&mut app, "a6a7");
        app.chess_ai_job = None;
        app.chess_pos = app.chess_pos.make_move_unchecked(app.chess_pos.find_legal_move_uci("h8g7").unwrap());
        assert!(app.try_chess_move(sq_index(0, 6), sq_index(0, 7)));
        assert!(app.chess_promo_pending.is_some());
        app.undo_chess_move();
        assert!(app.chess_promo_pending.is_none());
    }

    /// Runs the whole interface for one frame in a window of that many points.
    fn frame(app: &mut ChessAcademyApp, ctx: &egui::Context, size: Vec2, events: Vec<egui::Event>) {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| app.draw(ctx));
    }

    #[test]
    fn a_window_that_starts_minimized_does_not_crash() {
        let ctx = egui::Context::default();
        let mut app = ChessAcademyApp::new();
        frame(&mut app, &ctx, Vec2::new(160.0, 28.0), Vec::new());
        frame(&mut app, &ctx, fit::DESIGN_SIZE, Vec::new());
    }

    #[test]
    fn a_click_on_the_side_panel_does_not_reach_the_board_behind() {
        let ctx = egui::Context::default();
        let mut app = ChessAcademyApp::new();
        app.view_3d = false;
        // So narrow that the board does not fit beside the panel.
        let size = Vec2::new(490.0, 500.0);
        for _ in 0..3 {
            frame(&mut app, &ctx, size, Vec::new());
        }
        let mut on_board = 0;
        for x in (0..490).step_by(20) {
            for y in (60..500).step_by(40) {
                let pos = Pos2::new(x as f32, y as f32);
                let click = |pressed| egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                };
                frame(&mut app, &ctx, size, vec![egui::Event::PointerMoved(pos)]);
                frame(&mut app, &ctx, size, vec![click(true)]);
                let on_panel = x > 200;
                assert!(!on_panel || app.chess_selected.is_none(), "{pos:?}");
                on_board += usize::from(app.chess_selected.is_some());
                frame(&mut app, &ctx, size, vec![click(false)]);
                app.new_chess_game();
                app.mode = AppMode::PlayVsAi;
            }
        }
        assert!(on_board > 0, "the part of the board in sight must still work");
    }
}
