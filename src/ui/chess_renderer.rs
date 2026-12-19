use eframe::egui::{self, Align2, Color32, CursorIcon, FontId, Painter, Pos2, Rect, Sense, Shape, Stroke, Vec2};

use crate::games::chess::ai;
use crate::games::chess::board::{sq_file, sq_index, sq_rank, ChessMove, Color, Piece, PieceKind, Position};
use crate::games::chess::tactics;
use crate::ui::sprites_3d::Sprites3D;
use crate::ui::theme::Palette;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrowKind {
    CoachBest,
    AcademyGuide,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChessBoardAction {
    None,
    Press(u8),
    Release(Option<u8>),
    Cancel,
}

/// Invertible trapezoid projection supporting both 3D perspective and flat 2D boards.
#[derive(Clone, Copy, Debug)]
pub struct BoardProjection {
    pub center_x: f32,
    pub top_y: f32,
    pub height: f32,
    pub top_width: f32,
    pub bot_width: f32,
    pub perspective_k: f32, // 0.0 for flat 2D, ~0.14 for smooth 3D foreshortening
}

impl BoardProjection {
    pub fn new_3d(center_x: f32, top_y: f32, bot_width: f32) -> Self {
        Self {
            center_x,
            top_y,
            height: bot_width * 0.78,
            top_width: bot_width * 0.80,
            bot_width,
            perspective_k: 0.14,
        }
    }

    pub fn new_2d(center_x: f32, top_y: f32, side: f32) -> Self {
        Self {
            center_x,
            top_y,
            height: side,
            top_width: side,
            bot_width: side,
            perspective_k: 0.0,
        }
    }

    /// Maps normalized board coordinates `(u, v)` in `[0, 1]^2` (top-left to bottom-right)
    /// into screen pixels.
    #[inline]
    pub fn uv_to_screen(self, u: f32, v: f32) -> Pos2 {
        let t = v * ((1.0 - self.perspective_k) + self.perspective_k * v);
        let y = self.top_y + t * self.height;
        let w = self.top_width + (self.bot_width - self.top_width) * t;
        let x = self.center_x + (u - 0.5) * w;
        Pos2::new(x, y)
    }

    /// Exact analytical inverse of `uv_to_screen` for pixel-accurate mouse picking & dragging.
    #[inline]
    pub fn screen_to_uv(self, p: Pos2) -> Option<(f32, f32)> {
        let t = (p.y - self.top_y) / self.height;
        if !(0.0..=1.0).contains(&t) {
            return None;
        }
        let w = self.top_width + (self.bot_width - self.top_width) * t;
        let u = (p.x - self.center_x) / w + 0.5;
        if !(0.0..=1.0).contains(&u) {
            return None;
        }
        let v = if self.perspective_k.abs() < 1e-6 {
            t
        } else {
            let a = self.perspective_k;
            let b = 1.0 - a;
            let disc = (b * b + 4.0 * a * t).max(0.0).sqrt();
            ((-b + disc) / (2.0 * a)).clamp(0.0, 1.0)
        };
        Some((u, v))
    }

    #[inline]
    pub fn row_width(self, v: f32) -> f32 {
        let t = v * ((1.0 - self.perspective_k) + self.perspective_k * v);
        self.top_width + (self.bot_width - self.top_width) * t
    }

    pub fn sq_quad(self, visual_col: u8, visual_row: u8) -> [Pos2; 4] {
        let u0 = visual_col as f32 / 8.0;
        let u1 = (visual_col + 1) as f32 / 8.0;
        let v0 = visual_row as f32 / 8.0;
        let v1 = (visual_row + 1) as f32 / 8.0;
        [
            self.uv_to_screen(u0, v0),
            self.uv_to_screen(u1, v0),
            self.uv_to_screen(u1, v1),
            self.uv_to_screen(u0, v1),
        ]
    }
}

pub struct ChessRenderOptions<'a> {
    pub pos: &'a Position,
    pub flipped: bool,
    pub view_3d: bool,
    pub sprites: &'a Sprites3D,
    pub selected_sq: Option<u8>,
    pub dragging_sq: Option<u8>,
    pub legal_targets: &'a [ChessMove],
    pub last_move: Option<(u8, u8)>,
    pub hanging_squares: &'a [u8],
    pub arrows: &'a [(u8, u8, ArrowKind)],
    pub show_safe_dots: bool,
    pub eval_white_cp: i32,
    pub interactive: bool,
    pub palette: Palette,
}

/// Width of the frame around the squares, as a fraction of the board.
fn board_padding(view_3d: bool) -> (f32, f32) {
    (0.042, if view_3d { 0.052 } else { 0.032 })
}

struct BoardLayout {
    proj: BoardProjection,
    slab_thickness: f32,
    bar_rect: Rect,
}

/// The largest board, with the evaluation bar on its left, that fits in `area`.
fn board_layout(area: Rect, view_3d: bool) -> BoardLayout {
    const BAR_WIDTH: f32 = 26.0;
    // What is drawn around the squares, as a fraction of the board's width: the back pieces
    // above, the frame and the slab with its shadow below, and the frame on each side.
    let (height, above, slab, below, side) = if view_3d {
        (0.78, 0.062, 0.027, 0.096, 0.056)
    } else {
        (1.0, 0.036, 0.008, 0.066, 0.046)
    };
    let gap = 8.0;
    let width = ((area.width() - BAR_WIDTH - gap) / (1.0 + 2.0 * side))
        .min(area.height() / (above + height + below))
        .max(240.0);

    let total = BAR_WIDTH + gap + width * (1.0 + 2.0 * side);
    let left = area.center().x - total * 0.5;
    let top = area.center().y - width * (above + height + below) * 0.5 + width * above;
    let center_x = left + BAR_WIDTH + gap + width * (0.5 + side);
    BoardLayout {
        proj: if view_3d {
            BoardProjection::new_3d(center_x, top, width)
        } else {
            BoardProjection::new_2d(center_x, top, width)
        },
        slab_thickness: width * slab,
        bar_rect: Rect::from_min_size(Pos2::new(left, top), Vec2::new(BAR_WIDTH, width * height)),
    }
}

/// Renders the Chess board in luxury 3D perspective (or flat 2D) with sculpted SDF Staunton pieces,
/// supporting both drag-and-drop and click-to-move with cursor feedback.
pub fn render_chess_board(ui: &mut egui::Ui, opts: &ChessRenderOptions) -> ChessBoardAction {
    let (outer_rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
    let painter = ui.painter_at(outer_rect);

    // Sleek vertical evaluation bar beside the board.
    let BoardLayout { proj, slab_thickness, bar_rect } = board_layout(outer_rect, opts.view_3d);
    draw_eval_bar(&painter, bar_rect, opts.eval_white_cp, opts.flipped, opts.palette);

    let sq_to_visual = |sq: u8| -> (u8, u8) {
        let f = sq_file(sq);
        let r = sq_rank(sq);
        let col = if opts.flipped { 7 - f } else { f };
        let row = if opts.flipped { r } else { 7 - r };
        (col, row)
    };

    let pos_to_sq = |pos: Pos2| -> Option<u8> {
        let (u, v) = proj.screen_to_uv(pos)?;
        let col = (u * 8.0).floor().clamp(0.0, 7.0) as u8;
        let row = (v * 8.0).floor().clamp(0.0, 7.0) as u8;
        let file = if opts.flipped { 7 - col } else { col };
        let rank = if opts.flipped { row } else { 7 - row };
        Some(sq_index(file, rank))
    };

    let pointer_pos = ui.input(|i| i.pointer.hover_pos().or_else(|| i.pointer.latest_pos()));
    // Not under the side panel or a menu.
    let hover_sq = pointer_pos.filter(|_| response.contains_pointer()).and_then(pos_to_sq);

    // Draw luxury beveled 3D board slab & ambient desk drop shadow.
    let (pad_u, pad_v) = board_padding(opts.view_3d);
    let tl = proj.uv_to_screen(-pad_u, -pad_v);
    let tr = proj.uv_to_screen(1.0 + pad_u, -pad_v);
    let br = proj.uv_to_screen(1.0 + pad_u, 1.0 + pad_v);
    let bl = proj.uv_to_screen(-pad_u, 1.0 + pad_v);

    // Multi-layer soft ambient desk shadow.
    for (dy, ex, alpha) in [(slab_thickness + 16.0, 14.0, 40), (slab_thickness + 8.0, 6.0, 58)] {
        let s = vec![
            tl + Vec2::new(-ex, dy * 0.55),
            tr + Vec2::new(ex, dy * 0.55),
            br + Vec2::new(ex, dy),
            bl + Vec2::new(-ex, dy),
        ];
        painter.add(Shape::convex_polygon(s, Color32::from_black_alpha(alpha), Stroke::NONE));
    }

    // 3D front slab thickness face.
    let front_face = vec![
        bl,
        br,
        br + Vec2::new(0.0, slab_thickness),
        bl + Vec2::new(0.0, slab_thickness),
    ];
    painter.add(Shape::convex_polygon(
        front_face,
        opts.palette.slab_front,
        Stroke::new(1.0_f32, Color32::from_black_alpha(120)),
    ));
    // Subtle underside bevel highlight along the front edge.
    painter.line_segment(
        [bl + Vec2::new(0.0, 1.0), br + Vec2::new(0.0, 1.0)],
        Stroke::new(1.5_f32, Color32::from_white_alpha(38)),
    );

    // Outer frame top face.
    painter.add(Shape::convex_polygon(
        vec![tl, tr, br, bl],
        opts.palette.board_frame,
        Stroke::new(1.5_f32, opts.palette.border),
    ));

    // Inner inlaid thin brass/accent groove around the 64 squares.
    let in_tl = proj.uv_to_screen(-0.005, -0.005);
    let in_tr = proj.uv_to_screen(1.005, -0.005);
    let in_br = proj.uv_to_screen(1.005, 1.005);
    let in_bl = proj.uv_to_screen(-0.005, 1.005);
    painter.add(Shape::closed_line(
        vec![in_tl, in_tr, in_br, in_bl],
        Stroke::new(1.5_f32, opts.palette.accent.linear_multiply(0.55)),
    ));

    let check_king_sq = if opts.pos.is_in_check(opts.pos.side_to_move) {
        opts.pos.king_square(opts.pos.side_to_move)
    } else {
        None
    };

    // Draw all 64 board squares with subtle studio lighting gradient.
    for vrow in 0..8u8 {
        let depth_shade = (vrow as f32 / 7.0) * 0.08; // slightly warmer/brighter toward front
        for vcol in 0..8u8 {
            let file = if opts.flipped { 7 - vcol } else { vcol };
            let rank = if opts.flipped { vrow } else { 7 - vrow };
            let sq = sq_index(file, rank);
            let q = proj.sq_quad(vcol, vrow);
            let is_light = (file + rank) % 2 == 1;
            let base = if is_light { opts.palette.light_sq } else { opts.palette.dark_sq };
            let col = brighten(base, depth_shade - 0.04);

            painter.add(Shape::convex_polygon(q.to_vec(), col, Stroke::NONE));

            if let Some((lf, lt)) = opts.last_move {
                if sq == lf || sq == lt {
                    painter.add(Shape::convex_polygon(q.to_vec(), opts.palette.last_move, Stroke::NONE));
                }
            }
            if opts.selected_sq == Some(sq) {
                painter.add(Shape::convex_polygon(q.to_vec(), opts.palette.selected, Stroke::NONE));
            }
            if check_king_sq == Some(sq) {
                let c = quad_center(&q);
                let rx = (q[2].x - q[3].x) * 0.44;
                painter.circle_filled(c, rx, Color32::from_rgba_unmultiplied(235, 52, 52, 165));
            }
            if opts.hanging_squares.contains(&sq) {
                painter.add(Shape::closed_line(
                    q.to_vec(),
                    Stroke::new(3.0_f32, Color32::from_rgba_unmultiplied(245, 130, 32, 230)),
                ));
            }
            if opts.interactive && hover_sq == Some(sq) {
                let hcol = if opts.dragging_sq.is_some() {
                    Color32::from_rgba_unmultiplied(255, 255, 255, 210)
                } else {
                    Color32::from_rgba_unmultiplied(255, 255, 255, 120)
                };
                painter.add(Shape::closed_line(q.to_vec(), Stroke::new(2.2_f32, hcol)));
            }
        }
    }

    // Coordinates neatly embedded into the beveled outer frame.
    let coord_col = opts.palette.muted;
    let coord_font = FontId::proportional((proj.bot_width / 64.0).max(9.0));
    for i in 0..8u8 {
        let rank_num = if opts.flipped { i } else { 7 - i };
        let v_mid = (i as f32 + 0.5) / 8.0;
        let left_p = proj.uv_to_screen(-pad_u * 0.55, v_mid);
        painter.text(
            left_p,
            Align2::CENTER_CENTER,
            (b'1' + rank_num) as char,
            coord_font.clone(),
            coord_col,
        );

        let file_idx = if opts.flipped { 7 - i } else { i };
        let u_mid = (i as f32 + 0.5) / 8.0;
        let bot_p = proj.uv_to_screen(u_mid, 1.0 + pad_v * 0.52);
        painter.text(
            bot_p,
            Align2::CENTER_CENTER,
            (b'a' + file_idx) as char,
            coord_font.clone(),
            coord_col,
        );
    }

    // Draw legal-move target indicators directly on the board surface beneath pieces.
    if opts.selected_sq.is_some() {
        let mut drawn = [false; 64];
        for mv in opts.legal_targets {
            if drawn[mv.to as usize] {
                continue;
            }
            drawn[mv.to as usize] = true;
            let (vc, vr) = sq_to_visual(mv.to);
            let q = proj.sq_quad(vc, vr);
            let c = quad_center(&q);
            let sq_w = q[2].x - q[3].x;
            let is_capture = opts.pos.piece_at(mv.to).is_some() || mv.is_en_passant;

            let dot_color = if opts.show_safe_dots {
                let after = opts.pos.make_move_unchecked(*mv);
                if tactics::can_be_captured(&after, mv.to) {
                    Color32::from_rgba_unmultiplied(238, 76, 66, 210)
                } else {
                    Color32::from_rgba_unmultiplied(46, 208, 124, 215)
                }
            } else {
                Color32::from_rgba_unmultiplied(24, 24, 28, 130)
            };

            if is_capture {
                painter.circle_stroke(c, sq_w * 0.40, Stroke::new(3.8_f32, dot_color));
            } else {
                painter.circle_filled(c, sq_w * 0.16, dot_color);
                painter.circle_stroke(c, sq_w * 0.16, Stroke::new(1.0_f32, Color32::from_black_alpha(70)));
            }
        }
    }

    // Draw 3D sculpted Staunton pieces BACK-TO-FRONT so front pieces overlap naturally.
    for vrow in 0..8u8 {
        let v_base = (vrow as f32 + 0.78) / 8.0;
        let row_sq_w = proj.row_width(v_base) / 8.0;
        let piece_size = if opts.view_3d {
            row_sq_w * 1.40
        } else {
            row_sq_w * 1.12
        };

        for vcol in 0..8u8 {
            let file = if opts.flipped { 7 - vcol } else { vcol };
            let rank = if opts.flipped { vrow } else { 7 - vrow };
            let sq = sq_index(file, rank);
            if opts.dragging_sq == Some(sq) {
                continue;
            }
            if let Some(piece) = opts.pos.piece_at(sq) {
                let u_mid = (vcol as f32 + 0.5) / 8.0;
                let anchor = proj.uv_to_screen(u_mid, v_base);
                let rect = Rect::from_min_size(
                    Pos2::new(anchor.x - piece_size * 0.5, anchor.y - piece_size * 0.87),
                    Vec2::splat(piece_size),
                );
                let tex = opts.sprites.chess_tex(piece);
                painter.image(
                    tex.id(),
                    rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
        }
    }

    // Draw Coach / Threat / Academy guide arrows on top of the board.
    for &(from, to, kind) in opts.arrows {
        let (fc, fr) = sq_to_visual(from);
        let (tc, tr) = sq_to_visual(to);
        let p_from = proj.uv_to_screen((fc as f32 + 0.5) / 8.0, (fr as f32 + 0.5) / 8.0);
        let p_to = proj.uv_to_screen((tc as f32 + 0.5) / 8.0, (tr as f32 + 0.5) / 8.0);
        let w = (proj.bot_width / 8.0) * 0.13;
        let color = match kind {
            ArrowKind::CoachBest => Color32::from_rgba_unmultiplied(46, 214, 120, 215),
            ArrowKind::AcademyGuide => Color32::from_rgba_unmultiplied(248, 200, 58, 235),
        };
        draw_arrow(&painter, p_from, p_to, w, color);
    }

    // Elevated floating 3D piece while dragging with the mouse.
    if let (Some(drag_sq), Some(p)) = (opts.dragging_sq, pointer_pos) {
        if let Some(piece) = opts.pos.piece_at(drag_sq) {
            let drag_size = (proj.bot_width / 8.0) * if opts.view_3d { 1.48 } else { 1.18 };
            // Soft floating shadow below cursor.
            painter.circle_filled(p + Vec2::new(0.0, 14.0), drag_size * 0.24, Color32::from_black_alpha(65));
            let rect = Rect::from_min_size(
                Pos2::new(p.x - drag_size * 0.5, p.y - drag_size * 0.62),
                Vec2::splat(drag_size),
            );
            painter.image(
                opts.sprites.chess_tex(piece).id(),
                rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }
    }

    // Cursor feedback.
    if opts.interactive {
        if opts.dragging_sq.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        } else if let Some(hsq) = hover_sq {
            let is_legal_target = opts.selected_sq.is_some()
                && opts.legal_targets.iter().any(|m| m.to == hsq);
            let is_own_piece = opts
                .pos
                .piece_at(hsq)
                .is_some_and(|p| p.color == opts.pos.side_to_move);
            if is_legal_target {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            } else if is_own_piece {
                ui.ctx().set_cursor_icon(CursorIcon::Grab);
            }
        }
    }

    // Pointer actions (drag-and-drop + click-to-move + right-click cancel).
    if opts.interactive {
        let (primary_pressed, primary_released, secondary_pressed) = ui.input(|i| {
            (
                i.pointer.primary_pressed(),
                i.pointer.primary_released(),
                i.pointer.secondary_pressed(),
            )
        });
        if secondary_pressed && (response.hovered() || opts.dragging_sq.is_some()) {
            return ChessBoardAction::Cancel;
        }
        if primary_released && opts.dragging_sq.is_some() {
            let release_sq = ui
                .input(|i| i.pointer.interact_pos().or_else(|| i.pointer.hover_pos()))
                .filter(|_| response.contains_pointer())
                .and_then(pos_to_sq);
            return ChessBoardAction::Release(release_sq);
        }
        if primary_pressed && pressed_on(&response) {
            if let Some(pos) = ui.input(|i| i.pointer.press_origin().or_else(|| i.pointer.hover_pos())) {
                if let Some(sq) = pos_to_sq(pos) {
                    return ChessBoardAction::Press(sq);
                }
            }
        }
    }

    ChessBoardAction::None
}

/// Whether a press belongs to `board` and not to the side panel, a menu or a window over it.
pub fn pressed_on(board: &egui::Response) -> bool {
    board.is_pointer_button_down_on() || board.clicked()
}

#[inline]
fn quad_center(q: &[Pos2; 4]) -> Pos2 {
    Pos2::new(
        (q[0].x + q[1].x + q[2].x + q[3].x) * 0.25,
        (q[0].y + q[1].y + q[2].y + q[3].y) * 0.25,
    )
}

#[inline]
fn brighten(c: Color32, delta: f32) -> Color32 {
    let shift = (delta * 255.0) as i32;
    Color32::from_rgb(
        (c.r() as i32 + shift).clamp(0, 255) as u8,
        (c.g() as i32 + shift).clamp(0, 255) as u8,
        (c.b() as i32 + shift).clamp(0, 255) as u8,
    )
}

fn draw_eval_bar(painter: &Painter, rect: Rect, eval_white_cp: i32, flipped: bool, palette: Palette) {
    let norm = (eval_white_cp as f32 / 400.0).tanh();
    let white_frac = (0.5 + norm * 0.46).clamp(0.04, 0.96);

    let white_col = Color32::from_rgb(244, 240, 232);
    let black_col = Color32::from_rgb(36, 38, 44);

    painter.rect_filled(rect, 6.0, black_col);
    let white_h = rect.height() * white_frac;
    let white_rect = if flipped {
        Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.top() + white_h))
    } else {
        Rect::from_min_max(Pos2::new(rect.left(), rect.bottom() - white_h), rect.max)
    };
    painter.rect_filled(white_rect, 5.0, white_col);
    painter.rect_stroke(rect, 6.0, Stroke::new(1.0_f32, palette.border));

    let mid_y = rect.center().y;
    painter.line_segment(
        [Pos2::new(rect.left(), mid_y), Pos2::new(rect.right(), mid_y)],
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(128, 128, 128, 140)),
    );

    let label = ai::format_eval_score(eval_white_cp);
    let label_pos = if eval_white_cp >= 0 {
        if flipped {
            Pos2::new(rect.center().x, rect.top() + 12.0)
        } else {
            Pos2::new(rect.center().x, rect.bottom() - 12.0)
        }
    } else if flipped {
        Pos2::new(rect.center().x, rect.bottom() - 12.0)
    } else {
        Pos2::new(rect.center().x, rect.top() + 12.0)
    };
    let text_col = if eval_white_cp >= 0 { black_col } else { white_col };
    painter.text(label_pos, Align2::CENTER_CENTER, label, FontId::proportional(10.5), text_col);
}

fn draw_arrow(painter: &Painter, from: Pos2, to: Pos2, width: f32, color: Color32) {
    let dir = to - from;
    let len = dir.length();
    if len < 6.0 {
        return;
    }
    let u = dir / len;
    let perp = Vec2::new(-u.y, u.x);
    let head_len = width * 2.6;
    let head_w = width * 1.85;
    let shaft_end = to - u * head_len;

    let p1 = from + perp * (width * 0.48);
    let p2 = from - perp * (width * 0.48);
    let p3 = shaft_end - perp * (width * 0.48);
    let p4 = shaft_end - perp * head_w;
    let p5 = to;
    let p6 = shaft_end + perp * head_w;
    let p7 = shaft_end + perp * (width * 0.48);

    painter.add(Shape::convex_polygon(vec![p1, p2, p3, p7], color, Stroke::NONE));
    painter.add(Shape::convex_polygon(vec![p4, p5, p6], color, Stroke::NONE));
}

/// Draws a miniature 3D Staunton icon inside UI dialogs (such as pawn promotion picker).
pub fn draw_piece_preview(painter: &Painter, sprites: &Sprites3D, rect: Rect, color: Color, kind: PieceKind) {
    let tex = sprites.chess_tex(Piece::new(color, kind));
    painter.image(
        tex.id(),
        rect,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        Color32::WHITE,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everything that `render_chess_board` draws at the edges.
    fn drawn_area(layout: &BoardLayout, view_3d: bool) -> Rect {
        let BoardLayout { proj, slab_thickness, bar_rect } = layout;
        let (pad_u, pad_v) = board_padding(view_3d);
        let mut drawn = *bar_rect;
        for (u, v) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
            let pad = |x: f32, pad: f32| if x == 0.0 { -pad } else { 1.0 + pad };
            drawn.extend_with(proj.uv_to_screen(pad(u, pad_u), pad(v, pad_v)));
        }
        drawn.max.y += slab_thickness;
        // The king at the back.
        let v = 0.78 / 8.0;
        let size = proj.row_width(v) / 8.0 * if view_3d { 1.40 } else { 1.12 };
        drawn.extend_with_y(proj.uv_to_screen(0.5, v).y - size * 0.87);
        drawn
    }

    #[test]
    fn the_board_fills_the_space_and_never_leaves_it() {
        for view_3d in [true, false] {
            for (w, h) in [(560.0, 560.0), (880.0, 730.0), (1400.0, 900.0), (3000.0, 1500.0), (700.0, 1600.0)] {
                let area = Rect::from_min_size(Pos2::new(10.0, 50.0), Vec2::new(w, h));
                let drawn = drawn_area(&board_layout(area, view_3d), view_3d);
                assert!(area.expand(0.5).contains_rect(drawn), "{view_3d} {w}x{h}: {drawn:?}");
                let filled = (drawn.width() / w).max(drawn.height() / h);
                assert!(filled > 0.93, "{view_3d} {w}x{h}: only {filled}");
            }
        }
    }

    #[test]
    fn the_bar_does_not_cover_the_board() {
        for width in [560.0, 900.0, 2000.0] {
            let area = Rect::from_min_size(Pos2::ZERO, Vec2::new(width, 4000.0));
            let layout = board_layout(area, true);
            let (pad_u, pad_v) = board_padding(true);
            let corner = layout.proj.uv_to_screen(-pad_u, 1.0 + pad_v);
            assert!(layout.bar_rect.right() < corner.x);
        }
    }
}
