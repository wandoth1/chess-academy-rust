//! Keeps lesson progress and preferences between sessions.

use std::fmt::Debug;

use eframe::Storage;

use super::fit::USER_ZOOM;
use super::theme::ThemeKind;
use super::ChessAcademyApp;
use crate::games::checkers::checkers_lessons;
use crate::games::chess::academy::all_lessons;
use crate::games::chess::puzzles::Trainer;
use crate::games::chinese_checkers::cc_lessons;
use crate::games::go::go_lessons;
use crate::games::gomoku::gomoku_lessons;
use crate::games::Difficulty;
use crate::i18n::Lang;

const KEY_LESSONS: &str = "completed_lessons";
const KEY_PUZZLES: &str = "puzzles";
const KEY_LANG: &str = "lang";
const KEY_THEME: &str = "theme";
const KEY_DIFFICULTY: &str = "difficulty";
const KEY_VIEW_3D: &str = "view_3d";
const KEY_COACH: &str = "coach_overlays";
const KEY_SAFE_DOTS: &str = "safe_dots";
const KEY_ZOOM: &str = "user_zoom";

/// Ids of every lesson in the five games.
fn lesson_ids() -> impl Iterator<Item = &'static str> {
    let chess = all_lessons().iter().map(|l| l.id);
    let checkers = checkers_lessons().iter().map(|l| l.id);
    let chinese = cc_lessons().iter().map(|l| l.id);
    let go = go_lessons().iter().map(|l| l.id);
    let gomoku = gomoku_lessons().iter().map(|l| l.id);
    chess.chain(checkers).chain(chinese).chain(go).chain(gomoku)
}

/// Finds the variant saved under its name, e.g. `Master`.
fn variant<T: Copy + Debug>(all: &[T], storage: &dyn Storage, key: &str) -> Option<T> {
    let name = storage.get_string(key)?;
    all.iter().copied().find(|v| format!("{v:?}") == name)
}

fn flag(storage: &dyn Storage, key: &str) -> Option<bool> {
    storage.get_string(key)?.parse().ok()
}

impl ChessAcademyApp {
    /// The app as the user left it. Anything missing or unreadable keeps its default.
    pub fn restored(storage: Option<&dyn Storage>) -> Self {
        let mut app = Self::new();
        let Some(s) = storage else {
            return app;
        };
        if let Some(saved) = s.get_string(KEY_LESSONS) {
            app.completed_lessons = lesson_ids()
                .filter(|id| saved.split(',').any(|x| x == *id))
                .collect();
        }
        if let Some(saved) = s.get_string(KEY_PUZZLES) {
            app.trainer = Trainer::from_text(&saved);
        }
        app.lang = variant(&Lang::ALL, s, KEY_LANG).unwrap_or(app.lang);
        app.theme = variant(&ThemeKind::ALL, s, KEY_THEME).unwrap_or(app.theme);
        app.difficulty = variant(&Difficulty::ALL, s, KEY_DIFFICULTY).unwrap_or(app.difficulty);
        app.view_3d = flag(s, KEY_VIEW_3D).unwrap_or(app.view_3d);
        app.show_coach_overlays = flag(s, KEY_COACH).unwrap_or(app.show_coach_overlays);
        app.show_safe_dots = flag(s, KEY_SAFE_DOTS).unwrap_or(app.show_safe_dots);
        if let Some(zoom) = s.get_string(KEY_ZOOM).and_then(|z| z.parse::<f32>().ok()) {
            if zoom.is_finite() {
                app.user_zoom = zoom.clamp(USER_ZOOM.0, USER_ZOOM.1);
            }
        }
        app
    }

    pub(super) fn store(&self, s: &mut dyn Storage) {
        let mut done: Vec<&str> = self.completed_lessons.iter().copied().collect();
        done.sort_unstable();
        s.set_string(KEY_LESSONS, done.join(","));
        s.set_string(KEY_PUZZLES, self.trainer.to_text());
        s.set_string(KEY_LANG, format!("{:?}", self.lang));
        s.set_string(KEY_THEME, format!("{:?}", self.theme));
        s.set_string(KEY_DIFFICULTY, format!("{:?}", self.difficulty));
        s.set_string(KEY_VIEW_3D, self.view_3d.to_string());
        s.set_string(KEY_COACH, self.show_coach_overlays.to_string());
        s.set_string(KEY_SAFE_DOTS, self.show_safe_dots.to_string());
        s.set_string(KEY_ZOOM, self.user_zoom.to_string());
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};

    use super::*;
    use crate::games::chess::puzzles::all_puzzles;

    #[derive(Default)]
    struct Memory(HashMap<String, String>);

    impl Storage for Memory {
        fn get_string(&self, key: &str) -> Option<String> {
            self.0.get(key).cloned()
        }
        fn set_string(&mut self, key: &str, value: String) {
            self.0.insert(key.to_owned(), value);
        }
        fn flush(&mut self) {}
    }

    #[test]
    fn lesson_ids_are_unique_and_storable() {
        let ids: Vec<_> = lesson_ids().collect();
        assert_eq!(ids.iter().collect::<HashSet<_>>().len(), ids.len());
        assert!(ids.iter().all(|id| !id.contains(',')));
    }

    #[test]
    fn progress_and_preferences_survive_a_restart() {
        let mut app = ChessAcademyApp::new();
        app.completed_lessons = HashSet::from(["tac_pin", "go_atari"]);
        app.trainer.record(&all_puzzles()[7], false, 1_000);
        app.lang = Lang::Ja;
        app.theme = ThemeKind::ALL[2];
        app.difficulty = Difficulty::Master;
        app.view_3d = false;
        app.show_coach_overlays = false;
        app.show_safe_dots = false;
        app.user_zoom = 1.25;
        let mut disk = Memory::default();
        app.store(&mut disk);

        let back = ChessAcademyApp::restored(Some(&disk));
        assert_eq!(back.completed_lessons, app.completed_lessons);
        assert_eq!((back.lang, back.difficulty), (Lang::Ja, Difficulty::Master));
        assert_eq!(back.theme, app.theme);
        assert_eq!(back.trainer, app.trainer);
        assert_eq!(back.user_zoom, 1.25);
        assert!(!back.view_3d && !back.show_coach_overlays && !back.show_safe_dots);
    }

    #[test]
    fn unreadable_data_falls_back_to_defaults() {
        let mut disk = Memory::default();
        disk.set_string(KEY_LESSONS, "gone_lesson,,tac_pin".into());
        disk.set_string(KEY_LANG, "Klingon".into());
        disk.set_string(KEY_VIEW_3D, "maybe".into());
        disk.set_string(KEY_ZOOM, "inf".into());
        let app = ChessAcademyApp::restored(Some(&disk));
        assert_eq!(app.completed_lessons, HashSet::from(["tac_pin"]));
        assert_eq!(app.lang, ChessAcademyApp::new().lang);
        assert!(app.view_3d);
        assert_eq!(app.user_zoom, 1.0);
    }
}
