use eframe::egui::Color32;

use crate::i18n::{Lang, UiText};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ThemeKind {
    Walnut,
    Midnight,
    Sakura,
}

impl ThemeKind {
    pub const ALL: [ThemeKind; 3] = [ThemeKind::Walnut, ThemeKind::Midnight, ThemeKind::Sakura];

    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            ThemeKind::Walnut => UiText::THEME_WALNUT.get(lang),
            ThemeKind::Midnight => UiText::THEME_SLATE.get(lang),
            ThemeKind::Sakura => UiText::THEME_SAKURA.get(lang),
        }
    }

    pub fn palette(self) -> Palette {
        match self {
            ThemeKind::Walnut => Palette {
                is_dark: true,
                bg: Color32::from_rgb(28, 24, 21),
                panel: Color32::from_rgb(38, 32, 28),
                card: Color32::from_rgb(48, 41, 35),
                border: Color32::from_rgb(82, 69, 57),
                text: Color32::from_rgb(244, 236, 224),
                muted: Color32::from_rgb(179, 165, 148),
                accent: Color32::from_rgb(218, 165, 82),
                light_sq: Color32::from_rgb(238, 221, 193),
                dark_sq: Color32::from_rgb(154, 108, 72),
                wood_board: Color32::from_rgb(214, 174, 114),
                wood_line: Color32::from_rgb(66, 46, 26),
                board_frame: Color32::from_rgb(68, 47, 31),
                last_move: Color32::from_rgba_unmultiplied(245, 208, 92, 115),
                selected: Color32::from_rgba_unmultiplied(84, 194, 128, 140),
            },
            ThemeKind::Midnight => Palette {
                is_dark: true,
                bg: Color32::from_rgb(17, 21, 30),
                panel: Color32::from_rgb(24, 30, 42),
                card: Color32::from_rgb(32, 40, 56),
                border: Color32::from_rgb(60, 74, 98),
                text: Color32::from_rgb(230, 236, 245),
                muted: Color32::from_rgb(148, 163, 184),
                accent: Color32::from_rgb(86, 182, 242),
                light_sq: Color32::from_rgb(218, 226, 236),
                dark_sq: Color32::from_rgb(88, 116, 148),
                wood_board: Color32::from_rgb(198, 168, 126),
                wood_line: Color32::from_rgb(44, 38, 32),
                board_frame: Color32::from_rgb(36, 45, 62),
                last_move: Color32::from_rgba_unmultiplied(110, 190, 245, 115),
                selected: Color32::from_rgba_unmultiplied(74, 210, 145, 140),
            },
            ThemeKind::Sakura => Palette {
                is_dark: false,
                bg: Color32::from_rgb(248, 242, 238),
                panel: Color32::from_rgb(255, 250, 247),
                card: Color32::from_rgb(243, 233, 229),
                border: Color32::from_rgb(210, 188, 182),
                text: Color32::from_rgb(52, 40, 42),
                muted: Color32::from_rgb(120, 98, 102),
                accent: Color32::from_rgb(198, 92, 118),
                light_sq: Color32::from_rgb(248, 234, 226),
                dark_sq: Color32::from_rgb(184, 134, 138),
                wood_board: Color32::from_rgb(228, 196, 152),
                wood_line: Color32::from_rgb(78, 56, 38),
                board_frame: Color32::from_rgb(162, 118, 114),
                last_move: Color32::from_rgba_unmultiplied(245, 188, 96, 120),
                selected: Color32::from_rgba_unmultiplied(88, 178, 122, 140),
            },
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub is_dark: bool,
    pub bg: Color32,
    pub panel: Color32,
    pub card: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub light_sq: Color32,
    pub dark_sq: Color32,
    pub wood_board: Color32,
    pub wood_line: Color32,
    pub board_frame: Color32,
    pub last_move: Color32,
    pub selected: Color32,
}
