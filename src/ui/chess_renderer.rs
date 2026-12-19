use eframe::egui::{self, Align2, Color32, CursorIcon, FontId, Painter, Pos2, Rect, Sense, Shape, Stroke, Vec2};

use crate::games::chess::ai;
use crate::games::chess::board::{sq_file, sq_index, sq_rank, ChessMove, Color, Piece, PieceKind, Position};
use crate::ui::theme::Palette;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrowKind {
    CoachBest,
    Threat,
    AcademyGuide,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChessBoardAction {
    None,
    Press(u8),
    Release(Option<u8>),
    Cancel,
}

pub struct ChessRenderOptions<'a> {
    pub pos: &'a Position,
    pub flipped: bool,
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

/// Renders the Chess board with an evaluation bar beside it, supporting both
/// drag-and-drop and click-to-move with cursor feedback.
pub fn render_chess_board(ui: &mut egui::Ui, opts: &ChessRenderOptions) -> ChessBoardAction {
    let available = ui.available_size();
    let eval_bar_w = 28.0;
    let gap = 10.0;
    let board_side = (available.x - eval_bar_w - gap - 20.0)
        .min(available.y - 20.0)
        .clamp(280.0, 680.0);

    let total_w = eval_bar_w + gap + board_side;
    let total_h = board_side;
    let start_pad_x = ((available.x - total_w) * 0.5).max(0.0);
    let start_pad_y = ((available.y - total_h) * 0.5).max(0.0);

    let (outer_rect, response) = ui.allocate_exact_size(available, Sense::click_and_drag());
    let painter = ui.painter_at(outer_rect);

    let bar_rect = Rect::from_min_size(
        Pos2::new(outer_rect.left() + start_pad_x, outer_rect.top() + start_pad_y),
        Vec2::new(eval_bar_w, board_side),
    );
    draw_eval_bar(&painter, bar_rect, opts.eval_white_cp, opts.flipped, opts.palette);

    let board_rect = Rect::from_min_size(
        Pos2::new(bar_rect.right() + gap, bar_rect.top()),
        Vec2::new(board_side, board_side),
    );

    // Outer wooden frame with subtle drop shadow.
    let frame_rect = board_rect.expand(8.0);
    painter.rect_filled(frame_rect.translate(Vec2::new(0.0, 3.0)), 8.0, Color32::from_black_alpha(70));
    painter.rect_filled(frame_rect, 8.0, opts.palette.board_frame);
    painter.rect_stroke(frame_rect, 8.0, Stroke::new(1.5_f32, opts.palette.border));

    let sq_size = board_side / 8.0;

    let sq_to_rect = |sq: u8| -> Rect {
        let f = sq_file(sq);
        let r = sq_rank(sq);
        let col = if opts.flipped { 7 - f } else { f };
        let row = if opts.flipped { r } else { 7 - r };
        Rect::from_min_size(
            Pos2::new(board_rect.left() + col as f32 * sq_size, board_rect.top() + row as f32 * sq_size),
            Vec2::splat(sq_size),
        )
    };

    let pos_to_sq = |pos: Pos2| -> Option<u8> {
        if !board_rect.contains(pos) {
            return None;
        }
        let col = ((pos.x - board_rect.left()) / sq_size).floor().clamp(0.0, 7.0) as u8;
        let row = ((pos.y - board_rect.top()) / sq_size).floor().clamp(0.0, 7.0) as u8;
        let file = if opts.flipped { 7 - col } else { col };
        let rank = if opts.flipped { row } else { 7 - row };
        Some(sq_index(file, rank))
    };

    let pointer_pos = ui.input(|i| i.pointer.hover_pos().or_else(|| i.pointer.latest_pos()));
    let hover_sq = pointer_pos.and_then(pos_to_sq);

    let check_king_sq = if opts.pos.is_in_check(opts.pos.side_to_move) {
        opts.pos.king_square(opts.pos.side_to_move)
    } else {
        None
    };

    // Draw squares & highlights.
    for r in 0..8u8 {
        for f in 0..8u8 {
            let sq = sq_index(f, r);
            let rect = sq_to_rect(sq);
            let is_light = (f + r) % 2 == 1;
            painter.rect_filled(rect, 0.0, if is_light { opts.palette.light_sq } else { opts.palette.dark_sq });

            if let Some((lf, lt)) = opts.last_move {
                if sq == lf || sq == lt {
                    painter.rect_filled(rect, 0.0, opts.palette.last_move);
                }
            }
            if opts.selected_sq == Some(sq) {
                painter.rect_filled(rect, 0.0, opts.palette.selected);
            }
            if check_king_sq == Some(sq) {
                painter.circle_filled(
                    rect.center(),
                    sq_size * 0.48,
                    Color32::from_rgba_unmultiplied(235, 52, 52, 160),
                );
            }

            // Hanging piece warning ring.
            if opts.hanging_squares.contains(&sq) {
                painter.rect_stroke(
                    rect.shrink(3.0),
                    4.0,
                    Stroke::new(3.0_f32, Color32::from_rgba_unmultiplied(245, 130, 32, 220)),
                );
            }

            // Subtle hover border for clear mouse targeting.
            if opts.interactive && hover_sq == Some(sq) {
                let hover_color = if opts.dragging_sq.is_some() {
                    Color32::from_rgba_unmultiplied(255, 255, 255, 190)
                } else {
                    Color32::from_rgba_unmultiplied(255, 255, 255, 110)
                };
                painter.rect_stroke(rect.shrink(2.0), 3.0, Stroke::new(2.5_f32, hover_color));
            }

            // Rank & file coordinates inside border squares.
            let coord_color = if is_light {
                opts.palette.dark_sq
            } else {
                opts.palette.light_sq
            };
            let visual_col = if opts.flipped { 7 - f } else { f };
            let visual_row = if opts.flipped { r } else { 7 - r };
            if visual_col == 0 {
                painter.text(
                    Pos2::new(rect.left() + 3.0, rect.top() + 2.0),
                    Align2::LEFT_TOP,
                    (b'1' + r) as char,
                    FontId::proportional((sq_size * 0.19).max(10.0)),
                    coord_color,
                );
            }
            if visual_row == 7 {
                painter.text(
                    Pos2::new(rect.right() - 3.0, rect.bottom() - 2.0),
                    Align2::RIGHT_BOTTOM,
                    (b'a' + f) as char,
                    FontId::proportional((sq_size * 0.19).max(10.0)),
                    coord_color,
                );
            }
        }
    }

    // Draw pieces (custom crisp vector Staunton silhouettes), skipping the piece currently being dragged.
    for sq in 0..64u8 {
        if opts.dragging_sq == Some(sq) {
            continue;
        }
        if let Some(piece) = opts.pos.piece_at(sq) {
            draw_chess_piece(&painter, sq_to_rect(sq), piece);
        }
    }

    // Draw legal target dots (color-coded safe vs attacked for didactic clarity!).
    if opts.selected_sq.is_some() {
        let mut drawn = [false; 64];
        for mv in opts.legal_targets {
            if drawn[mv.to as usize] {
                continue;
            }
            drawn[mv.to as usize] = true;
            let rect = sq_to_rect(mv.to);
            let is_capture = opts.pos.piece_at(mv.to).is_some() || mv.is_en_passant;

            let dot_color = if opts.show_safe_dots {
                let after = opts.pos.make_move_unchecked(*mv);
                let attacked = after.square_attacked_by(mv.to, after.side_to_move);
                if attacked {
                    Color32::from_rgba_unmultiplied(230, 72, 62, 200) // red = attacked
                } else {
                    Color32::from_rgba_unmultiplied(46, 194, 112, 205) // green = safe
                }
            } else {
                Color32::from_rgba_unmultiplied(30, 30, 30, 120)
            };

            if is_capture {
                painter.circle_stroke(rect.center(), sq_size * 0.42, Stroke::new(4.0_f32, dot_color));
            } else {
                painter.circle_filled(rect.center(), sq_size * 0.16, dot_color);
            }
        }
    }

    // Draw tactical / coaching / academy guide arrows on top.
    for &(from, to, kind) in opts.arrows {
        let color = match kind {
            ArrowKind::CoachBest => Color32::from_rgba_unmultiplied(46, 204, 113, 210),
            ArrowKind::Threat => Color32::from_rgba_unmultiplied(235, 77, 75, 205),
            ArrowKind::AcademyGuide => Color32::from_rgba_unmultiplied(245, 196, 56, 230),
        };
        draw_arrow(&painter, sq_to_rect(from).center(), sq_to_rect(to).center(), sq_size * 0.14, color);
    }

    // Draw dragged piece floating smoothly under the mouse cursor on top of everything.
    if let (Some(drag_sq), Some(p)) = (opts.dragging_sq, pointer_pos) {
        if let Some(piece) = opts.pos.piece_at(drag_sq) {
            let drag_rect = Rect::from_center_size(p, Vec2::splat(sq_size * 1.12));
            draw_chess_piece(&painter, drag_rect, piece);
        }
    }

    // Update mouse cursor icon for tactile feedback.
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

    // Handle press / release / right-click cancel for both drag-and-drop and click-to-move.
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
                .and_then(pos_to_sq);
            return ChessBoardAction::Release(release_sq);
        }
        if primary_pressed {
            if let Some(pos) = ui.input(|i| i.pointer.press_origin().or_else(|| i.pointer.hover_pos())) {
                if let Some(sq) = pos_to_sq(pos) {
                    return ChessBoardAction::Press(sq);
                }
            }
        }
    }

    ChessBoardAction::None
}

fn draw_eval_bar(painter: &Painter, rect: Rect, eval_white_cp: i32, flipped: bool, palette: Palette) {
    // Clamp evaluation visually to [-8, +8] pawns using smooth tanh.
    let norm = (eval_white_cp as f32 / 400.0).tanh(); // -1..+1
    let white_frac = (0.5 + norm * 0.46).clamp(0.04, 0.96);

    let white_col = Color32::from_rgb(242, 240, 234);
    let black_col = Color32::from_rgb(42, 42, 46);

    painter.rect_filled(rect, 5.0, black_col);
    let white_h = rect.height() * white_frac;
    let white_rect = if flipped {
        Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.top() + white_h))
    } else {
        Rect::from_min_max(Pos2::new(rect.left(), rect.bottom() - white_h), rect.max)
    };
    painter.rect_filled(white_rect, 4.0, white_col);
    painter.rect_stroke(rect, 5.0, Stroke::new(1.0, palette.border));

    // Midline mark.
    let mid_y = rect.center().y;
    painter.line_segment(
        [Pos2::new(rect.left(), mid_y), Pos2::new(rect.right(), mid_y)],
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(128, 128, 128, 140)),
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
    painter.text(label_pos, Align2::CENTER_CENTER, label, FontId::proportional(9.5), text_col);
}

fn draw_arrow(painter: &Painter, from: Pos2, to: Pos2, width: f32, color: Color32) {
    let dir = to - from;
    let len = dir.length();
    if len < 6.0 {
        return;
    }
    let u = dir / len;
    let perp = Vec2::new(-u.y, u.x);
    let head_len = width * 2.7;
    let head_w = width * 1.9;
    let shaft_end = to - u * head_len;

    let p1 = from + perp * (width * 0.5);
    let p2 = from - perp * (width * 0.5);
    let p3 = shaft_end - perp * (width * 0.5);
    let p4 = shaft_end - perp * head_w;
    let p5 = to;
    let p6 = shaft_end + perp * head_w;
    let p7 = shaft_end + perp * (width * 0.5);

    painter.add(Shape::convex_polygon(vec![p1, p2, p3, p7], color, Stroke::NONE));
    painter.add(Shape::convex_polygon(vec![p4, p5, p6], color, Stroke::NONE));
}

/// Custom vector Staunton-inspired chess piece renderer (crisp on every OS, zero font issues).
pub fn draw_chess_piece(painter: &Painter, rect: Rect, piece: Piece) {
    let s = rect.width().min(rect.height());
    let c = rect.center();
    let (fill, outline, detail) = match piece.color {
        Color::White => (
            Color32::from_rgb(248, 244, 234),
            Color32::from_rgb(42, 34, 28),
            Color32::from_rgb(175, 160, 140),
        ),
        Color::Black => (
            Color32::from_rgb(38, 36, 40),
            Color32::from_rgb(218, 206, 186),
            Color32::from_rgb(120, 114, 122),
        ),
    };
    let stroke = Stroke::new((s * 0.032).max(1.2), outline);

    // Coordinate helper relative to center in [-0.5, +0.5] units.
    let pt = |x: f32, y: f32| Pos2::new(c.x + x * s, c.y + y * s);

    // Ground drop shadow.
    painter.circle_filled(pt(0.0, 0.36), s * 0.24, Color32::from_black_alpha(40));

    match piece.kind {
        PieceKind::Pawn => {
            // Base
            let base = vec![
                pt(-0.26, 0.36),
                pt(0.26, 0.36),
                pt(0.22, 0.24),
                pt(-0.22, 0.24),
            ];
            painter.add(Shape::convex_polygon(base, fill, stroke));
            // Body
            let body = vec![
                pt(-0.17, 0.24),
                pt(0.17, 0.24),
                pt(0.09, -0.02),
                pt(-0.09, -0.02),
            ];
            painter.add(Shape::convex_polygon(body, fill, stroke));
            // Collar
            painter.rect_filled(
                Rect::from_center_size(pt(0.0, -0.04), Vec2::new(s * 0.26, s * 0.065)),
                s * 0.03,
                fill,
            );
            painter.rect_stroke(
                Rect::from_center_size(pt(0.0, -0.04), Vec2::new(s * 0.26, s * 0.065)),
                s * 0.03,
                stroke,
            );
            // Head
            painter.circle(pt(0.0, -0.20), s * 0.145, fill, stroke);
        }
        PieceKind::Rook => {
            let base = vec![
                pt(-0.30, 0.36),
                pt(0.30, 0.36),
                pt(0.24, 0.22),
                pt(-0.24, 0.22),
            ];
            painter.add(Shape::convex_polygon(base, fill, stroke));
            let body = vec![
                pt(-0.20, 0.22),
                pt(0.20, 0.22),
                pt(0.18, -0.14),
                pt(-0.18, -0.14),
            ];
            painter.add(Shape::convex_polygon(body, fill, stroke));
            // Battlements
            let top = Rect::from_min_max(pt(-0.24, -0.25), pt(0.24, -0.12));
            painter.rect_filled(top, 2.0, fill);
            painter.rect_stroke(top, 2.0, stroke);
            for cx in [-0.18_f32, 0.0, 0.18] {
                let merlon = Rect::from_center_size(pt(cx, -0.30), Vec2::new(s * 0.11, s * 0.12));
                painter.rect_filled(merlon, 1.5, fill);
                painter.rect_stroke(merlon, 1.5, stroke);
            }
            painter.line_segment([pt(-0.16, 0.06), pt(0.16, 0.06)], Stroke::new(1.5, detail));
        }
        PieceKind::Knight => {
            let base = vec![
                pt(-0.30, 0.36),
                pt(0.30, 0.36),
                pt(0.24, 0.22),
                pt(-0.24, 0.22),
            ];
            painter.add(Shape::convex_polygon(base, fill, stroke));
            // Horse silhouette polygon.
            let horse = vec![
                pt(-0.20, 0.22),
                pt(0.20, 0.22),
                pt(0.18, -0.02),
                pt(0.24, -0.18),
                pt(0.12, -0.32),
                pt(-0.02, -0.34),
                pt(-0.08, -0.40),
                pt(-0.14, -0.28),
                pt(-0.28, -0.14),
                pt(-0.26, -0.02),
                pt(-0.10, -0.04),
                pt(-0.08, 0.06),
            ];
            painter.add(Shape::Path(egui::epaint::PathShape {
                points: horse,
                closed: true,
                fill,
                stroke: stroke.into(),
            }));
            // Eye
            painter.circle_filled(pt(-0.08, -0.20), s * 0.032, outline);
        }
        PieceKind::Bishop => {
            let base = vec![
                pt(-0.29, 0.36),
                pt(0.29, 0.36),
                pt(0.22, 0.22),
                pt(-0.22, 0.22),
            ];
            painter.add(Shape::convex_polygon(base, fill, stroke));
            let body = vec![
                pt(-0.17, 0.22),
                pt(0.17, 0.22),
                pt(0.11, 0.02),
                pt(-0.11, 0.02),
            ];
            painter.add(Shape::convex_polygon(body, fill, stroke));
            // Mitre head
            let mitre = vec![
                pt(0.0, -0.32),
                pt(0.18, -0.08),
                pt(0.11, 0.06),
                pt(-0.11, 0.06),
                pt(-0.18, -0.08),
            ];
            painter.add(Shape::convex_polygon(mitre, fill, stroke));
            // Top finial
            painter.circle(pt(0.0, -0.36), s * 0.055, fill, stroke);
            // Diagonal slit
            painter.line_segment([pt(-0.06, -0.12), pt(0.08, -0.20)], Stroke::new(s * 0.032, outline));
        }
        PieceKind::Queen => {
            let base = vec![
                pt(-0.32, 0.36),
                pt(0.32, 0.36),
                pt(0.25, 0.22),
                pt(-0.25, 0.22),
            ];
            painter.add(Shape::convex_polygon(base, fill, stroke));
            // 5-point crown body
            let crown = vec![
                pt(-0.24, 0.22),
                pt(0.24, 0.22),
                pt(0.32, -0.22),
                pt(0.14, -0.04),
                pt(0.12, -0.30),
                pt(0.0, -0.08),
                pt(-0.12, -0.30),
                pt(-0.14, -0.04),
                pt(-0.32, -0.22),
            ];
            painter.add(Shape::Path(egui::epaint::PathShape {
                points: crown,
                closed: true,
                fill,
                stroke: stroke.into(),
            }));
            for (px, py) in [(-0.32, -0.25), (-0.12, -0.33), (0.0, -0.14), (0.12, -0.33), (0.32, -0.25)] {
                painter.circle(pt(px, py), s * 0.042, fill, stroke);
            }
            painter.line_segment([pt(-0.20, 0.14), pt(0.20, 0.14)], Stroke::new(1.5, detail));
        }
        PieceKind::King => {
            let base = vec![
                pt(-0.32, 0.36),
                pt(0.32, 0.36),
                pt(0.25, 0.22),
                pt(-0.25, 0.22),
            ];
            painter.add(Shape::convex_polygon(base, fill, stroke));
            let body = vec![
                pt(-0.22, 0.22),
                pt(0.22, 0.22),
                pt(0.28, -0.08),
                pt(0.10, -0.20),
                pt(-0.10, -0.20),
                pt(-0.28, -0.08),
            ];
            painter.add(Shape::convex_polygon(body, fill, stroke));
            // Cross on top
            let cross_s = Stroke::new((s * 0.065).max(2.0), outline);
            painter.line_segment([pt(0.0, -0.20), pt(0.0, -0.40)], cross_s);
            painter.line_segment([pt(-0.09, -0.32), pt(0.09, -0.32)], cross_s);
            let inner_s = Stroke::new((s * 0.028).max(1.0), fill);
            painter.line_segment([pt(0.0, -0.22), pt(0.0, -0.38)], inner_s);
            painter.line_segment([pt(-0.07, -0.32), pt(0.07, -0.32)], inner_s);
            painter.line_segment([pt(-0.18, 0.08), pt(0.18, 0.08)], Stroke::new(1.5, detail));
        }
    }
}
