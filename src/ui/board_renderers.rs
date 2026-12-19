use eframe::egui::{self, Align2, Color32, CursorIcon, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2};

use crate::games::checkers::{CheckersBoard, CheckersColor, CheckersMove, CheckersPiece};
use crate::games::chinese_checkers::{all_holes, hex_to_xy, is_north_home, is_south_home, CcBoard, CcMove, CcPlayer, Hex};
use crate::games::go::{GoBoard, Stone, GO_SIZE};
use crate::games::gomoku::{GomokuBoard, GomokuStatus, GomokuStone, GOMOKU_SIZE};
use crate::ui::theme::Palette;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardPointerAction<T> {
    None,
    Press(T),
    Release(Option<T>),
    Cancel,
}

// =============================================================================
// CHECKERS 8x8 RENDERER (Drag-and-Drop + Click-to-Move)
// =============================================================================
fn draw_checker_piece(painter: &egui::Painter, center: Pos2, rad: f32, piece: CheckersPiece) {
    let (fill, rim) = match piece.color {
        CheckersColor::Red => (Color32::from_rgb(200, 56, 52), Color32::from_rgb(122, 24, 24)),
        CheckersColor::Cream => (Color32::from_rgb(242, 232, 210), Color32::from_rgb(156, 138, 108)),
    };
    painter.circle_filled(center + Vec2::new(0.0, 3.0), rad, Color32::from_black_alpha(70));
    painter.circle(center, rad, fill, Stroke::new(2.5_f32, rim));
    painter.circle_stroke(center, rad * 0.72, Stroke::new(1.5_f32, Color32::from_white_alpha(90)));
    if piece.is_king {
        let gold = Color32::from_rgb(246, 202, 74);
        let pts = vec![
            center + Vec2::new(-rad * 0.42, rad * 0.22),
            center + Vec2::new(-rad * 0.46, -rad * 0.16),
            center + Vec2::new(-rad * 0.18, rad * 0.04),
            center + Vec2::new(0.0, -rad * 0.28),
            center + Vec2::new(rad * 0.18, rad * 0.04),
            center + Vec2::new(rad * 0.46, -rad * 0.16),
            center + Vec2::new(rad * 0.42, rad * 0.22),
        ];
        painter.add(Shape::convex_polygon(pts, gold, Stroke::new(1.2_f32, Color32::from_rgb(110, 74, 16))));
    }
}

pub fn render_checkers_board(
    ui: &mut egui::Ui,
    board: &CheckersBoard,
    selected: Option<(usize, usize)>,
    dragging: Option<(usize, usize)>,
    legal_moves: &[CheckersMove],
    hint_move: Option<&CheckersMove>,
    palette: Palette,
) -> BoardPointerAction<(usize, usize)> {
    let available = ui.available_size();
    let side = (available.x - 24.0).min(available.y - 24.0).clamp(280.0, 680.0);
    let (outer, response) = ui.allocate_exact_size(available, Sense::click_and_drag());
    let painter = ui.painter_at(outer);

    let board_rect = Rect::from_center_size(outer.center(), Vec2::splat(side));
    let frame = board_rect.expand(8.0);
    painter.rect_filled(frame.translate(Vec2::new(0.0, 3.0)), 8.0, Color32::from_black_alpha(70));
    painter.rect_filled(frame, 8.0, palette.board_frame);
    painter.rect_stroke(frame, 8.0, Stroke::new(1.5_f32, palette.border));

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
    let hover_rc = pointer_pos.and_then(pos_to_rc);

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
                    draw_checker_piece(&painter, rect.center(), sq * 0.37, piece);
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
                Color32::from_rgb(46, 204, 113)
            };
            painter.circle(center, sq * 0.17, col, Stroke::new(1.5_f32, Color32::BLACK));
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

    // Dragged piece floating smoothly under cursor.
    if let (Some((dr, dc)), Some(p)) = (dragging, pointer_pos) {
        if let Some(piece) = board.cells[dr][dc] {
            draw_checker_piece(&painter, p, sq * 0.37 * 1.12, piece);
        }
    }

    // Cursor feedback.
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
            .and_then(pos_to_rc);
        return BoardPointerAction::Release(rel);
    }
    if primary_pressed {
        if let Some(pos) = ui.input(|i| i.pointer.press_origin().or_else(|| i.pointer.hover_pos())) {
            if let Some(rc) = pos_to_rc(pos) {
                return BoardPointerAction::Press(rc);
            }
        }
    }
    BoardPointerAction::None
}

// =============================================================================
// CHINESE CHECKERS 121-HOLE STAR RENDERER (Drag-and-Drop + Click-to-Move)
// =============================================================================
fn draw_marble(painter: &egui::Painter, p: Pos2, mr: f32, owner: CcPlayer, selected: bool) {
    let (fill, highlight) = match owner {
        CcPlayer::South => (Color32::from_rgb(228, 88, 72), Color32::from_rgb(255, 188, 176)),
        CcPlayer::North => (Color32::from_rgb(36, 162, 152), Color32::from_rgb(162, 238, 228)),
    };
    painter.circle_filled(p + Vec2::new(0.0, 2.0), mr, Color32::from_black_alpha(75));
    painter.circle(p, mr, fill, Stroke::new(1.2_f32, Color32::from_black_alpha(120)));
    painter.circle_filled(p + Vec2::new(-mr * 0.28, -mr * 0.28), mr * 0.3, highlight);
    if selected {
        painter.circle_stroke(p, mr * 1.25, Stroke::new(3.0_f32, Color32::from_rgb(245, 212, 72)));
    }
}

pub fn render_chinese_checkers_board(
    ui: &mut egui::Ui,
    board: &CcBoard,
    selected: Option<Hex>,
    dragging: Option<Hex>,
    legal_from_sel: &[CcMove],
    hint_move: Option<&CcMove>,
    palette: Palette,
) -> BoardPointerAction<Hex> {
    let available = ui.available_size();
    let side = (available.x - 20.0).min(available.y - 20.0).clamp(300.0, 690.0);
    let (outer, response) = ui.allocate_exact_size(available, Sense::click_and_drag());
    let painter = ui.painter_at(outer);

    let center = outer.center();
    let scale = side / 27.5;

    let to_screen = |h: Hex| -> Pos2 {
        let (x, y) = hex_to_xy(h);
        Pos2::new(center.x + x * scale, center.y + y * scale)
    };

    // Draw warm wooden circular plaque behind the star.
    painter.circle_filled(center + Vec2::new(0.0, 4.0), side * 0.49, Color32::from_black_alpha(70));
    painter.circle(
        center,
        side * 0.48,
        palette.board_frame,
        Stroke::new(2.0_f32, palette.border),
    );
    painter.circle_filled(center, side * 0.455, palette.wood_board);

    let hole_r = (scale * 0.56).clamp(5.0, 14.0);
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
    let hover_hex = pointer_pos.and_then(pos_to_hex);

    // Draw hint jump chain first so marbles stay crisp on top.
    if let Some(hm) = hint_move {
        for pair in hm.path.windows(2) {
            let p0 = to_screen(pair[0]);
            let p1 = to_screen(pair[1]);
            painter.line_segment([p0, p1], Stroke::new(4.5_f32, Color32::from_rgba_unmultiplied(245, 196, 56, 220)));
        }
    }

    // Legal jump path previews from selected marble.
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
            Color32::from_rgb(132, 186, 178)
        } else if is_south_home(h) {
            Color32::from_rgb(218, 160, 146)
        } else {
            Color32::from_rgb(174, 138, 92)
        };
        painter.circle(p, hole_r, hole_tint, Stroke::new(1.0_f32, Color32::from_black_alpha(70)));

        // Highlight destination rings.
        if legal_from_sel.iter().any(|m| m.to() == h) {
            painter.circle_stroke(p, hole_r * 1.18, Stroke::new(3.0_f32, Color32::from_rgb(46, 204, 113)));
        }
        if hover_hex == Some(h) && dragging.is_some() {
            painter.circle_stroke(p, hole_r * 1.24, Stroke::new(2.5_f32, Color32::WHITE));
        }

        if dragging != Some(h) {
            if let Some(&owner) = board.marbles.get(&h) {
                draw_marble(&painter, p, hole_r * 0.98, owner, selected == Some(h));
            }
        }
    }

    // Dragged marble floating smoothly under cursor.
    if let (Some(dh), Some(p)) = (dragging, pointer_pos) {
        if let Some(&owner) = board.marbles.get(&dh) {
            draw_marble(&painter, p, hole_r * 0.98 * 1.12, owner, true);
        }
    }

    // Cursor feedback.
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
            .and_then(pos_to_hex);
        return BoardPointerAction::Release(rel);
    }
    if primary_pressed {
        if let Some(pos) = ui.input(|i| i.pointer.press_origin().or_else(|| i.pointer.hover_pos())) {
            if let Some(h) = pos_to_hex(pos) {
                return BoardPointerAction::Press(h);
            }
        }
    }
    BoardPointerAction::None
}

// =============================================================================
// GO 9x9 (IGO / WEIQI) RENDERER (Instant Press + Ghost Preview)
// =============================================================================
pub fn render_go_board(
    ui: &mut egui::Ui,
    board: &GoBoard,
    show_coach_overlays: bool,
    hint: Option<(usize, usize)>,
    palette: Palette,
) -> Option<(usize, usize)> {
    let available = ui.available_size();
    let side = (available.x - 24.0).min(available.y - 24.0).clamp(280.0, 660.0);
    let (outer, _response) = ui.allocate_exact_size(available, Sense::click_and_drag());
    let painter = ui.painter_at(outer);

    let board_rect = Rect::from_center_size(outer.center(), Vec2::splat(side));
    let frame = board_rect.expand(6.0);
    painter.rect_filled(frame.translate(Vec2::new(0.0, 3.0)), 8.0, Color32::from_black_alpha(70));
    painter.rect_filled(frame, 8.0, palette.wood_board);
    painter.rect_stroke(frame, 8.0, Stroke::new(2.0_f32, palette.board_frame));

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

    // Grid lines.
    let line_s = Stroke::new(1.3_f32, palette.wood_line);
    for i in 0..GO_SIZE {
        painter.line_segment([inter(i, 0), inter(i, GO_SIZE - 1)], line_s);
        painter.line_segment([inter(0, i), inter(GO_SIZE - 1, i)], line_s);
    }

    // Star points (hoshi).
    for &(r, c) in &[(2, 2), (2, 6), (6, 2), (6, 6), (4, 4)] {
        painter.circle_filled(inter(r, c), (step * 0.08).max(3.0), palette.wood_line);
    }

    // Atari warning set.
    let atari = if show_coach_overlays {
        board.atari_stones()
    } else {
        Vec::new()
    };

    // Draw stones.
    let stone_r = step * 0.44;
    for r in 0..GO_SIZE {
        for c in 0..GO_SIZE {
            let p = inter(r, c);
            if let Some(stone) = board.cells[r][c] {
                painter.circle_filled(p + Vec2::new(1.5, 2.5), stone_r, Color32::from_black_alpha(75));
                match stone {
                    Stone::Black => {
                        painter.circle(p, stone_r, Color32::from_rgb(28, 28, 32), Stroke::new(1.0_f32, Color32::BLACK));
                        painter.circle_filled(
                            p + Vec2::new(-stone_r * 0.25, -stone_r * 0.25),
                            stone_r * 0.25,
                            Color32::from_white_alpha(45),
                        );
                    }
                    Stone::White => {
                        painter.circle(
                            p,
                            stone_r,
                            Color32::from_rgb(246, 244, 238),
                            Stroke::new(1.2_f32, Color32::from_rgb(138, 134, 126)),
                        );
                    }
                }
                if board.last_move == Some((r, c)) {
                    let dot_c = if stone == Stone::Black {
                        Color32::from_rgb(242, 198, 72)
                    } else {
                        Color32::from_rgb(212, 64, 60)
                    };
                    painter.circle_stroke(p, stone_r * 0.36, Stroke::new(2.2_f32, dot_c));
                }
                if atari.contains(&(r, c)) {
                    painter.circle_stroke(p, stone_r * 1.04, Stroke::new(3.0_f32, Color32::from_rgb(245, 76, 56)));
                } else if show_coach_overlays {
                    let (_, libs) = board.group_and_liberties(r, c);
                    let badge_col = if stone == Stone::Black {
                        Color32::from_white_alpha(170)
                    } else {
                        Color32::from_black_alpha(160)
                    };
                    if board.last_move != Some((r, c)) {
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
    }

    // Hover ghost stone preview.
    if let Some((hr, hc)) = ui.input(|i| i.pointer.hover_pos()).and_then(pos_to_rc) {
        if board.cells[hr][hc].is_none() && board.ko_point != Some((hr, hc)) && !board.is_over() {
            let ghost_col = match board.turn {
                Stone::Black => Color32::from_rgba_unmultiplied(28, 28, 32, 120),
                Stone::White => Color32::from_rgba_unmultiplied(246, 244, 238, 150),
            };
            painter.circle_filled(inter(hr, hc), stone_r, ghost_col);
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
    }

    // Coach / Academy hint ring.
    if let Some((hr, hc)) = hint {
        painter.circle_stroke(inter(hr, hc), stone_r * 0.8, Stroke::new(3.5_f32, Color32::from_rgb(245, 196, 56)));
        painter.circle_filled(inter(hr, hc), stone_r * 0.25, Color32::from_rgb(46, 204, 113));
    }

    // Ko marker.
    if let Some((kr, kc)) = board.ko_point {
        let kp = inter(kr, kc);
        painter.rect_stroke(
            Rect::from_center_size(kp, Vec2::splat(stone_r * 0.8)),
            2.0,
            Stroke::new(2.0_f32, Color32::from_rgb(235, 77, 75)),
        );
    }

    if ui.input(|i| i.pointer.primary_pressed()) {
        if let Some(pos) = ui.input(|i| i.pointer.press_origin().or_else(|| i.pointer.hover_pos())) {
            return pos_to_rc(pos);
        }
    }
    None
}

// =============================================================================
// GOMOKU 15x15 RENDERER (Instant Press + Ghost Preview)
// =============================================================================
pub fn render_gomoku_board(
    ui: &mut egui::Ui,
    board: &GomokuBoard,
    show_coach_overlays: bool,
    hint: Option<(usize, usize)>,
    palette: Palette,
) -> Option<(usize, usize)> {
    let available = ui.available_size();
    let side = (available.x - 24.0).min(available.y - 24.0).clamp(300.0, 680.0);
    let (outer, _response) = ui.allocate_exact_size(available, Sense::click_and_drag());
    let painter = ui.painter_at(outer);

    let board_rect = Rect::from_center_size(outer.center(), Vec2::splat(side));
    let frame = board_rect.expand(6.0);
    painter.rect_filled(frame.translate(Vec2::new(0.0, 3.0)), 8.0, Color32::from_black_alpha(70));
    painter.rect_filled(frame, 8.0, palette.wood_board);
    painter.rect_stroke(frame, 8.0, Stroke::new(2.0_f32, palette.board_frame));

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

    // Standard 15x15 star points.
    for &(r, c) in &[(3, 3), (3, 11), (11, 3), (11, 11), (7, 7)] {
        painter.circle_filled(inter(r, c), (step * 0.11).max(2.5), palette.wood_line);
    }

    // Threat warnings from opponent.
    if show_coach_overlays && matches!(board.status(), GomokuStatus::Ongoing) {
        for (tr, tc) in board.threat_points(board.turn.opposite()) {
            painter.circle_stroke(
                inter(tr, tc),
                step * 0.36,
                Stroke::new(2.6_f32, Color32::from_rgba_unmultiplied(235, 72, 62, 210)),
            );
        }
    }

    // Stones.
    let stone_r = step * 0.44;
    for r in 0..GOMOKU_SIZE {
        for c in 0..GOMOKU_SIZE {
            let Some(stone) = board.cells[r][c] else {
                continue;
            };
            let p = inter(r, c);
            painter.circle_filled(p + Vec2::new(1.0, 2.0), stone_r, Color32::from_black_alpha(70));
            match stone {
                GomokuStone::Black => {
                    painter.circle(p, stone_r, Color32::from_rgb(26, 26, 30), Stroke::new(1.0_f32, Color32::BLACK));
                }
                GomokuStone::White => {
                    painter.circle(
                        p,
                        stone_r,
                        Color32::from_rgb(246, 244, 238),
                        Stroke::new(1.0_f32, Color32::from_rgb(138, 134, 126)),
                    );
                }
            }
            if board.last_move == Some((r, c)) {
                painter.circle_filled(p, stone_r * 0.25, Color32::from_rgb(245, 196, 56));
            }
        }
    }

    // Hover ghost stone preview.
    if matches!(board.status(), GomokuStatus::Ongoing) {
        if let Some((hr, hc)) = ui.input(|i| i.pointer.hover_pos()).and_then(pos_to_rc) {
            if board.cells[hr][hc].is_none() {
                let ghost_col = match board.turn {
                    GomokuStone::Black => Color32::from_rgba_unmultiplied(26, 26, 30, 120),
                    GomokuStone::White => Color32::from_rgba_unmultiplied(246, 244, 238, 150),
                };
                painter.circle_filled(inter(hr, hc), stone_r, ghost_col);
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
        }
    }

    // Highlight winning 5-in-a-row line.
    if let GomokuStatus::Won { line, .. } = board.status() {
        painter.line_segment(
            [inter(line[0].0, line[0].1), inter(line[4].0, line[4].1)],
            Stroke::new(5.0_f32, Color32::from_rgba_unmultiplied(46, 224, 130, 225)),
        );
    }

    // Coach / Academy hint ring.
    if let Some((hr, hc)) = hint {
        painter.circle_stroke(inter(hr, hc), step * 0.42, Stroke::new(3.2_f32, Color32::from_rgb(245, 196, 56)));
    }

    if ui.input(|i| i.pointer.primary_pressed()) {
        if let Some(pos) = ui.input(|i| i.pointer.press_origin().or_else(|| i.pointer.hover_pos())) {
            return pos_to_rc(pos);
        }
    }
    None
}
