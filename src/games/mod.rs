pub mod checkers;
pub mod chess;
pub mod chinese_checkers;
pub mod go;
pub mod gomoku;

use crate::i18n::{Lang, UiText};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GameKind {
    Chess,
    Checkers,
    ChineseCheckers,
    Go,
    Gomoku,
}

impl GameKind {
    pub const ALL: [GameKind; 5] = [
        GameKind::Chess,
        GameKind::Checkers,
        GameKind::ChineseCheckers,
        GameKind::Go,
        GameKind::Gomoku,
    ];

    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            GameKind::Chess => UiText::GAME_CHESS.get(lang),
            GameKind::Checkers => UiText::GAME_CHECKERS.get(lang),
            GameKind::ChineseCheckers => UiText::GAME_CHINESE_CHECKERS.get(lang),
            GameKind::Go => UiText::GAME_GO.get(lang),
            GameKind::Gomoku => UiText::GAME_GOMOKU.get(lang),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AppMode {
    PlayVsAi,
    Academy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Difficulty {
    Novice,
    Club,
    Tactical,
    Master,
}

impl Difficulty {
    pub const ALL: [Difficulty; 4] = [
        Difficulty::Novice,
        Difficulty::Club,
        Difficulty::Tactical,
        Difficulty::Master,
    ];

    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            Difficulty::Novice => UiText::DIFF_NOVICE.get(lang),
            Difficulty::Club => UiText::DIFF_CLUB.get(lang),
            Difficulty::Tactical => UiText::DIFF_TACTICAL.get(lang),
            Difficulty::Master => UiText::DIFF_MASTER.get(lang),
        }
    }
}
