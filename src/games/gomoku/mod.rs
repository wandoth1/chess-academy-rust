use crate::games::Difficulty;
use crate::i18n::LocalizedText;
use crate::ltext;

pub const GOMOKU_SIZE: usize = 15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GomokuStone {
    Black, // Human
    White, // AI
}

impl GomokuStone {
    pub fn opposite(self) -> Self {
        match self {
            GomokuStone::Black => GomokuStone::White,
            GomokuStone::White => GomokuStone::Black,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GomokuStatus {
    Ongoing,
    Won {
        winner: GomokuStone,
        line: [(usize, usize); 5],
    },
    Draw,
}

#[derive(Clone, Debug)]
pub struct GomokuBoard {
    pub cells: [[Option<GomokuStone>; GOMOKU_SIZE]; GOMOKU_SIZE],
    pub turn: GomokuStone,
    pub last_move: Option<(usize, usize)>,
    pub move_count: usize,
}

impl Default for GomokuBoard {
    fn default() -> Self {
        Self::new()
    }
}

impl GomokuBoard {
    pub fn new() -> Self {
        Self {
            cells: [[None; GOMOKU_SIZE]; GOMOKU_SIZE],
            turn: GomokuStone::Black,
            last_move: None,
            move_count: 0,
        }
    }

    pub fn play(&self, r: usize, c: usize) -> Result<Self, &'static str> {
        if r >= GOMOKU_SIZE || c >= GOMOKU_SIZE {
            return Err("Out of bounds");
        }
        if self.cells[r][c].is_some() {
            return Err("Occupied");
        }
        let mut next = self.clone();
        next.cells[r][c] = Some(self.turn);
        next.last_move = Some((r, c));
        next.move_count += 1;
        next.turn = self.turn.opposite();
        Ok(next)
    }

    pub fn status(&self) -> GomokuStatus {
        const DIRS: [(isize, isize); 4] = [(0, 1), (1, 0), (1, 1), (1, -1)];
        for r in 0..GOMOKU_SIZE {
            for c in 0..GOMOKU_SIZE {
                let Some(color) = self.cells[r][c] else {
                    continue;
                };
                for &(dr, dc) in &DIRS {
                    let mut line = [(r, c); 5];
                    let mut ok = true;
                    for step in 1..5 {
                        let nr = r as isize + dr * step;
                        let nc = c as isize + dc * step;
                        if !(0..GOMOKU_SIZE as isize).contains(&nr)
                            || !(0..GOMOKU_SIZE as isize).contains(&nc)
                            || self.cells[nr as usize][nc as usize] != Some(color)
                        {
                            ok = false;
                            break;
                        }
                        line[step as usize] = (nr as usize, nc as usize);
                    }
                    if ok {
                        return GomokuStatus::Won {
                            winner: color,
                            line,
                        };
                    }
                }
            }
        }
        if self.move_count >= GOMOKU_SIZE * GOMOKU_SIZE {
            GomokuStatus::Draw
        } else {
            GomokuStatus::Ongoing
        }
    }

    /// Evaluates the pattern value of placing `color` at `(r, c)`.
    fn eval_point(&self, r: usize, c: usize, color: GomokuStone) -> i32 {
        const DIRS: [(isize, isize); 4] = [(0, 1), (1, 0), (1, 1), (1, -1)];
        let mut total = 0;
        let mut open_threes = 0;

        for &(dr, dc) in &DIRS {
            let mut count = 1i32;
            let mut open_ends = 0i32;

            // Forward direction.
            let mut nr = r as isize + dr;
            let mut nc = c as isize + dc;
            while (0..GOMOKU_SIZE as isize).contains(&nr)
                && (0..GOMOKU_SIZE as isize).contains(&nc)
                && self.cells[nr as usize][nc as usize] == Some(color)
            {
                count += 1;
                nr += dr;
                nc += dc;
            }
            if (0..GOMOKU_SIZE as isize).contains(&nr)
                && (0..GOMOKU_SIZE as isize).contains(&nc)
                && self.cells[nr as usize][nc as usize].is_none()
            {
                open_ends += 1;
            }

            // Backward direction.
            let mut br = r as isize - dr;
            let mut bc = c as isize - dc;
            while (0..GOMOKU_SIZE as isize).contains(&br)
                && (0..GOMOKU_SIZE as isize).contains(&bc)
                && self.cells[br as usize][bc as usize] == Some(color)
            {
                count += 1;
                br -= dr;
                bc -= dc;
            }
            if (0..GOMOKU_SIZE as isize).contains(&br)
                && (0..GOMOKU_SIZE as isize).contains(&bc)
                && self.cells[br as usize][bc as usize].is_none()
            {
                open_ends += 1;
            }

            let line_score = match (count, open_ends) {
                (5.., _) => 1_000_000,
                (4, 2) => 100_000, // Open four (unstoppable win)
                (4, 1) => 12_000,  // Closed four
                (3, 2) => {
                    open_threes += 1;
                    5_000
                }
                (3, 1) => 600,
                (2, 2) => 300,
                (2, 1) => 50,
                _ => 5,
            };
            total += line_score;
        }

        // Double-three fork bonus!
        if open_threes >= 2 {
            total += 40_000;
        }
        total
    }

    pub fn choose_ai_move(&self, difficulty: Difficulty) -> Option<(usize, usize)> {
        if self.move_count == 0 && self.cells.iter().flatten().all(|c| c.is_none()) {
            return Some((7, 7));
        }
        let me = self.turn;
        let enemy = me.opposite();
        let def_weight = match difficulty {
            Difficulty::Novice => 0.75,
            Difficulty::Club => 0.95,
            Difficulty::Tactical | Difficulty::Master => 1.08,
        };

        let mut best: Option<((usize, usize), i32)> = None;
        for r in 0..GOMOKU_SIZE {
            for c in 0..GOMOKU_SIZE {
                if self.cells[r][c].is_some() {
                    continue;
                }
                let attack = self.eval_point(r, c, me);
                let defense = self.eval_point(r, c, enemy);
                let center_bias = 14 - ((r as i32 - 7).abs() + (c as i32 - 7).abs());
                let score = if attack >= 1_000_000 {
                    attack + 500_000
                } else if defense >= 1_000_000 {
                    defense + 200_000
                } else {
                    attack + (defense as f32 * def_weight) as i32 + center_bias
                };

                if best.is_none_or(|(_, bs)| score > bs) {
                    best = Some(((r, c), score));
                }
            }
        }
        best.map(|(pt, _)| pt)
    }

    /// Returns high-danger opponent intersections (Open-3 / Open-4 / Win-5 threats) for Coach overlays.
    pub fn threat_points(&self, opponent: GomokuStone) -> Vec<(usize, usize)> {
        let mut threats = Vec::new();
        for r in 0..GOMOKU_SIZE {
            for c in 0..GOMOKU_SIZE {
                if self.cells[r][c].is_some() {
                    continue;
                }
                let val = self.eval_point(r, c, opponent);
                if val >= 5_000 {
                    threats.push((r, c));
                }
            }
        }
        threats
    }
}

pub struct GomokuLesson {
    pub id: &'static str,
    pub title: LocalizedText,
    pub objective: LocalizedText,
    pub principle: LocalizedText,
    pub setup: fn() -> GomokuBoard,
    pub expected: (usize, usize),
}

pub fn gomoku_lessons() -> &'static [GomokuLesson] {
    GOMOKU_LESSONS
}

fn gm_setup_open_three() -> GomokuBoard {
    let mut b = GomokuBoard::new();
    b.cells[7][6] = Some(GomokuStone::Black);
    b.cells[7][7] = Some(GomokuStone::Black);
    b.cells[6][6] = Some(GomokuStone::White);
    b.cells[8][8] = Some(GomokuStone::White);
    b
}

fn gm_setup_block_four() -> GomokuBoard {
    let mut b = GomokuBoard::new();
    b.cells[7][5] = Some(GomokuStone::White);
    b.cells[7][6] = Some(GomokuStone::White);
    b.cells[7][7] = Some(GomokuStone::White);
    b.cells[7][8] = Some(GomokuStone::White);
    b.cells[7][4] = Some(GomokuStone::Black); // One side blocked
    b.cells[6][6] = Some(GomokuStone::Black);
    b
}

fn gm_setup_fork() -> GomokuBoard {
    let mut b = GomokuBoard::new();
    b.cells[7][5] = Some(GomokuStone::Black);
    b.cells[7][6] = Some(GomokuStone::Black);
    b.cells[5][7] = Some(GomokuStone::Black);
    b.cells[6][7] = Some(GomokuStone::Black);
    b.cells[6][5] = Some(GomokuStone::White);
    b.cells[8][6] = Some(GomokuStone::White);
    b
}

pub const GOMOKU_LESSONS: &[GomokuLesson] = &[
    GomokuLesson {
        id: "gm_open_three",
        title: ltext!(
            "Creating an Open Three",
            "Crear un Tres Abierto",
            "活三（かつさん）を作る",
            "构造“活三”"
        ),
        objective: ltext!(
            "Place a Black stone at (7, 8) to create an Open Three threatening an unstoppable Open Four!",
            "Coloca una piedra negra para crear un Tres Abierto que amenace un Cuatro Abierto.",
            "3つ並べて両端が空いた「活三」を作りましょう！",
            "落子形成两端无阻挡的“活三”，制造强力进攻！"
        ),
        principle: ltext!(
            "An Open Three has both ends empty—if the opponent ignores it, you turn it into an unstoppable Open Four!",
            "Un Tres Abierto tiene ambos extremos libres; si el rival lo ignora, ganas con un Cuatro Abierto.",
            "両端が空いた3連（活三）は、放置すると防げない「活四」に発展します。",
            "活三两端皆空，若对手忽视，下一步即可成“活四”必胜。"
        ),
        setup: gm_setup_open_three,
        expected: (7, 8),
    },
    GomokuLesson {
        id: "gm_block_four",
        title: ltext!(
            "Block the Winning Four",
            "Bloquear un Cuatro Peligroso",
            "相手の四連を阻止",
            "紧急堵截四连"
        ),
        objective: ltext!(
            "White is one stone away from five in a row! Block the open end immediately.",
            "¡Blancas están a una piedra de conectar cinco! Bloquea el extremo abierto de inmediato.",
            "白があと1手で五目並べ達成です！今すぐ空いている端を止めましょう。",
            "白方再下一子即成五连！请立即堵住唯一活口。"
        ),
        principle: ltext!(
            "Always scan for opponent threes and fours BEFORE playing your own attack.",
            "Escanea siempre los tres y cuatro del rival ANTES de ejecutar tu propio ataque.",
            "攻める前に必ず相手の3連・4連を確認する習慣をつけましょう。",
            "进攻之前，务必先排查对手的三连与四连威胁！"
        ),
        setup: gm_setup_block_four,
        expected: (7, 9),
    },
    GomokuLesson {
        id: "gm_double_three",
        title: ltext!(
            "Double-Three Fork",
            "Doble Amenaza de Tres Abierto",
            "三々（両面活三）フォーク",
            "双活三必胜杀招"
        ),
        objective: ltext!(
            "Play the intersection where the horizontal and vertical pairs cross to create TWO Open Threes at once!",
            "Juega en la intersección donde se cruzan las dos líneas para crear DOS Tres Abiertos a la vez.",
            "縦と横のラインが交わる急所に打って、同時に2つの活三を作りましょう！",
            "落在横竖两线交汇处，一步同时形成两个活三！"
        ),
        principle: ltext!(
            "A Double-Three fork wins because the opponent can only block one direction on their turn.",
            "Un doble Tres Abierto gana porque el rival solo puede bloquear una dirección por turno.",
            "三々は相手が片方しか防げないため、必勝の戦術です。",
            "对手一回合只能防一边，双活三因此成为最经典的必胜杀招。"
        ),
        setup: gm_setup_fork,
        expected: (7, 7),
    },
];
