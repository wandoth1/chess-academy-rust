#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod games;
mod i18n;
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
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([980.0, 680.0])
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

/// Builds a crisp procedural 32x32 RGBA window icon (amber crown emblem on walnut background).
fn build_window_icon() -> egui::IconData {
    let w = 32usize;
    let h = 32usize;
    let mut rgba = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let nx = (x as f32 / (w - 1) as f32) * 2.0 - 1.0;
            let ny = (y as f32 / (h - 1) as f32) * 2.0 - 1.0;
            let in_badge = nx.abs() < 0.9 && ny.abs() < 0.9;
            // Simple golden crown silhouette inside dark walnut rounded square.
            let in_crown_base = ny > 0.25 && ny < 0.52 && nx.abs() < 0.58;
            let in_crown_body = (-0.05..=0.28).contains(&ny) && nx.abs() < 0.52;
            let spike_l = (nx + 0.36).abs() < (0.14 - (ny + 0.05) * 0.25).max(0.0) && (-0.42..-0.02).contains(&ny);
            let spike_m = nx.abs() < (0.16 - (ny + 0.05) * 0.25).max(0.0) && (-0.52..-0.02).contains(&ny);
            let spike_r = (nx - 0.36).abs() < (0.14 - (ny + 0.05) * 0.25).max(0.0) && (-0.42..-0.02).contains(&ny);

            let (r, g, b, a) = if !in_badge {
                (0, 0, 0, 0)
            } else if in_crown_base || in_crown_body || spike_l || spike_m || spike_r {
                (238, 188, 76, 255)
            } else if (x / 8 + y / 8) % 2 == 0 {
                (68, 47, 31, 255)
            } else {
                (48, 34, 24, 255)
            };
            rgba.extend_from_slice(&[r, g, b, a]);
        }
    }
    egui::IconData {
        rgba,
        width: w as u32,
        height: h as u32,
    }
}
