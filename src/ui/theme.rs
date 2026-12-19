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
                bg: Color32::from_rgb(20, 17, 15),
                panel: Color32::from_rgb(28, 24, 21),
                card: Color32::from_rgb(38, 33, 29),
                border: Color32::from_rgb(76, 65, 55),
                text: Color32::from_rgb(246, 240, 230),
                muted: Color32::from_rgb(172, 158, 142),
                accent: Color32::from_rgb(228, 178, 86),
                light_sq: Color32::from_rgb(232, 214, 186),
                dark_sq: Color32::from_rgb(122, 86, 58),
                wood_board: Color32::from_rgb(212, 172, 114),
                wood_line: Color32::from_rgb(56, 38, 22),
                board_frame: Color32::from_rgb(58, 40, 26),
                slab_front: Color32::from_rgb(36, 24, 16),
                last_move: Color32::from_rgba_unmultiplied(245, 206, 86, 112),
                selected: Color32::from_rgba_unmultiplied(64, 206, 134, 132),
            },
            ThemeKind::Midnight => Palette {
                is_dark: true,
                bg: Color32::from_rgb(12, 15, 22),
                panel: Color32::from_rgb(19, 24, 34),
                card: Color32::from_rgb(27, 34, 48),
                border: Color32::from_rgb(58, 72, 98),
                text: Color32::from_rgb(236, 242, 250),
                muted: Color32::from_rgb(144, 160, 184),
                accent: Color32::from_rgb(92, 188, 248),
                light_sq: Color32::from_rgb(208, 218, 230),
                dark_sq: Color32::from_rgb(76, 102, 134),
                wood_board: Color32::from_rgb(196, 168, 128),
                wood_line: Color32::from_rgb(38, 34, 30),
                board_frame: Color32::from_rgb(34, 44, 62),
                slab_front: Color32::from_rgb(20, 26, 38),
                last_move: Color32::from_rgba_unmultiplied(98, 188, 248, 112),
                selected: Color32::from_rgba_unmultiplied(66, 214, 146, 132),
            },
            ThemeKind::Sakura => Palette {
                is_dark: false,
                bg: Color32::from_rgb(246, 240, 236),
                panel: Color32::from_rgb(255, 251, 248),
                card: Color32::from_rgb(243, 233, 229),
                border: Color32::from_rgb(206, 182, 178),
                text: Color32::from_rgb(48, 36, 40),
                muted: Color32::from_rgb(122, 98, 104),
                accent: Color32::from_rgb(196, 86, 116),
                light_sq: Color32::from_rgb(244, 230, 222),
                dark_sq: Color32::from_rgb(168, 116, 124),
                wood_board: Color32::from_rgb(226, 194, 150),
                wood_line: Color32::from_rgb(70, 50, 34),
                board_frame: Color32::from_rgb(142, 98, 98),
                slab_front: Color32::from_rgb(102, 68, 70),
                last_move: Color32::from_rgba_unmultiplied(245, 184, 88, 118),
                selected: Color32::from_rgba_unmultiplied(76, 184, 126, 132),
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
    pub slab_front: Color32,
    pub last_move: Color32,
    pub selected: Color32,
}
