//! Fits the interface to the window: larger text and controls, and sharp pieces.

use std::time::Duration;

use eframe::egui::{self, FontId, TextStyle, Vec2, ViewportCommand};

use super::job::{Job, JobState};
use super::sprites_3d::{SpriteImages, Sprites3D};
use super::ChessAcademyApp;

/// Window the texts and controls were designed for, in points.
pub const DESIGN_SIZE: Vec2 = Vec2::new(1280.0, 820.0);
pub const MIN_SIZE: Vec2 = Vec2::new(980.0, 680.0);

/// How much larger than designed to draw texts and controls. They grow less than the window, so
/// that the board gets most of the extra space.
fn zoom_for(window: Vec2) -> f32 {
    let room = (window / DESIGN_SIZE).min_elem();
    let zoom = 1.0 + (room - 1.0) * 0.6;
    // In steps, as each change draws all the letters again.
    ((zoom * 20.0).round() / 20.0).clamp(1.0, 2.5)
}

impl ChessAcademyApp {
    pub(super) fn fit_to_window(&mut self, ctx: &egui::Context) {
        let points = ctx.screen_rect().size();
        let pixels = points * ctx.pixels_per_point();
        let window = pixels / ctx.native_pixels_per_point().unwrap_or(1.0);
        if window.min_elem() < 100.0 {
            return; // Minimized.
        }
        // Only when the window changes, so that Ctrl and + or - still work.
        let zoom = zoom_for(window);
        if self.zoom != Some(zoom) {
            if self.zoom.is_none() {
                // eframe applies the zoom of the last session to the minimum size too.
                let min_size = MIN_SIZE / ctx.zoom_factor();
                ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(min_size));
                ctx.all_styles_mut(|style| {
                    style.text_styles.insert(TextStyle::Small, FontId::proportional(11.0));
                });
            }
            self.zoom = Some(zoom);
            ctx.set_zoom_factor(zoom);
        }
        self.fit_sprites(ctx, SpriteImages::size_for(pixels));
    }

    /// Starts with small sprites, and replaces them when sharper ones are ready.
    fn fit_sprites(&mut self, ctx: &egui::Context, size: usize) {
        if self.sprites.is_none() {
            self.sprites = Some(Sprites3D::upload(ctx, SpriteImages::render(SpriteImages::MIN_SIZE)));
            self.sprites_size = SpriteImages::MIN_SIZE;
        }
        match Job::poll(&mut self.sprites_job) {
            Some(JobState::Running) => ctx.request_repaint_after(Duration::from_millis(100)),
            Some(JobState::Done(images)) => self.sprites = Some(Sprites3D::upload(ctx, images)),
            Some(JobState::Failed) | None => {}
        }
        if self.sprites_job.is_none() && size > self.sprites_size {
            self.sprites_size = size;
            self.sprites_job = Some(Job::start(move || SpriteImages::render(size)));
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_grow_with_the_window_but_less_than_it() {
        assert_eq!(zoom_for(MIN_SIZE), 1.0);
        assert_eq!(zoom_for(DESIGN_SIZE), 1.0);
        // A maximized window on a 2560x1440 desktop.
        let large = zoom_for(Vec2::new(2560.0, 1370.0));
        assert!((1.3..1.67).contains(&large), "{large}");
        // Not when there is only room in one direction.
        assert_eq!(zoom_for(Vec2::new(3000.0, 820.0)), 1.0);
        assert_eq!(zoom_for(Vec2::new(20_000.0, 20_000.0)), 2.5);
    }

    #[test]
    fn the_zoom_settles_and_the_user_can_change_it() {
        let ctx = egui::Context::default();
        let mut app = ChessAcademyApp::new();
        app.sprites_size = usize::MAX; // Not needed here.
        let frame = |app: &mut ChessAcademyApp, pixels: Vec2| {
            let points = pixels / ctx.zoom_factor();
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, points)),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| app.fit_to_window(ctx));
        };
        let large = Vec2::new(2560.0, 1370.0);
        for _ in 0..5 {
            frame(&mut app, large);
        }
        assert_eq!(ctx.zoom_factor(), zoom_for(large));
        ctx.set_zoom_factor(1.8);
        for _ in 0..5 {
            frame(&mut app, large);
        }
        assert_eq!(ctx.zoom_factor(), 1.8);
        for _ in 0..5 {
            frame(&mut app, DESIGN_SIZE);
        }
        assert_eq!(ctx.zoom_factor(), 1.0);
    }

    #[test]
    fn every_sprite_is_rendered_at_the_size_asked() {
        assert_eq!(SpriteImages::size_for(DESIGN_SIZE), SpriteImages::MIN_SIZE);
        let on_5k = SpriteImages::size_for(Vec2::new(5120.0, 2740.0));
        assert!((480..=640).contains(&on_5k), "{on_5k}");
        // Panics if an image is missing.
        Sprites3D::upload(&egui::Context::default(), SpriteImages::render(32));
    }
}
