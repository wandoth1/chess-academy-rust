#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod games;
mod i18n;
mod icon;
#[cfg(test)]
mod lesson_tests;
#[cfg(test)]
mod coach_tests;
#[cfg(test)]
mod tests;
mod ui;
mod util;

use std::sync::Arc;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Chess Academy Rust — Chess, Checkers, Chinese Checkers, Go & Gomoku")
            .with_inner_size(ui::fit::DESIGN_SIZE)
            .with_min_inner_size(ui::fit::MIN_SIZE)
            .with_icon(build_window_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "Chess Academy Rust",
        options,
        Box::new(|cc| {
            install_cjk_fallback_fonts(&cc.egui_ctx);
            Ok(Box::new(ui::ChessAcademyApp::restored(cc.storage)))
        }),
    )
}

/// Safely loads available system CJK fonts so Japanese and Chinese render cleanly with zero missing glyphs.
fn install_cjk_fallback_fonts(ctx: &egui::Context) {
    let candidates: &[(&str, &str)] = &[
        ("cjk_jp", r"C:\Windows\Fonts\YuGothM.ttc"),
        ("cjk_zh", r"C:\Windows\Fonts\msyh.ttc"),
        ("cjk_zh_alt", r"C:\Windows\Fonts\simsun.ttc"),
        ("cjk_mac_jp", "/System/Library/Fonts/Hiragino Sans GB.ttc"),
        ("cjk_mac_sc", "/System/Library/Fonts/PingFang.ttc"),
        ("cjk_linux", "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc"),
    ];

    let mut fonts = egui::FontDefinitions::default();
    let mut loaded_any = false;

    for &(name, path) in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.to_owned(), Arc::new(egui::FontData::from_owned(bytes)));
            if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                fam.push(name.to_owned());
            }
            if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
                fam.push(name.to_owned());
            }
            loaded_any = true;
            // Loading two fonts covers both JP & ZH glyph variants cleanly on Windows.
            if name == "cjk_zh" {
                break;
            }
        }
    }

    if loaded_any {
        ctx.set_fonts(fonts);
    }
}

fn build_window_icon() -> egui::IconData {
    const SIZE: usize = 32;
    egui::IconData { rgba: icon::crown_rgba(SIZE), width: SIZE as u32, height: SIZE as u32 }
}
