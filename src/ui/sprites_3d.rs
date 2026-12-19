//! Pure-Rust 3D Signed-Distance-Field (SDF) raymarcher & studio sprite bakery.
//!
//! Generates crisp, anti-aliased 3D sculpted Staunton chess pieces, turned wooden
//! Checkers discs (with metallic gold crowns for Kings), glossy glass Chinese
//! Checkers marbles, and biconvex Go/Gomoku stones once on startup.

use std::thread;

use eframe::egui::{ColorImage, Context, TextureHandle, TextureOptions};

use crate::games::checkers::{CheckersColor, CheckersPiece};
use crate::games::chess::board::{Color, Piece, PieceKind};
use crate::games::chinese_checkers::CcPlayer;
use crate::games::go::Stone;

pub struct Sprites3D {
    pub chess: [[TextureHandle; 6]; 2], // [Color][PieceKind]
    pub checkers: [[TextureHandle; 2]; 2], // [color][is_king]
    pub cc_marbles: [TextureHandle; 2], // [South, North]
    pub stones: [TextureHandle; 2],     // [Black, White]
}

impl Sprites3D {
    /// Bakes all 3D textures in parallel and uploads them to egui's GPU texture atlas.
    pub fn bake(ctx: &Context) -> Self {
        let chess_size = 160usize;
        let checker_size = 112usize;
        let marble_size = 88usize;
        let stone_size = 88usize;

        let pieces = [
            PieceKind::Pawn,
            PieceKind::Rook,
            PieceKind::Knight,
            PieceKind::Bishop,
            PieceKind::Queen,
            PieceKind::King,
        ];

        // Bake 12 chess pieces + 4 checkers + 2 marbles + 2 stones in parallel.
        let (chess_rgba, checker_rgba, marble_rgba, stone_rgba) = thread::scope(|s| {
            let mut chess_handles = Vec::with_capacity(12);
            for color in [Color::White, Color::Black] {
                for &kind in &pieces {
                    chess_handles.push(s.spawn(move || {
                        render_chess_piece_rgba(Piece::new(color, kind), chess_size)
                    }));
                }
            }

            let mut checker_handles = Vec::with_capacity(4);
            for color in [CheckersColor::Red, CheckersColor::Cream] {
                for is_king in [false, true] {
                    checker_handles.push(s.spawn(move || {
                        render_checker_rgba(
                            CheckersPiece { color, is_king },
                            checker_size,
                        )
                    }));
                }
            }

            let m_south = s.spawn(|| render_marble_rgba(CcPlayer::South, marble_size));
            let m_north = s.spawn(|| render_marble_rgba(CcPlayer::North, marble_size));
            let st_black = s.spawn(|| render_stone_rgba(Stone::Black, stone_size));
            let st_white = s.spawn(|| render_stone_rgba(Stone::White, stone_size));

            let chess_out: Vec<Vec<u8>> = chess_handles.into_iter().map(|h| h.join().unwrap()).collect();
            let checker_out: Vec<Vec<u8>> = checker_handles.into_iter().map(|h| h.join().unwrap()).collect();
            (
                chess_out,
                checker_out,
                [m_south.join().unwrap(), m_north.join().unwrap()],
                [st_black.join().unwrap(), st_white.join().unwrap()],
            )
        });

        let opts = TextureOptions::LINEAR;
        let load = |name: String, rgba: &[u8], size: usize| -> TextureHandle {
            let img = ColorImage::from_rgba_unmultiplied([size, size], rgba);
            ctx.load_texture(name, img, opts)
        };

        let mut ci = chess_rgba.into_iter();
        let w_chess = [
            load("chess_wp".into(), &ci.next().unwrap(), chess_size),
            load("chess_wr".into(), &ci.next().unwrap(), chess_size),
            load("chess_wn".into(), &ci.next().unwrap(), chess_size),
            load("chess_wb".into(), &ci.next().unwrap(), chess_size),
            load("chess_wq".into(), &ci.next().unwrap(), chess_size),
            load("chess_wk".into(), &ci.next().unwrap(), chess_size),
        ];
        let b_chess = [
            load("chess_bp".into(), &ci.next().unwrap(), chess_size),
            load("chess_br".into(), &ci.next().unwrap(), chess_size),
            load("chess_bn".into(), &ci.next().unwrap(), chess_size),
            load("chess_bb".into(), &ci.next().unwrap(), chess_size),
            load("chess_bq".into(), &ci.next().unwrap(), chess_size),
            load("chess_bk".into(), &ci.next().unwrap(), chess_size),
        ];

        let mut ki = checker_rgba.into_iter();
        let checkers = [
            [
                load("chk_rm".into(), &ki.next().unwrap(), checker_size),
                load("chk_rk".into(), &ki.next().unwrap(), checker_size),
            ],
            [
                load("chk_cm".into(), &ki.next().unwrap(), checker_size),
                load("chk_ck".into(), &ki.next().unwrap(), checker_size),
            ],
        ];

        let cc_marbles = [
            load("cc_south".into(), &marble_rgba[0], marble_size),
            load("cc_north".into(), &marble_rgba[1], marble_size),
        ];
        let stones = [
            load("stone_b".into(), &stone_rgba[0], stone_size),
            load("stone_w".into(), &stone_rgba[1], stone_size),
        ];

        Self {
            chess: [w_chess, b_chess],
            checkers,
            cc_marbles,
            stones,
        }
    }

    pub fn chess_tex(&self, piece: Piece) -> &TextureHandle {
        let c = match piece.color {
            Color::White => 0,
            Color::Black => 1,
        };
        let k = match piece.kind {
            PieceKind::Pawn => 0,
            PieceKind::Rook => 1,
            PieceKind::Knight => 2,
            PieceKind::Bishop => 3,
            PieceKind::Queen => 4,
            PieceKind::King => 5,
        };
        &self.chess[c][k]
    }

    pub fn checker_tex(&self, piece: CheckersPiece) -> &TextureHandle {
        let c = match piece.color {
            CheckersColor::Red => 0,
            CheckersColor::Cream => 1,
        };
        let k = usize::from(piece.is_king);
        &self.checkers[c][k]
    }

    pub fn marble_tex(&self, player: CcPlayer) -> &TextureHandle {
        match player {
            CcPlayer::South => &self.cc_marbles[0],
            CcPlayer::North => &self.cc_marbles[1],
        }
    }

    pub fn stone_tex(&self, stone: Stone) -> &TextureHandle {
        match stone {
            Stone::Black => &self.stones[0],
            Stone::White => &self.stones[1],
        }
    }
}

// =============================================================================
// Minimal 3D Vector Math
// =============================================================================
#[derive(Clone, Copy)]
struct Vec3 {
    x: f32,
    y: f32,
    z: f32,
}

impl Vec3 {
    #[inline]
    const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    #[inline]
    fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    #[inline]
    fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    #[inline]
    fn scale(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }
    #[inline]
    fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    #[inline]
    fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    #[inline]
    fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    #[inline]
    fn norm(self) -> Self {
        let l = self.len();
        if l > 1e-6 {
            self.scale(1.0 / l)
        } else {
            Self::new(0.0, 1.0, 0.0)
        }
    }
    #[inline]
    fn lerp(self, o: Self, t: f32) -> Self {
        self.scale(1.0 - t).add(o.scale(t))
    }
    #[inline]
    fn clamp01(self) -> Self {
        Self::new(
            self.x.clamp(0.0, 1.0),
            self.y.clamp(0.0, 1.0),
            self.z.clamp(0.0, 1.0),
        )
    }
}

// =============================================================================
// SDF Primitives & Smooth CSG Operators
// =============================================================================
#[inline]
fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b * (1.0 - h) + a * h - k * h * (1.0 - h)
}

#[inline]
fn smax(a: f32, b: f32, k: f32) -> f32 {
    -smin(-a, -b, k)
}

#[inline]
fn sd_sphere(p: Vec3, c: Vec3, r: f32) -> f32 {
    p.sub(c).len() - r
}

#[inline]
fn sd_ellipsoid(p: Vec3, c: Vec3, r: Vec3) -> f32 {
    let q = p.sub(c);
    let k0 = Vec3::new(q.x / r.x, q.y / r.y, q.z / r.z).len();
    let k1 = Vec3::new(q.x / (r.x * r.x), q.y / (r.y * r.y), q.z / (r.z * r.z)).len();
    if k1 > 1e-6 {
        k0 * (k0 - 1.0) / k1
    } else {
        -r.x.min(r.y).min(r.z)
    }
}

#[inline]
fn sd_capped_cone(p: Vec3, y0: f32, y1: f32, r0: f32, r1: f32) -> f32 {
    let r = (p.x * p.x + p.z * p.z).sqrt();
    let h = y1 - y0;
    let cy = (y0 + y1) * 0.5;
    let py = p.y - cy;
    let k1x = r1;
    let k1y = h * 0.5;
    let k2x = r1 - r0;
    let k2y = h;
    let cax = r - r.min(if py < 0.0 { r0 } else { r1 });
    let cay = py.abs() - h * 0.5;
    let t = (((k1x - r) * k2x + (k1y - py) * k2y) / (k2x * k2x + k2y * k2y)).clamp(0.0, 1.0);
    let cbx = r - k1x + k2x * t;
    let cby = py - k1y + k2y * t;
    let s = if cbx < 0.0 && cay < 0.0 { -1.0 } else { 1.0 };
    s * ((cax * cax + cay * cay).min(cbx * cbx + cby * cby)).sqrt()
}

#[inline]
fn sd_torus(p: Vec3, y: f32, major: f32, minor: f32) -> f32 {
    let qx = (p.x * p.x + p.z * p.z).sqrt() - major;
    let qy = p.y - y;
    (qx * qx + qy * qy).sqrt() - minor
}

#[inline]
fn sd_capsule(p: Vec3, a: Vec3, b: Vec3, r: f32) -> f32 {
    let pa = p.sub(a);
    let ba = b.sub(a);
    let h = (pa.dot(ba) / ba.dot(ba).max(1e-6)).clamp(0.0, 1.0);
    pa.sub(ba.scale(h)).len() - r
}

#[inline]
fn sd_round_box(p: Vec3, c: Vec3, b: Vec3, r: f32) -> f32 {
    let q = p.sub(c);
    let qx = q.x.abs() - b.x;
    let qy = q.y.abs() - b.y;
    let qz = q.z.abs() - b.z;
    let out = Vec3::new(qx.max(0.0), qy.max(0.0), qz.max(0.0)).len();
    let inside = qx.max(qy).max(qz).min(0.0);
    out + inside - r
}

#[inline]
fn rot_y(p: Vec3, angle: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    Vec3::new(p.x * c + p.z * s, p.y, -p.x * s + p.z * c)
}

// =============================================================================
// Sculpted 3D Staunton Piece SDFs (base rests at y = 0.0)
// =============================================================================
fn sd_staunton_base(p: Vec3, radius_scale: f32, height_scale: f32) -> f32 {
    let r = radius_scale;
    let h = height_scale;
    let d1 = sd_capped_cone(p, 0.0, 0.09 * h, 0.44 * r, 0.42 * r);
    let d2 = sd_torus(p, 0.11 * h, 0.37 * r, 0.048 * h);
    let d3 = sd_capped_cone(p, 0.12 * h, 0.25 * h, 0.38 * r, 0.28 * r);
    let d4 = sd_torus(p, 0.26 * h, 0.25 * r, 0.032 * h);
    smin(smin(d1, d2, 0.03), smin(d3, d4, 0.03), 0.028)
}

fn sd_pawn(p: Vec3) -> f32 {
    let base = sd_staunton_base(p, 0.90, 0.92);
    let stem = sd_capped_cone(p, 0.20, 0.72, 0.24, 0.115);
    let collar = sd_torus(p, 0.72, 0.155, 0.042);
    let head = sd_sphere(p, Vec3::new(0.0, 0.93, 0.0), 0.22);
    smin(smin(base, stem, 0.045), smin(collar, head, 0.035), 0.035)
}

fn sd_rook(p: Vec3) -> f32 {
    let base = sd_staunton_base(p, 0.96, 1.0);
    let tower = sd_capped_cone(p, 0.22, 0.92, 0.27, 0.205);
    let gallery = sd_torus(p, 0.93, 0.23, 0.042);
    let head_outer = sd_capped_cone(p, 0.93, 1.24, 0.25, 0.295);
    // Hollow top well for true 3D depth.
    let well = sd_capped_cone(p, 1.08, 1.32, 0.175, 0.195);
    let mut turret = smax(head_outer, -well, 0.015);
    // Carve 6 battlements around the turret rim.
    let angle = p.z.atan2(p.x);
    let notch = (angle * 6.0).cos();
    let notch_cut = (notch - 0.18) * 0.22;
    let in_rim_y = 1.13 - p.y;
    let cut = smax(notch_cut, in_rim_y, 0.015);
    turret = smax(turret, -cut, 0.012);
    smin(smin(base, tower, 0.04), smin(gallery, turret, 0.025), 0.03)
}

fn sd_bishop(p: Vec3) -> f32 {
    let base = sd_staunton_base(p, 0.96, 1.02);
    let stem = sd_capped_cone(p, 0.22, 0.88, 0.24, 0.12);
    let collar1 = sd_torus(p, 0.82, 0.18, 0.042);
    let collar2 = sd_torus(p, 0.89, 0.155, 0.032);
    let mitre = sd_ellipsoid(p, Vec3::new(0.0, 1.16, 0.0), Vec3::new(0.21, 0.30, 0.21));
    // Signature diagonal bishop slit carved cleanly in 3D.
    let q = Vec3::new(p.x - 0.13, p.y - 1.22, p.z);
    let slit_rot = Vec3::new(q.x * 0.72 + q.y * 0.69, -q.x * 0.69 + q.y * 0.72, q.z);
    let slit = sd_round_box(slit_rot, Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.20, 0.024, 0.28), 0.008);
    let mitre_cut = smax(mitre, -slit, 0.012);
    let finial = sd_sphere(p, Vec3::new(0.0, 1.49, 0.0), 0.068);
    smin(
        smin(base, stem, 0.04),
        smin(smin(collar1, collar2, 0.02), smin(mitre_cut, finial, 0.018), 0.025),
        0.03,
    )
}

fn sd_knight(p_in: Vec3) -> f32 {
    let base = sd_staunton_base(p_in, 0.98, 1.0);
    // Angle horse bust slightly toward the camera for dramatic 3D readability.
    let p = rot_y(p_in, -0.42);
    // Muscular S-curved neck & chest.
    let chest = sd_ellipsoid(p, Vec3::new(0.02, 0.50, 0.0), Vec3::new(0.26, 0.30, 0.20));
    let neck = sd_capsule(
        p,
        Vec3::new(0.06, 0.42, 0.0),
        Vec3::new(-0.02, 1.05, 0.0),
        0.195,
    );
    let mane = sd_capsule(
        p,
        Vec3::new(0.16, 0.38, 0.0),
        Vec3::new(0.09, 1.18, 0.0),
        0.095,
    );
    // Head & tapered muzzle reaching to the left.
    let skull = sd_ellipsoid(p, Vec3::new(-0.05, 1.12, 0.0), Vec3::new(0.20, 0.17, 0.155));
    let muzzle = sd_capsule(
        p,
        Vec3::new(-0.08, 1.11, 0.0),
        Vec3::new(-0.37, 0.94, 0.0),
        0.105,
    );
    let jaw = sd_ellipsoid(p, Vec3::new(-0.22, 0.98, 0.0), Vec3::new(0.15, 0.085, 0.10));
    // Two pointed ears.
    let ear_l = sd_capsule(
        p,
        Vec3::new(0.02, 1.23, 0.095),
        Vec3::new(0.06, 1.42, 0.105),
        0.042,
    );
    let ear_r = sd_capsule(
        p,
        Vec3::new(0.02, 1.23, -0.095),
        Vec3::new(0.06, 1.42, -0.105),
        0.042,
    );
    let head = smin(
        smin(skull, muzzle, 0.065),
        smin(jaw, smin(ear_l, ear_r, 0.02), 0.04),
        0.04,
    );
    let bust = smin(smin(chest, neck, 0.08), smin(mane, head, 0.06), 0.065);
    smin(base, bust, 0.045)
}

fn sd_queen(p: Vec3) -> f32 {
    let base = sd_staunton_base(p, 1.0, 1.06);
    let stem = sd_capped_cone(p, 0.24, 1.06, 0.255, 0.125);
    let collar1 = sd_torus(p, 1.00, 0.21, 0.042);
    let collar2 = sd_torus(p, 1.09, 0.18, 0.032);
    let coronet = sd_capped_cone(p, 1.10, 1.40, 0.155, 0.285);
    let dome = sd_ellipsoid(p, Vec3::new(0.0, 1.42, 0.0), Vec3::new(0.22, 0.15, 0.22));
    let orb = sd_sphere(p, Vec3::new(0.0, 1.61, 0.0), 0.072);
    // 8 royal pearls encircling the crown rim.
    let mut pearls = 10.0_f32;
    for i in 0..8 {
        let a = (i as f32) * std::f32::consts::TAU / 8.0;
        let c = Vec3::new(a.cos() * 0.265, 1.44, a.sin() * 0.265);
        pearls = pearls.min(sd_sphere(p, c, 0.056));
    }
    let body = smin(smin(base, stem, 0.04), smin(collar1, collar2, 0.025), 0.035);
    let crown = smin(smin(coronet, dome, 0.03), smin(pearls, orb, 0.015), 0.025);
    smin(body, crown, 0.025)
}

fn sd_king(p: Vec3) -> f32 {
    let base = sd_staunton_base(p, 1.04, 1.10);
    let stem = sd_capped_cone(p, 0.25, 1.14, 0.265, 0.135);
    let collar1 = sd_torus(p, 1.08, 0.225, 0.045);
    let collar2 = sd_torus(p, 1.17, 0.19, 0.034);
    let crown = sd_capped_cone(p, 1.18, 1.50, 0.17, 0.285);
    let rim = sd_torus(p, 1.50, 0.26, 0.042);
    let cap = sd_ellipsoid(p, Vec3::new(0.0, 1.52, 0.0), Vec3::new(0.24, 0.13, 0.24));
    // Bold royal cross on top.
    let cross_v = sd_round_box(p, Vec3::new(0.0, 1.76, 0.0), Vec3::new(0.042, 0.16, 0.042), 0.012);
    let cross_h = sd_round_box(p, Vec3::new(0.0, 1.80, 0.0), Vec3::new(0.145, 0.042, 0.042), 0.012);
    let cross = smin(cross_v, cross_h, 0.015);
    let body = smin(smin(base, stem, 0.04), smin(collar1, collar2, 0.025), 0.035);
    let top = smin(smin(crown, rim, 0.025), smin(cap, cross, 0.018), 0.025);
    smin(body, top, 0.025)
}

fn scene_sdf(kind: PieceKind, p: Vec3) -> f32 {
    match kind {
        PieceKind::Pawn => sd_pawn(p),
        PieceKind::Rook => sd_rook(p),
        PieceKind::Knight => sd_knight(p),
        PieceKind::Bishop => sd_bishop(p),
        PieceKind::Queen => sd_queen(p),
        PieceKind::King => sd_king(p),
    }
}

fn calc_normal(kind: PieceKind, p: Vec3) -> Vec3 {
    let e = 0.0022;
    let dx = scene_sdf(kind, Vec3::new(p.x + e, p.y, p.z))
        - scene_sdf(kind, Vec3::new(p.x - e, p.y, p.z));
    let dy = scene_sdf(kind, Vec3::new(p.x, p.y + e, p.z))
        - scene_sdf(kind, Vec3::new(p.x, p.y - e, p.z));
    let dz = scene_sdf(kind, Vec3::new(p.x, p.y, p.z + e))
        - scene_sdf(kind, Vec3::new(p.x, p.y, p.z - e));
    Vec3::new(dx, dy, dz).norm()
}

fn calc_ao(kind: PieceKind, p: Vec3, n: Vec3) -> f32 {
    let mut occ = 0.0_f32;
    let mut sca = 1.0_f32;
    for i in 1..=4 {
        let h = 0.025 + 0.055 * i as f32;
        let d = scene_sdf(kind, p.add(n.scale(h)));
        occ += (h - d) * sca;
        sca *= 0.68;
    }
    (1.0 - 1.9 * occ).clamp(0.28, 1.0)
}

fn soft_shadow(kind: PieceKind, ro: Vec3, rd: Vec3) -> f32 {
    let mut res = 1.0_f32;
    let mut t = 0.03_f32;
    for _ in 0..22 {
        let h = scene_sdf(kind, ro.add(rd.scale(t)));
        if h < 0.002 {
            return 0.25;
        }
        res = res.min(7.0 * h / t);
        t += h.clamp(0.025, 0.25);
        if t > 3.2 {
            break;
        }
    }
    res.clamp(0.25, 1.0)
}

/// Renders one sculpted 3D Staunton piece to a straight-alpha RGBA image buffer (`size × size`).
pub fn render_chess_piece_rgba(piece: Piece, size: usize) -> Vec<u8> {
    let mut buf = vec![0u8; size * size * 4];
    let cam_pos = Vec3::new(0.0, 1.48, 3.55);
    let target = Vec3::new(0.0, 0.88, 0.0);
    let fwd = target.sub(cam_pos).norm();
    let right = fwd.cross(Vec3::new(0.0, 1.0, 0.0)).norm();
    let up = right.cross(fwd).norm();
    let focal = 2.95_f32;

    let key_dir = Vec3::new(-0.58, 0.78, 0.56).norm();
    let fill_dir = Vec3::new(0.75, 0.35, 0.45).norm();
    let rim_dir = Vec3::new(0.25, 0.52, -0.82).norm();

    let (base_albedo, spec_col, spec_pow, spec_str, rim_col, rim_str) = match piece.color {
        Color::White => (
            Vec3::new(0.95, 0.91, 0.83),  // Warm polished ivory
            Vec3::new(1.00, 0.98, 0.94),
            44.0_f32,
            0.52_f32,
            Vec3::new(1.00, 0.94, 0.82),
            0.30_f32,
        ),
        Color::Black => (
            Vec3::new(0.11, 0.125, 0.16), // Lacquered obsidian ebony
            Vec3::new(0.84, 0.89, 0.98),
            62.0_f32,
            0.78_f32,
            Vec3::new(0.56, 0.68, 0.92),  // Crisp silver-blue Fresnel rim
            0.68_f32,
        ),
    };

    // 2×2 supersampling for silky smooth edges.
    let sub: [(f32, f32); 4] = [(-0.25, -0.25), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)];
    let inv_s = 1.0 / size as f32;

    for y in 0..size {
        for x in 0..size {
            let mut acc_r = 0.0_f32;
            let mut acc_g = 0.0_f32;
            let mut acc_b = 0.0_f32;
            let mut acc_a = 0.0_f32;

            for &(ox, oy) in &sub {
                let u = ((x as f32 + 0.5 + ox) * inv_s) * 2.0 - 1.0;
                let v = 1.0 - ((y as f32 + 0.5 + oy) * inv_s) * 2.0;
                let rd = right.scale(u).add(up.scale(v)).add(fwd.scale(focal)).norm();

                // Sphere-trace SDF.
                let mut t = 0.8_f32;
                let mut hit = false;
                for _ in 0..56 {
                    let p = cam_pos.add(rd.scale(t));
                    let d = scene_sdf(piece.kind, p);
                    if d < 0.0022 {
                        hit = true;
                        break;
                    }
                    t += d;
                    if t > 6.5 {
                        break;
                    }
                }

                if hit {
                    let p = cam_pos.add(rd.scale(t));
                    let n = calc_normal(piece.kind, p);
                    let view = rd.scale(-1.0);
                    let ao = calc_ao(piece.kind, p, n);

                    let diff_key = n.dot(key_dir).max(0.0);
                    let sh = if diff_key > 0.01 {
                        soft_shadow(piece.kind, p.add(n.scale(0.008)), key_dir)
                    } else {
                        1.0
                    };
                    let diff_fill = n.dot(fill_dir).max(0.0);
                    let bounce = (-n.y).max(0.0) * 0.22;

                    // Subtle studio key Blinn-Phong highlight.
                    let half_key = key_dir.add(view).norm();
                    let spec_key = n.dot(half_key).max(0.0).powf(spec_pow) * spec_str * sh;

                    // Secondary soft rim specular.
                    let half_rim = rim_dir.add(view).norm();
                    let spec_rim = n.dot(half_rim).max(0.0).powf(24.0) * 0.28;

                    // Fresnel rim glow keeps dark pieces unmistakably separated on dark squares.
                    let fresnel = (1.0 - n.dot(view).max(0.0)).powf(3.0);

                    // Subtle marble/lathe height tint.
                    let height_grad = (p.y / 1.85).clamp(0.0, 1.0);
                    let albedo = base_albedo.scale(0.92 + 0.14 * height_grad);

                    let ambient = Vec3::new(0.28, 0.27, 0.29).scale(ao);
                    let light = ambient
                        .add(Vec3::new(1.00, 0.96, 0.90).scale(diff_key * 0.92 * sh))
                        .add(Vec3::new(0.68, 0.78, 0.94).scale(diff_fill * 0.34))
                        .add(Vec3::new(0.88, 0.76, 0.62).scale(bounce));

                    let col = Vec3::new(
                        albedo.x * light.x,
                        albedo.y * light.y,
                        albedo.z * light.z,
                    )
                    .add(spec_col.scale(spec_key))
                    .add(rim_col.scale(fresnel * rim_str + spec_rim * 0.5))
                    .clamp01();

                    acc_r += col.x;
                    acc_g += col.y;
                    acc_b += col.z;
                    acc_a += 1.0;
                } else if rd.y < -0.01 {
                    // Soft grounded elliptical contact shadow on the board plane (y = 0).
                    let tp = -cam_pos.y / rd.y;
                    if tp > 0.0 && tp < 8.0 {
                        let gp = cam_pos.add(rd.scale(tp));
                        // Slight shadow offset away from key light.
                        let sx = (gp.x - 0.14) / 0.56;
                        let sz = (gp.z + 0.09) / 0.50;
                        let dist2 = sx * sx + sz * sz;
                        if dist2 < 1.0 {
                            let alpha = (1.0 - dist2).powf(1.8) * 0.48;
                            acc_r += 0.02 * alpha;
                            acc_g += 0.015 * alpha;
                            acc_b += 0.01 * alpha;
                            acc_a += alpha;
                        }
                    }
                }
            }

            let idx = (y * size + x) * 4;
            if acc_a > 1e-4 {
                // Convert premultiplied accumulator back to straight RGBA with gamma polish.
                let r = (acc_r / acc_a).clamp(0.0, 1.0).powf(1.0 / 1.08);
                let g = (acc_g / acc_a).clamp(0.0, 1.0).powf(1.0 / 1.08);
                let b = (acc_b / acc_a).clamp(0.0, 1.0).powf(1.0 / 1.08);
                let a = (acc_a * 0.25).clamp(0.0, 1.0);
                buf[idx] = (r * 255.0) as u8;
                buf[idx + 1] = (g * 255.0) as u8;
                buf[idx + 2] = (b * 255.0) as u8;
                buf[idx + 3] = (a * 255.0) as u8;
            }
        }
    }
    buf
}

// =============================================================================
// 3D Checkers Disc (beveled lathe wood + optional metallic-gold crown)
// =============================================================================
pub fn render_checker_rgba(piece: CheckersPiece, size: usize) -> Vec<u8> {
    let mut buf = vec![0u8; size * size * 4];
    let inv_s = 1.0 / size as f32;
    let light = Vec3::new(-0.48, -0.56, 0.72).norm();

    let (base, rim_col) = match piece.color {
        CheckersColor::Red => (
            Vec3::new(0.80, 0.19, 0.18),
            Vec3::new(0.50, 0.09, 0.09),
        ),
        CheckersColor::Cream => (
            Vec3::new(0.94, 0.89, 0.78),
            Vec3::new(0.68, 0.60, 0.46),
        ),
    };

    for y in 0..size {
        for x in 0..size {
            let nx = ((x as f32 + 0.5) * inv_s) * 2.0 - 1.0;
            let ny = ((y as f32 + 0.5) * inv_s) * 2.0 - 1.0;
            let r = (nx * nx + ny * ny).sqrt();
            let idx = (y * size + x) * 4;

            // Ground shadow shifted slightly down.
            let sr = (nx * nx + (ny - 0.10) * (ny - 0.10)).sqrt();
            if r > 0.84 {
                if sr < 0.94 {
                    let sa = ((0.94 - sr) / 0.14).clamp(0.0, 1.0).powf(1.6) * 0.45;
                    buf[idx] = 10;
                    buf[idx + 1] = 8;
                    buf[idx + 2] = 6;
                    buf[idx + 3] = (sa * 255.0) as u8;
                }
                continue;
            }

            // Anti-aliased outer edge.
            let edge_aa = ((0.84 - r) * size as f32 * 0.5).clamp(0.0, 1.0);
            let nz = (1.0 - (r / 0.86).powi(2)).max(0.04).sqrt();
            // Concentric turned-wood lathe grooves.
            let groove = ((r * 34.0).sin() * 0.08) * if r < 0.72 { 1.0 } else { 0.0 };
            let n = Vec3::new(nx * 0.72 + groove * nx, ny * 0.72 + groove * ny, nz).norm();
            let diff = n.dot(light).max(0.0);
            let half = light.add(Vec3::new(0.0, 0.0, 1.0)).norm();
            let spec = n.dot(half).max(0.0).powf(36.0) * 0.55;
            let col_base = base.lerp(rim_col, ((r - 0.62) / 0.22).clamp(0.0, 1.0));
            let mut col = col_base.scale(0.38 + 0.72 * diff).add(Vec3::new(1.0, 0.97, 0.92).scale(spec));

            // Embossed golden crown emblem for Kings.
            if piece.is_king && r < 0.50 {
                let cx = nx / 0.44;
                let cy = ny / 0.44;
                let in_band = cy > 0.18 && cy < 0.46 && cx.abs() < 0.72;
                let in_body = (-0.05..=0.24).contains(&cy) && cx.abs() < 0.68;
                let sp_l = (cx + 0.52).abs() < (0.24 - (cy + 0.05) * 0.35).max(0.0) && cy > -0.45 && cy < 0.05;
                let sp_m = cx.abs() < (0.26 - (cy + 0.05) * 0.35).max(0.0) && cy > -0.58 && cy < 0.05;
                let sp_r = (cx - 0.52).abs() < (0.24 - (cy + 0.05) * 0.35).max(0.0) && cy > -0.45 && cy < 0.05;
                if in_band || in_body || sp_l || sp_m || sp_r {
                    let gold = Vec3::new(0.98, 0.79, 0.26);
                    let shine = ((cx - cy) * 0.8).clamp(-0.2, 0.35);
                    col = gold.scale(0.88 + shine).add(Vec3::new(0.22, 0.18, 0.05));
                }
            }

            let col = col.clamp01();
            buf[idx] = (col.x * 255.0) as u8;
            buf[idx + 1] = (col.y * 255.0) as u8;
            buf[idx + 2] = (col.z * 255.0) as u8;
            buf[idx + 3] = (edge_aa * 255.0) as u8;
        }
    }
    buf
}

// =============================================================================
// 3D Glossy Glass Marble (Chinese Checkers)
// =============================================================================
pub fn render_marble_rgba(player: CcPlayer, size: usize) -> Vec<u8> {
    let mut buf = vec![0u8; size * size * 4];
    let inv_s = 1.0 / size as f32;
    let light = Vec3::new(-0.5, -0.55, 0.68).norm();

    let (core, deep, caustic) = match player {
        CcPlayer::South => (
            Vec3::new(0.94, 0.32, 0.26),
            Vec3::new(0.48, 0.08, 0.08),
            Vec3::new(1.00, 0.62, 0.44),
        ),
        CcPlayer::North => (
            Vec3::new(0.14, 0.72, 0.68),
            Vec3::new(0.05, 0.28, 0.30),
            Vec3::new(0.56, 0.98, 0.92),
        ),
    };

    for y in 0..size {
        for x in 0..size {
            let nx = ((x as f32 + 0.5) * inv_s) * 2.0 - 1.0;
            let ny = ((y as f32 + 0.5) * inv_s) * 2.0 - 1.0;
            let r = (nx * nx + ny * ny).sqrt();
            let idx = (y * size + x) * 4;

            if r > 0.86 {
                let sr = (nx * nx + (ny - 0.12) * (ny - 0.12)).sqrt();
                if sr < 0.92 {
                    let sa = ((0.92 - sr) / 0.18).clamp(0.0, 1.0).powf(1.5) * 0.42;
                    buf[idx] = 8;
                    buf[idx + 1] = 8;
                    buf[idx + 2] = 8;
                    buf[idx + 3] = (sa * 255.0) as u8;
                }
                continue;
            }

            let aa = ((0.86 - r) * size as f32 * 0.5).clamp(0.0, 1.0);
            let u = nx / 0.86;
            let v = ny / 0.86;
            let nz = (1.0 - (u * u + v * v)).max(0.0).sqrt();
            let n = Vec3::new(u, v, nz).norm();
            let diff = n.dot(light).max(0.0);
            let half = light.add(Vec3::new(0.0, 0.0, 1.0)).norm();
            let spec = n.dot(half).max(0.0).powf(72.0) * 1.15;
            let fresnel = (1.0 - nz).powf(2.6);
            // Inner bottom glass caustic glow.
            let c_glow = ((v - 0.25) * 1.6).clamp(0.0, 1.0) * (1.0 - u.abs()).max(0.0) * 0.42;

            let col = deep
                .lerp(core, 0.35 + 0.65 * diff)
                .add(caustic.scale(c_glow))
                .add(Vec3::new(0.85, 0.92, 1.0).scale(fresnel * 0.25))
                .add(Vec3::new(1.0, 1.0, 1.0).scale(spec))
                .clamp01();
            buf[idx] = (col.x * 255.0) as u8;
            buf[idx + 1] = (col.y * 255.0) as u8;
            buf[idx + 2] = (col.z * 255.0) as u8;
            buf[idx + 3] = (aa * 255.0) as u8;
        }
    }
    buf
}

// =============================================================================
// 3D Biconvex Go / Gomoku Stone (Yunzi Slate & Clam Shell)
// =============================================================================
pub fn render_stone_rgba(stone: Stone, size: usize) -> Vec<u8> {
    let mut buf = vec![0u8; size * size * 4];
    let inv_s = 1.0 / size as f32;
    let light = Vec3::new(-0.52, -0.58, 0.64).norm();

    let (base, spec_pow, spec_str) = match stone {
        Stone::Black => (Vec3::new(0.11, 0.115, 0.13), 42.0_f32, 0.62_f32),
        Stone::White => (Vec3::new(0.95, 0.93, 0.89), 30.0_f32, 0.45_f32),
    };

    for y in 0..size {
        for x in 0..size {
            let nx = ((x as f32 + 0.5) * inv_s) * 2.0 - 1.0;
            let ny = ((y as f32 + 0.5) * inv_s) * 2.0 - 1.0;
            let r = (nx * nx + ny * ny).sqrt();
            let idx = (y * size + x) * 4;

            if r > 0.88 {
                let sr = (nx * nx + (ny - 0.10) * (ny - 0.10)).sqrt();
                if sr < 0.95 {
                    let sa = ((0.95 - sr) / 0.16).clamp(0.0, 1.0).powf(1.5) * 0.44;
                    buf[idx] = 8;
                    buf[idx + 1] = 6;
                    buf[idx + 2] = 4;
                    buf[idx + 3] = (sa * 255.0) as u8;
                }
                continue;
            }

            let aa = ((0.88 - r) * size as f32 * 0.5).clamp(0.0, 1.0);
            let u = nx / 0.88;
            let v = ny / 0.88;
            let nz = (1.0 - (u * u + v * v)).max(0.0).sqrt();
            // Slightly flattened biconvex profile like real Go stones.
            let n = Vec3::new(u * 0.82, v * 0.82, nz).norm();
            let diff = n.dot(light).max(0.0);
            let half = light.add(Vec3::new(0.0, 0.0, 1.0)).norm();
            let spec = n.dot(half).max(0.0).powf(spec_pow) * spec_str;
            // Subtle organic clam-shell grain on white stones.
            let grain = if stone == Stone::White {
                ((v * 26.0 + (u * 5.0).sin() * 0.8).sin() * 0.018).clamp(-0.02, 0.02)
            } else {
                0.0
            };

            let col = base
                .scale(0.56 + 0.52 * diff + grain)
                .add(Vec3::new(1.0, 0.99, 0.96).scale(spec))
                .clamp01();
            buf[idx] = (col.x * 255.0) as u8;
            buf[idx + 1] = (col.y * 255.0) as u8;
            buf[idx + 2] = (col.z * 255.0) as u8;
            buf[idx + 3] = (aa * 255.0) as u8;
        }
    }
    buf
}
