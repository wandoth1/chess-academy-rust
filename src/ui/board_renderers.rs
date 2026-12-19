use eframe::egui::{self, Align2, Color32, CursorIcon, FontId, Pos2, Rect, Sense, Stroke, Vec2};

use crate::games::checkers::{CheckersBoard, CheckersMove};
use crate::games::chinese_checkers::{all_holes, hex_to_xy, is_north_home, is_south_home, CcBoard, CcMove, Hex};
use crate::games::go::{GoBoard, Stone, GO_SIZE};
use crate::games::gomoku::{GomokuBoard, GomokuStatus, GomokuStone, GOMOKU_SIZE};
use crate::ui::chess_renderer::pressed_on;
use crate::ui::sprites_3d::Sprites3D;
use crate::ui::theme::Palette;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardPointerAction<T> {
    None,
    Press(T),
    Release(Option<T>),
    Cancel,
}

fn draw_3d_slab(painter: &egui::Painter, rect: Rect, thickness: f32, palette: Palette) {
    // Soft ambient desk drop shadows.
    painter.rect_filled(
        rect.expand(10.0).translate(Vec2::new(0.0, thickness + 10.0)),
        12.0,
        Color32::from_black_alpha(42),
    );
    painter.rect_filled(
        rect.expand(4.0).translate(Vec2::new(0.0, thickness + 4.0)),
        10.0,
        Color32::from_black_alpha(58),
    );
    // Visible front 3D slab edge.
    let side_rect = Rect::from_min_max(
        Pos2::new(rect.left(), rect.bottom() - 8.0),
        Pos2::new(rect.right(), rect.bottom() + thickness),
    );
    painter.rect_filled(side_rect, 8.0, palette.slab_front);
    painter.rect_stroke(side_rect, 8.0, Stroke::new(1.0_f32, Color32::from_black_alpha(110)));
    // Top face.
    painter.rect_filled(rect, 9.0, palette.board_frame);
    painter.rect_stroke(rect, 9.0, Stroke::new(1.5_f32, palette.border));
}

fn draw_tex_centered(painter: &egui::Painter, tex_id: egui::TextureId, center: Pos2, size: f32) {
    let rect = Rect::from_center_size(center, Vec2::splat(size));
    painter.image(
        tex_id,
        rect,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        Color32::WHITE,
    );
}

// =============================================================================
// CHECKERS 8x8 RENDERER (3D turned wooden discs + crowns)
// =============================================================================
pub fn render_checkers_board(
    ui: &mut egui::Ui,
    board: &CheckersBoard,
    sprites: &Sprites3D,
    selected: Option<(usize, usize)>,
    dragging: Option<(usize, usize)>,
    legal_moves: &[CheckersMove],
    hint_move: Option<&CheckersMove>,
    palette: Palette,
) -> BoardPointerAction<(usize, usize)> {
    let available = ui.available_size();
    let side = (available.x - 44.0).min(available.y - 64.0).max(240.0);
    let (outer, response) = ui.allocate_exact_size(available, Sense::click_and_drag());
    let painter = ui.painter_at(outer);

    let board_rect = Rect::from_center_size(outer.center() - Vec2::new(0.0, 6.0), Vec2::splat(side));
    draw_3d_slab(&painter, board_rect.expand(12.0), 14.0, palette);

    let sq = side / 8.0;
    let pos_to_rc = |pos: Pos2| -> Option<(usize, usize)> {
        if !board_rect.contains(pos) {
            return None;
        }
        let c = ((pos.x - board_rect.left()) / sq).floor().clamp(0.0, 7.0) as usize;
        let r = ((pos.y - board_rect.top()) / sq).floor().clamp(0.0, 7.0) as usize;
        Some((r, c))
    };

    let pointer_pos = ui.input(|i| i.pointer.hover_pos().or_else(|| i.pointer.latest_pos()));
    let hover_rc = pointer_pos.filter(|_| response.contains_pointer()).and_then(pos_to_rc);

    let mandatory_from: Vec<(usize, usize)> = legal_moves
        .iter()
        .filter(|m| m.is_capture())
        .map(|m| m.from())
        .collect();

    for r in 0..8 {
        for c in 0..8 {
            let rect = Rect::from_min_size(
                Pos2::new(board_rect.left() + c as f32 * sq, board_rect.top() + r as f32 * sq),
                Vec2::splat(sq),
            );
            let is_light = (r + c) % 2 == 0;
            painter.rect_filled(rect, 0.0, if is_light { palette.light_sq } else { palette.dark_sq });

            if selected == Some((r, c)) {
                painter.rect_filled(rect, 0.0, palette.selected);
            }
            if mandatory_from.contains(&(r, c)) {
                painter.rect_stroke(
                    rect.shrink(3.0),
                    4.0,
                    Stroke::new(3.0_f32, Color32::from_rgb(245, 196, 56)),
                );
            }
            if hover_rc == Some((r, c)) {
                painter.rect_stroke(
                    rect.shrink(2.0),
                    3.0,
                    Stroke::new(2.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 130)),
                );
            }

            if dragging != Some((r, c)) {
                if let Some(piece) = board.cells[r][c] {
                    draw_tex_centered(&painter, sprites.checker_tex(piece).id(), rect.center(), sq * 0.94);
                }
            }
        }
    }

    // Legal destination dots for selected piece.
    if let Some(sel) = selected {
        for mv in legal_moves.iter().filter(|m| m.from() == sel) {
            let (tr, tc) = mv.to();
            let center = Pos2::new(
                board_rect.left() + (tc as f32 + 0.5) * sq,
                board_rect.top() + (tr as f32 + 0.5) * sq,
            );
            let col = if mv.is_capture() {
                Color32::from_rgb(245, 196, 56)
            } else {
                Color32::from_rgb(46, 208, 124)
            };
            painter.circle(center, sq * 0.16, col, Stroke::new(1.5_f32, Color32::from_black_alpha(150)));
        }
    }

    // Hint / Academy jump path.
    if let Some(hm) = hint_move {
        for pair in hm.path.windows(2) {
            let p0 = Pos2::new(
                board_rect.left() + (pair[0].1 as f32 + 0.5) * sq,
                board_rect.top() + (pair[0].0 as f32 + 0.5) * sq,
            );
            let p1 = Pos2::new(
                board_rect.left() + (pair[1].1 as f32 + 0.5) * sq,
                board_rect.top() + (pair[1].0 as f32 + 0.5) * sq,
            );
            painter.line_segment([p0, p1], Stroke::new(5.0_f32, Color32::from_rgba_unmultiplied(245, 196, 56, 220)));
            painter.circle_filled(p1, sq * 0.11, Color32::from_rgb(245, 196, 56));
        }
    }

    // Dragged 3D checker floating under cursor.
    if let (Some((dr, dc)), Some(p)) = (dragging, pointer_pos) {
        if let Some(piece) = board.cells[dr][dc] {
            painter.circle_filled(p + Vec2::new(0.0, 9.0), sq * 0.36, Color32::from_black_alpha(65));
            draw_tex_centered(&painter, sprites.checker_tex(piece).id(), p, sq * 1.06);
        }
    }

    if dragging.is_some() {
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    } else if let Some(hrc) = hover_rc {
        let is_target = selected.is_some_and(|sel| legal_moves.iter().any(|m| m.from() == sel && m.to() == hrc));
        let is_movable = legal_moves.iter().any(|m| m.from() == hrc);
        if is_target {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        } else if is_movable {
            ui.ctx().set_cursor_icon(CursorIcon::Grab);
        }
    }

    let (primary_pressed, primary_released, secondary_pressed) = ui.input(|i| {
        (
            i.pointer.primary_pressed(),
            i.pointer.primary_released(),
            i.pointer.secondary_pressed(),
        )
    });
    if secondary_pressed && (response.hovered() || dragging.is_some()) {
        return BoardPointerAction::Cancel;
    }
    if primary_released && dragging.is_some() {
        let rel = ui
            .input(|i| i.pointer.interact_pos().or_else(|| i.pointer.hover_pos()))
            .filter(|_| response.contains_pointer())
            .and_then(pos_to_rc);
        return BoardPointerAction::Release(rel);
    }
    if primary_pressed && pressed_on(&response) {
        if let Some(pos) = ui.input(|i| i.pointer.press_origin().or_else(|| i.pointer.hover_pos())) {
            if let Some(rc) = pos_to_rc(pos) {
                return BoardPointerAction::Press(rc);
            }
        }
    }
    BoardPointerAction::None
}

// =============================================================================
// CHINESE CHECKERS 121-HOLE STAR RENDERER (3D glass marbles)
// =============================================================================
pub fn render_chinese_checkers_board(
    ui: &mut egui::Ui,
    board: &CcBoard,
    sprites: &Sprites3D,
    selected: Option<Hex>,
    dragging: Option<Hex>,
    legal_from_sel: &[CcMove],
    hint_move: Option<&CcMove>,
    palette: Palette,
) -> BoardPointerAction<Hex> {
    let available = ui.available_size();
    let side = (available.x - 24.0).min(available.y - 34.0).max(240.0);
    let (outer, response) = ui.allocate_exact_size(available, Sense::click_and_drag());
    let painter = ui.painter_at(outer);

    let center = outer.center() - Vec2::new(0.0, 6.0);
    let scale = side / 27.5;

    let to_screen = |h: Hex| -> Pos2 {
        let (x, y) = hex_to_xy(h);
        Pos2::new(center.x + x * scale, center.y + y * scale)
    };

    // Thick 3D circular wooden plaque.
    painter.circle_filled(center + Vec2::new(0.0, 18.0), side * 0.49, Color32::from_black_alpha(48));
    painter.circle_filled(center + Vec2::new(0.0, 11.0), side * 0.485, palette.slab_front);
    painter.circle(center, side * 0.48, palette.board_frame, Stroke::new(2.0_f32, palette.border));
    painter.circle_filled(center, side * 0.455, palette.wood_board);
    painter.circle_stroke(center, side * 0.455, Stroke::new(1.5_f32, palette.accent.linear_multiply(0.5)));

    let hole_r = scale * 0.56;
    let holes = all_holes();

    let pos_to_hex = |pos: Pos2| -> Option<Hex> {
        let mut closest: Option<(Hex, f32)> = None;
        for &h in &holes {
            let d = to_screen(h).distance(pos);
            if d <= hole_r * 1.65 && closest.is_none_or(|(_, bd)| d < bd) {
                closest = Some((h, d));
            }
        }
        closest.map(|(h, _)| h)
    };

    let pointer_pos = ui.input(|i| i.pointer.hover_pos().or_else(|| i.pointer.latest_pos()));
    let hover_hex = pointer_pos.filter(|_| response.contains_pointer()).and_then(pos_to_hex);

    if let Some(hm) = hint_move {
        for pair in hm.path.windows(2) {
            painter.line_segment(
                [to_screen(pair[0]), to_screen(pair[1])],
                Stroke::new(4.5_f32, Color32::from_rgba_unmultiplied(245, 196, 56, 220)),
            );
        }
    }

    for mv in legal_from_sel {
        if mv.path.len() > 2 {
            for pair in mv.path.windows(2) {
                painter.line_segment(
                    [to_screen(pair[0]), to_screen(pair[1])],
                    Stroke::new(2.2_f32, Color32::from_rgba_unmultiplied(46, 204, 113, 140)),
                );
            }
        }
    }

    for &h in &holes {
        let p = to_screen(h);
        let hole_tint = if is_north_home(h) {
            Color32::from_rgb(122, 178, 170)
        } else if is_south_home(h) {
            Color32::from_rgb(212, 152, 138)
        } else {
            Color32::from_rgb(164, 128, 86)
        };
        painter.circle(p, hole_r, hole_tint, Stroke::new(1.0_f32, Color32::from_black_alpha(75)));

        if legal_from_sel.iter().any(|m| m.to() == h) {
            painter.circle_stroke(p, hole_r * 1.18, Stroke::new(3.0_f32, Color32::from_rgb(46, 208, 124)));
        }
        if hover_hex == Some(h) && dragging.is_some() {
            painter.circle_stroke(p, hole_r * 1.24, Stroke::new(2.5_f32, Color32::WHITE));
        }

        if dragging != Some(h) {
            if let Some(&owner) = board.marbles.get(&h) {
                draw_tex_centered(&painter, sprites.marble_tex(owner).id(), p, hole_r * 2.38);
                if selected == Some(h) {
                    painter.circle_stroke(p, hole_r * 1.22, Stroke::new(3.0_f32, Color32::from_rgb(245, 212, 72)));
                }
            }
        }
    }

    if let (Some(dh), Some(p)) = (dragging, pointer_pos) {
        if let Some(&owner) = board.marbles.get(&dh) {
            painter.circle_filled(p + Vec2::new(0.0, 8.0), hole_r * 0.9, Color32::from_black_alpha(65));
            draw_tex_centered(&painter, sprites.marble_tex(owner).id(), p, hole_r * 2.66);
        }
    }

    if dragging.is_some() {
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    } else if let Some(hh) = hover_hex {
        let is_target = legal_from_sel.iter().any(|m| m.to() == hh);
        let is_own = board.marbles.get(&hh) == Some(&board.turn);
        if is_target {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        } else if is_own {
            ui.ctx().set_cursor_icon(CursorIcon::Grab);
        }
    }

    let (primary_pressed, primary_released, secondary_pressed) = ui.input(|i| {
        (
            i.pointer.primary_pressed(),
            i.pointer.primary_released(),
            i.pointer.secondary_pressed(),
        )
    });
    if secondary_pressed && (response.hovered() || dragging.is_some()) {
        return BoardPointerAction::Cancel;
    }
    if primary_released && dragging.is_some() {
        let rel = ui
            .input(|i| i.pointer.interact_pos().or_else(|| i.pointer.hover_pos()))
            .filter(|_| response.contains_pointer())
            .and_then(pos_to_hex);
        return BoardPointerAction::Release(rel);
    }
    if primary_pressed && pressed_on(&response) {
        if let Some(pos) = ui.input(|i| i.pointer.press_origin().or_else(|| i.pointer.hover_pos())) {
            if let Some(h) = pos_to_hex(pos) {
                return BoardPointerAction::Press(h);
            }
        }
    }
    BoardPointerAction::None
}

// =============================================================================
// GO 9x9 (IGO / WEIQI) RENDERER (3D biconvex Yunzi & clam-shell stones)
// =============================================================================
pub fn render_go_board(
    ui: &mut egui::Ui,
    board: &GoBoard,
    sprites: &Sprites3D,
    show_coach_overlays: bool,
    hint: Option<(usize, usize)>,
    palette: Palette,
) -> Option<(usize, usize)> {
    let available = ui.available_size();
    let side = (available.x - 36.0).min(available.y - 60.0).max(240.0);
    let (outer, response) = ui.allocate_exact_size(available, Sense::click_and_drag());
    let painter = ui.painter_at(outer);

    let board_rect = Rect::from_center_size(outer.center() - Vec2::new(0.0, 6.0), Vec2::splat(side));
    draw_3d_slab(&painter, board_rect.expand(6.0), 15.0, palette);
    painter.rect_filled(board_rect, 6.0, palette.wood_board);

    let pad = side * 0.085;
    let grid = side - pad * 2.0;
    let step = grid / (GO_SIZE as f32 - 1.0);
    let origin = Pos2::new(board_rect.left() + pad, board_rect.top() + pad);

    let inter = |r: usize, c: usize| Pos2::new(origin.x + c as f32 * step, origin.y + r as f32 * step);
    let pos_to_rc = |pos: Pos2| -> Option<(usize, usize)> {
        let mut closest: Option<((usize, usize), f32)> = None;
        for r in 0..GO_SIZE {
            for c in 0..GO_SIZE {
                let d = inter(r, c).distance(pos);
                if d <= step * 0.48 && closest.is_none_or(|(_, bd)| d < bd) {
                    closest = Some(((r, c), d));
                }
            }
        }
        closest.map(|(rc, _)| rc)
    };

    let line_s = Stroke::new(1.3_f32, palette.wood_line);
    for i in 0..GO_SIZE {
        painter.line_segment([inter(i, 0), inter(i, GO_SIZE - 1)], line_s);
        painter.line_segment([inter(0, i), inter(GO_SIZE - 1, i)], line_s);
    }

    for &(r, c) in &[(2, 2), (2, 6), (6, 2), (6, 6), (4, 4)] {
        painter.circle_filled(inter(r, c), (step * 0.08).max(3.0), palette.wood_line);
    }

    let atari = if show_coach_overlays {
        board.atari_stones()
    } else {
        Vec::new()
    };

    let stone_r = step * 0.44;
    for r in 0..GO_SIZE {
        for c in 0..GO_SIZE {
            let p = inter(r, c);
            if let Some(stone) = board.cells[r][c] {
                draw_tex_centered(&painter, sprites.stone_tex(stone).id(), p, step * 1.02);
                if board.last_move == Some((r, c)) {
                    let dot_c = if stone == Stone::Black {
                        Color32::from_rgb(245, 200, 74)
                    } else {
                        Color32::from_rgb(214, 64, 60)
                    };
                    painter.circle_stroke(p, stone_r * 0.36, Stroke::new(2.2_f32, dot_c));
                }
                if atari.contains(&(r, c)) {
                    painter.circle_stroke(p, stone_r * 1.02, Stroke::new(3.0_f32, Color32::from_rgb(245, 76, 56)));
                } else if show_coach_overlays && board.last_move != Some((r, c)) {
                    let (_, libs) = board.group_and_liberties(r, c);
                    let badge_col = if stone == Stone::Black {
                        Color32::from_white_alpha(190)
                    } else {
                        Color32::from_black_alpha(170)
                    };
                    painter.text(
                        p,
                        Align2::CENTER_CENTER,
                        libs.len().to_string(),
                        FontId::proportional((stone_r * 0.72).max(9.0)),
                        badge_col,
                    );
                }
            }
        }
    }

    // Translucent 3D ghost preview stone.
    if let Some((hr, hc)) = response.hover_pos().and_then(pos_to_rc) {
        if board.cells[hr][hc].is_none() && board.ko_point != Some((hr, hc)) && !board.is_over() {
            let rect = Rect::from_center_size(inter(hr, hc), Vec2::splat(step * 1.02));
            painter.image(
                sprites.stone_tex(board.turn).id(),
                rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::from_white_alpha(145),
            );
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
    }

    if let Some((hr, hc)) = hint {
        painter.circle_stroke(inter(hr, hc), stone_r * 0.8, Stroke::new(3.5_f32, Color32::from_rgb(245, 196, 56)));
        painter.circle_filled(inter(hr, hc), stone_r * 0.25, Color32::from_rgb(46, 204, 113));
    }

    if let Some((kr, kc)) = board.ko_point {
        let kp = inter(kr, kc);
        painter.rect_stroke(
            Rect::from_center_size(kp, Vec2::splat(stone_r * 0.8)),
            2.0,
            Stroke::new(2.0_f32, Color32::from_rgb(235, 77, 75)),
        );
    }

    if ui.input(|i| i.pointer.primary_pressed()) && pressed_on(&response) {
        if let Some(pos) = ui.input(|i| i.pointer.press_origin().or_else(|| i.pointer.hover_pos())) {
            return pos_to_rc(pos);
        }
    }
    None
}

// =============================================================================
// GOMOKU 15x15 RENDERER (3D biconvex stones)
// =============================================================================
pub fn render_gomoku_board(
    ui: &mut egui::Ui,
    board: &GomokuBoard,
    sprites: &Sprites3D,
    show_coach_overlays: bool,
    hint: Option<(usize, usize)>,
    palette: Palette,
) -> Option<(usize, usize)> {
    let available = ui.available_size();
    let side = (available.x - 36.0).min(available.y - 60.0).max(240.0);
    let (outer, response) = ui.allocate_exact_size(available, Sense::click_and_drag());
    let painter = ui.painter_at(outer);

    let board_rect = Rect::from_center_size(outer.center() - Vec2::new(0.0, 6.0), Vec2::splat(side));
    draw_3d_slab(&painter, board_rect.expand(6.0), 15.0, palette);
    painter.rect_filled(board_rect, 6.0, palette.wood_board);

    let pad = side * 0.055;
    let grid = side - pad * 2.0;
    let step = grid / (GOMOKU_SIZE as f32 - 1.0);
    let origin = Pos2::new(board_rect.left() + pad, board_rect.top() + pad);

    let inter = |r: usize, c: usize| Pos2::new(origin.x + c as f32 * step, origin.y + r as f32 * step);
    let pos_to_rc = |pos: Pos2| -> Option<(usize, usize)> {
        let mut closest: Option<((usize, usize), f32)> = None;
        for r in 0..GOMOKU_SIZE {
            for c in 0..GOMOKU_SIZE {
                let d = inter(r, c).distance(pos);
                if d <= step * 0.48 && closest.is_none_or(|(_, bd)| d < bd) {
                    closest = Some(((r, c), d));
                }
            }
        }
        closest.map(|(rc, _)| rc)
    };

    let line_s = Stroke::new(1.1_f32, palette.wood_line);
    for i in 0..GOMOKU_SIZE {
        painter.line_segment([inter(i, 0), inter(i, GOMOKU_SIZE - 1)], line_s);
        painter.line_segment([inter(0, i), inter(GOMOKU_SIZE - 1, i)], line_s);
    }

    for &(r, c) in &[(3, 3), (3, 11), (11, 3), (11, 11), (7, 7)] {
        painter.circle_filled(inter(r, c), (step * 0.11).max(2.5), palette.wood_line);
    }

    if show_coach_overlays && matches!(board.status(), GomokuStatus::Ongoing) {
        for (tr, tc) in board.threat_points(board.turn.opposite()) {
            painter.circle_stroke(
                inter(tr, tc),
                step * 0.36,
                Stroke::new(2.6_f32, Color32::from_rgba_unmultiplied(235, 72, 62, 210)),
            );
        }
    }

    let stone_r = step * 0.44;
    for r in 0..GOMOKU_SIZE {
        for c in 0..GOMOKU_SIZE {
            let Some(stone) = board.cells[r][c] else {
                continue;
            };
            let p = inter(r, c);
            let mapped = match stone {
                GomokuStone::Black => Stone::Black,
                GomokuStone::White => Stone::White,
            };
            draw_tex_centered(&painter, sprites.stone_tex(mapped).id(), p, step * 1.02);
            if board.last_move == Some((r, c)) {
                painter.circle_filled(p, stone_r * 0.24, Color32::from_rgb(245, 196, 56));
            }
        }
    }

    if matches!(board.status(), GomokuStatus::Ongoing) {
        if let Some((hr, hc)) = response.hover_pos().and_then(pos_to_rc) {
            if board.cells[hr][hc].is_none() {
                let mapped = match board.turn {
                    GomokuStone::Black => Stone::Black,
                    GomokuStone::White => Stone::White,
                };
                let rect = Rect::from_center_size(inter(hr, hc), Vec2::splat(step * 1.02));
                painter.image(
                    sprites.stone_tex(mapped).id(),
                    rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::from_white_alpha(145),
                );
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
        }
    }

    if let GomokuStatus::Won { line, .. } = board.status() {
        painter.line_segment(
            [inter(line[0].0, line[0].1), inter(line[4].0, line[4].1)],
            Stroke::new(5.0_f32, Color32::from_rgba_unmultiplied(46, 224, 130, 225)),
        );
    }

    if let Some((hr, hc)) = hint {
        painter.circle_stroke(inter(hr, hc), step * 0.42, Stroke::new(3.2_f32, Color32::from_rgb(245, 196, 56)));
    }

    if ui.input(|i| i.pointer.primary_pressed()) && pressed_on(&response) {
        if let Some(pos) = ui.input(|i| i.pointer.press_origin().or_else(|| i.pointer.hover_pos())) {
            return pos_to_rc(pos);
        }
    }
    None
}
