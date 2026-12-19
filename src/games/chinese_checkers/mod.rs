use std::collections::{HashMap, HashSet, VecDeque};

use crate::games::Difficulty;
use crate::i18n::LocalizedText;
use crate::ltext;

/// Axial hex coordinate (q, r) with implicit s = -q - r.
pub type Hex = (i8, i8);

const HEX_DIRS: [Hex; 6] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, -1), (-1, 1)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CcPlayer {
    South, // Human player (Coral) — starts at bottom (r >= 5), goal is North (r <= -5)
    North, // AI opponent (Teal)   — starts at top (r <= -5), goal is South (r >= 5)
}

impl CcPlayer {
    pub fn opposite(self) -> Self {
        match self {
            CcPlayer::South => CcPlayer::North,
            CcPlayer::North => CcPlayer::South,
        }
    }
}

#[derive(Clone, Debug)]
pub struct CcMove {
    pub path: Vec<Hex>, // length 2 for step, length >= 2 for jump chain
}

impl CcMove {
    pub fn from(&self) -> Hex {
        self.path[0]
    }
    pub fn to(&self) -> Hex {
        *self.path.last().unwrap()
    }
    pub fn is_jump(&self) -> bool {
        if self.path.len() > 2 {
            return true;
        }
        let (q1, r1) = self.path[0];
        let (q2, r2) = self.path[1];
        (q1 - q2).abs().max((r1 - r2).abs()) > 1
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CcStatus {
    Ongoing,
    Won(CcPlayer),
}

/// Checks whether an axial hex coordinate lies on the 121-hole Chinese Checkers star.
pub fn is_valid_hole(q: i8, r: i8) -> bool {
    let s = -q - r;
    let in_q = q.abs() <= 4;
    let in_r = r.abs() <= 4;
    let in_s = s.abs() <= 4;
    let count = in_q as u8 + in_r as u8 + in_s as u8;
    // Center hexagon has all 3 <= 4; each of the 6 star points has exactly 2 <= 4 and the 3rd in 5..=8.
    (count >= 2) && q.abs() <= 8 && r.abs() <= 8 && s.abs() <= 8
}

pub fn all_holes() -> Vec<Hex> {
    let mut holes = Vec::with_capacity(121);
    for r in -8..=8 {
        for q in -8..=8 {
            if is_valid_hole(q, r) {
                holes.push((q, r));
            }
        }
    }
    holes
}

/// True if `(q, r)` is inside the North home triangle (South player's goal).
pub fn is_north_home(h: Hex) -> bool {
    is_valid_hole(h.0, h.1) && h.1 <= -5
}

/// True if `(q, r)` is inside the South home triangle (North player's goal).
pub fn is_south_home(h: Hex) -> bool {
    is_valid_hole(h.0, h.1) && h.1 >= 5
}

/// Convert axial hex coordinates to normalized 2D screen coordinates (origin at center).
pub fn hex_to_xy(h: Hex) -> (f32, f32) {
    let q = h.0 as f32;
    let r = h.1 as f32;
    let x = 3.0_f32.sqrt() * (q + r * 0.5);
    let y = 1.5 * r;
    (x, y)
}

#[derive(Clone, Debug)]
pub struct CcBoard {
    pub marbles: HashMap<Hex, CcPlayer>,
    pub turn: CcPlayer,
}

impl Default for CcBoard {
    fn default() -> Self {
        Self::new()
    }
}

impl CcBoard {
    pub fn new() -> Self {
        let mut marbles = HashMap::new();
        for h in all_holes() {
            if is_south_home(h) {
                marbles.insert(h, CcPlayer::South);
            } else if is_north_home(h) {
                marbles.insert(h, CcPlayer::North);
            }
        }
        Self {
            marbles,
            turn: CcPlayer::South,
        }
    }

    pub fn empty(turn: CcPlayer) -> Self {
        Self {
            marbles: HashMap::new(),
            turn,
        }
    }

    /// Generates all legal moves (1-step adjacent + full BFS multi-hop jump chains) for a marble.
    pub fn legal_moves_from(&self, from: Hex) -> Vec<CcMove> {
        let Some(&owner) = self.marbles.get(&from) else {
            return Vec::new();
        };
        if owner != self.turn {
            return Vec::new();
        }
        let mut result = Vec::new();

        // 1. Adjacent steps.
        for &(dq, dr) in &HEX_DIRS {
            let next = (from.0 + dq, from.1 + dr);
            if is_valid_hole(next.0, next.1) && !self.marbles.contains_key(&next) {
                result.push(CcMove {
                    path: vec![from, next],
                });
            }
        }

        // 2. BFS multi-hop chain jumps over ANY marble (own or opponent).
        let mut visited: HashSet<Hex> = HashSet::new();
        visited.insert(from);
        let mut queue: VecDeque<Vec<Hex>> = VecDeque::new();
        queue.push_back(vec![from]);

        while let Some(path) = queue.pop_front() {
            let cur = *path.last().unwrap();
            for &(dq, dr) in &HEX_DIRS {
                let over = (cur.0 + dq, cur.1 + dr);
                let land = (cur.0 + dq * 2, cur.1 + dr * 2);
                if !is_valid_hole(land.0, land.1) {
                    continue;
                }
                if self.marbles.contains_key(&over)
                    && !self.marbles.contains_key(&land)
                    && !visited.contains(&land)
                {
                    visited.insert(land);
                    let mut new_path = path.clone();
                    new_path.push(land);
                    result.push(CcMove {
                        path: new_path.clone(),
                    });
                    queue.push_back(new_path);
                }
            }
        }

        result
    }

    pub fn legal_moves(&self) -> Vec<CcMove> {
        let mut moves = Vec::new();
        for (&h, &p) in &self.marbles {
            if p == self.turn {
                moves.extend(self.legal_moves_from(h));
            }
        }
        moves
    }

    pub fn apply_move(&self, mv: &CcMove) -> Self {
        let mut next = self.clone();
        if let Some(p) = next.marbles.remove(&mv.from()) {
            next.marbles.insert(mv.to(), p);
        }
        next.turn = self.turn.opposite();
        next
    }

    pub fn status(&self) -> CcStatus {
        let south_in_goal = self
            .marbles
            .iter()
            .filter(|(h, p)| **p == CcPlayer::South && is_north_home(**h))
            .count();
        if south_in_goal == 10 {
            return CcStatus::Won(CcPlayer::South);
        }
        let north_in_goal = self
            .marbles
            .iter()
            .filter(|(h, p)| **p == CcPlayer::North && is_south_home(**h))
            .count();
        if north_in_goal == 10 {
            return CcStatus::Won(CcPlayer::North);
        }
        CcStatus::Ongoing
    }

    pub fn progress_count(&self, player: CcPlayer) -> usize {
        self.marbles
            .iter()
            .filter(|(h, p)| {
                **p == player
                    && match player {
                        CcPlayer::South => is_north_home(**h),
                        CcPlayer::North => is_south_home(**h),
                    }
            })
            .count()
    }

    fn marble_score(player: CcPlayer, h: Hex) -> f32 {
        let (x, _y) = hex_to_xy(h);
        // Goal row distance: smaller is better.
        let dist_to_goal = match player {
            CcPlayer::South => (h.1 + 8) as f32, // r=-8 is tip of North triangle
            CcPlayer::North => (8 - h.1) as f32, // r=8 is tip of South triangle
        };
        // Slight penalty for drifting far off the vertical centerline.
        dist_to_goal * 10.0 + x.abs() * 0.6
    }

    pub fn choose_ai_move(&self, difficulty: Difficulty) -> Option<CcMove> {
        let moves = self.legal_moves();
        if moves.is_empty() {
            return None;
        }
        let player = self.turn;
        let mut best_mv = moves[0].clone();
        let mut best_gain = f32::NEG_INFINITY;

        for mv in &moves {
            let before = Self::marble_score(player, mv.from());
            let after = Self::marble_score(player, mv.to());
            let mut gain = before - after;

            // Bonus for longer chain jumps (teaches exciting momentum).
            if mv.path.len() > 2 {
                gain += (mv.path.len() as f32 - 2.0) * 1.5;
            }
            // Prefer moving straggler marbles forward instead of leaving one behind.
            let is_straggler = before > 110.0;
            if is_straggler && gain > 0.0 {
                gain += 4.0;
            }
            // Slightly reduce greed on Novice.
            if difficulty == Difficulty::Novice {
                gain *= 0.9;
            }
            if gain > best_gain {
                best_gain = gain;
                best_mv = mv.clone();
            }
        }
        Some(best_mv)
    }

    pub fn best_hint(&self) -> Option<CcMove> {
        self.choose_ai_move(Difficulty::Master)
    }
}

pub struct CcLesson {
    pub id: &'static str,
    pub title: LocalizedText,
    pub objective: LocalizedText,
    pub principle: LocalizedText,
    pub setup: fn() -> CcBoard,
    pub expected_from: Hex,
    pub expected_to: Hex,
}

pub fn cc_lessons() -> &'static [CcLesson] {
    CC_LESSONS
}

fn cc_setup_hop() -> CcBoard {
    let mut b = CcBoard::empty(CcPlayer::South);
    b.marbles.insert((0, 2), CcPlayer::South);
    b.marbles.insert((0, 1), CcPlayer::North);
    b
}

fn cc_setup_chain() -> CcBoard {
    let mut b = CcBoard::empty(CcPlayer::South);
    b.marbles.insert((0, 3), CcPlayer::South);
    b.marbles.insert((0, 2), CcPlayer::South);
    b.marbles.insert((0, 0), CcPlayer::North);
    b.marbles.insert((0, -2), CcPlayer::South);
    b
}

fn cc_setup_bridge() -> CcBoard {
    let mut b = CcBoard::empty(CcPlayer::South);
    b.marbles.insert((1, 2), CcPlayer::South);
    b.marbles.insert((0, 1), CcPlayer::South);
    b.marbles.insert((0, -1), CcPlayer::North);
    b
}

pub const CC_LESSONS: &[CcLesson] = &[
    CcLesson {
        id: "cc_single_hop",
        title: ltext!(
            "Single Hop Jump",
            "Salto Simple",
            "1段ジャンプ",
            "单次跳棋"
        ),
        objective: ltext!(
            "Hop your Coral marble straight over the Teal marble to reach the hole behind it!",
            "¡Salta con tu canica Coral por encima de la Verde hacia el hueco de detrás!",
            "コーラル色の駒で相手の駒を飛び越えましょう！",
            "用珊瑚色棋子跳过对方棋子向前推进！"
        ),
        principle: ltext!(
            "In Chinese Checkers you can jump over ANY marble—yours or your opponent's—and jumped marbles are never captured.",
            "En Damas Chinas puedes saltar sobre CUALQUIER canica (tuya o rival) sin capturarla.",
            "ダイヤモンドゲームでは自分・相手の駒を飛び越えられます。駒は取られません。",
            "中国跳棋可跳过己方或敌方任意棋子，且被跳过之子不会被吃掉。"
        ),
        setup: cc_setup_hop,
        expected_from: (0, 2),
        expected_to: (0, 0),
    },
    CcLesson {
        id: "cc_chain_jump",
        title: ltext!(
            "Triple Chain-Jump Combo",
            "Cadena de Triple Salto",
            "3連続ジャンプ",
            "三连跳高速穿越"
        ),
        objective: ltext!(
            "Select the bottom marble and click the far destination hole to chain 3 consecutive jumps!",
            "Selecciona la canica inferior y pulsa el destino lejano para encadenar 3 saltos seguidos.",
            "一番下の駒を選び、遠くの着地先をクリックして3連続ジャンプを決めましょう！",
            "选中最下方的棋子，点击最远端落点完成三连跳！"
        ),
        principle: ltext!(
            "Chain-jumps are the secret to winning Chinese Checkers—one well-built ladder can cross half the board in a single turn.",
            "Los saltos en cadena son el secreto para ganar: una buena escalera cruza medio tablero en un turno.",
            "連続ジャンプが勝利の鍵！一直線に並べた駒で盤面を一気に横断できます。",
            "连跳是制胜核心：搭好“梯子”一回合就能横跨半个棋盘。"
        ),
        setup: cc_setup_chain,
        expected_from: (0, 3),
        expected_to: (0, -3),
    },
    CcLesson {
        id: "cc_bridge",
        title: ltext!(
            "Stepping Bridge",
            "Puente de Apoyo",
            "踏み台ブリッジ",
            "搭桥借力"
        ),
        objective: ltext!(
            "Step your marble at (1, 2) to (0, 2) so it lines up with the bridge toward the North goal!",
            "Mueve tu canica para alinearla con el puente hacia el objetivo Norte.",
            "駒を動かして北へ向かう踏み台の列に並べましょう。",
            "移动棋子对齐中线跳台，为下一回合连跳铺路！"
        ),
        principle: ltext!(
            "Don't push only one marble ahead. Leave helpful stepping stones so your rear marbles can leapfrog forward together.",
            "No adelantes solo una canica: deja apoyos para que tus piezas traseras salten juntas.",
            "1個だけ先行させず、後続の駒が跳べる橋を残して進みましょう。",
            "不要孤军深入，留出跳台让后方棋子协同蛙跳前进。"
        ),
        setup: cc_setup_bridge,
        expected_from: (1, 2),
        expected_to: (0, 2),
    },
];
