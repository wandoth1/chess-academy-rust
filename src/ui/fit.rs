//! Fits the interface to the window: larger text and controls, and sharp pieces.

use std::time::{Duration, Instant};

use eframe::egui::{self, FontId, TextStyle, Vec2, ViewportCommand};

use super::job::{Job, JobState};
use super::sprites_3d::{SpriteImages, Sprites3D};
use super::ChessAcademyApp;

/// Window the texts and controls were designed for, in points.
pub const DESIGN_SIZE: Vec2 = Vec2::new(1280.0, 820.0);
pub const MIN_SIZE: Vec2 = Vec2::new(980.0, 680.0);
/// Limits of the player's own zoom, on top of the one for the window.
pub const USER_ZOOM: (f32, f32) = (0.5, 3.0);

/// Sprites to open the window at once; sharper ones follow.
const FIRST_SPRITES: usize = 64;
/// How long the window must keep its size before drawing sprites for it.
const SETTLED: Duration = Duration::from_millis(300);

/// How much larger than designed to draw texts and controls. They grow less than the window, so
/// that the board gets most of the extra space.
fn zoom_for(window: Vec2) -> f32 {
    let room = (window / DESIGN_SIZE).min_elem();
    let zoom = 1.0 + (room - 1.0) * 0.6;
    // In steps, as each change draws all the letters again.
    ((zoom * 20.0).round() / 20.0).clamp(1.0, 2.5)
}

/// The smallest window allowed on a monitor of that size, leaving room for the taskbar.
fn min_window_on(monitor: Option<Vec2>) -> Vec2 {
    monitor.map_or(MIN_SIZE, |m| MIN_SIZE.min(m * 0.85))
}

impl ChessAcademyApp {
    pub(super) fn fit_to_window(&mut self, ctx: &egui::Context) {
        if self.sprites.is_none() {
            // First of all: even a window that starts minimized needs something to draw.
            self.sprites = Some(Sprites3D::upload(ctx, SpriteImages::render(FIRST_SPRITES)));
            self.sprites_size = FIRST_SPRITES;
            ctx.all_styles_mut(|style| {
                style.text_styles.insert(TextStyle::Small, FontId::proportional(11.0));
            });
        }
        let scale = ctx.native_pixels_per_point().unwrap_or(1.0);
        let pixels = ctx.screen_rect().size() * ctx.pixels_per_point();
        let window = pixels / scale;
        if window.min_elem() < 100.0 {
            return; // Minimized.
        }
        self.fit_zoom(ctx, zoom_for(window));
        self.limit_window(ctx, scale);
        self.fit_sprites(ctx, SpriteImages::size_for(pixels));
    }

    fn fit_zoom(&mut self, ctx: &egui::Context, for_window: f32) {
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Num0)) {
            // egui goes back to 1 at the end of this frame, and we to what suits the window.
            self.user_zoom = 1.0;
            self.zoom = None;
            ctx.request_repaint();
            return;
        }
        let now = ctx.zoom_factor();
        match self.zoom {
            // Changed by the player.
            Some(ours) if (now - ours).abs() > 1e-3 => {
                self.user_zoom = (now / for_window).clamp(USER_ZOOM.0, USER_ZOOM.1);
                self.zoom = Some(now);
            }
            _ => {
                let zoom = for_window * self.user_zoom;
                self.zoom = Some(zoom);
                if (now - zoom).abs() > 1e-3 {
                    ctx.set_zoom_factor(zoom);
                }
            }
        }
    }

    /// Asks for the minimum size again when the window goes to a monitor with another scale or
    /// size, as it is kept in pixels.
    fn limit_window(&mut self, ctx: &egui::Context, scale: f32) {
        let to_native = ctx.pixels_per_point() / scale;
        let monitor = ctx.input(|i| i.viewport().monitor_size).map(|m| m * to_native);
        let min = min_window_on(monitor);
        let changed = self.min_window.is_none_or(|(old, old_scale)| {
            (old - min).abs().max_elem() > 1.0 || old_scale != scale
        });
        if changed {
            self.min_window = Some((min, scale));
            ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(min / ctx.zoom_factor()));
        }
    }

    /// Replaces the sprites when the window has settled on a size that needs sharper ones.
    fn fit_sprites(&mut self, ctx: &egui::Context, size: usize) {
        match Job::poll(&mut self.sprites_job) {
            Some(JobState::Running) => ctx.request_repaint_after(Duration::from_millis(100)),
            Some(JobState::Done(images)) => self.sprites = Some(Sprites3D::upload(ctx, images)),
            Some(JobState::Failed) | None => {}
        }
        if size != self.sprites_wanted.0 {
            self.sprites_wanted = (size, Instant::now());
        }
        if self.sprites_job.is_none() && size > self.sprites_size {
            let first = self.sprites_size == FIRST_SPRITES;
            let wait = SETTLED.saturating_sub(self.sprites_wanted.1.elapsed());
            if !first && !wait.is_zero() {
                ctx.request_repaint_after(wait);
                return;
            }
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
        // Their choice is kept in proportion, also in another session.
        let chosen = 1.8 / zoom_for(large);
        for _ in 0..5 {
            frame(&mut app, DESIGN_SIZE);
        }
        assert!((ctx.zoom_factor() - chosen).abs() < 1e-3, "{}", ctx.zoom_factor());
        let mut later = ChessAcademyApp::new();
        (later.sprites_size, later.user_zoom) = (usize::MAX, app.user_zoom);
        for _ in 0..5 {
            frame(&mut later, large);
        }
        assert!((ctx.zoom_factor() - 1.8).abs() < 1e-3, "{}", ctx.zoom_factor());
    }

    /// The smallest window asked for in a frame, in points of the monitor.
    fn min_asked(app: &mut ChessAcademyApp, scale: f32, monitor: Vec2) -> Option<Vec2> {
        let ctx = egui::Context::default();
        let mut input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, MIN_SIZE)),
            ..Default::default()
        };
        let viewport = input.viewports.entry(egui::ViewportId::ROOT).or_default();
        viewport.native_pixels_per_point = Some(scale);
        viewport.monitor_size = Some(monitor);
        let output = ctx.run(input, |ctx| app.fit_to_window(ctx));
        let commands = &output.viewport_output[&egui::ViewportId::ROOT].commands;
        commands.iter().find_map(|c| match c {
            ViewportCommand::MinInnerSize(size) => Some(*size),
            _ => None,
        })
    }

    #[test]
    fn the_minimum_window_follows_the_monitor() {
        let mut app = ChessAcademyApp::new();
        app.sprites_size = usize::MAX;
        let desktop = Vec2::new(2560.0, 1440.0);
        assert_eq!(min_asked(&mut app, 2.0, desktop), Some(MIN_SIZE));
        assert_eq!(min_asked(&mut app, 2.0, desktop), None);
        assert_eq!(min_asked(&mut app, 1.0, desktop), Some(MIN_SIZE));
        // 1366x768 at 125 %: the usual minimum would not fit.
        let laptop = Vec2::new(1093.0, 614.0);
        let min = min_asked(&mut app, 1.25, laptop).unwrap();
        assert!(min.x < laptop.x && min.y < laptop.y - 48.0, "{min}");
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
