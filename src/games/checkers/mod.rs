use crate::games::Difficulty;
use crate::i18n::LocalizedText;
use crate::ltext;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckersColor {
    Red,   // Human player (moves up, decreasing row)
    Cream, // AI opponent (moves down, increasing row)
}

impl CheckersColor {
    pub fn opposite(self) -> Self {
        match self {
            CheckersColor::Red => CheckersColor::Cream,
            CheckersColor::Cream => CheckersColor::Red,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CheckersPiece {
    pub color: CheckersColor,
    pub is_king: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckersMove {
    pub path: Vec<(usize, usize)>,     // sequence of squares (from -> ... -> to)
    pub captures: Vec<(usize, usize)>, // captured enemy squares
}

impl CheckersMove {
    pub fn from(&self) -> (usize, usize) {
        self.path[0]
    }

    pub fn to(&self) -> (usize, usize) {
        *self.path.last().unwrap()
    }

    pub fn is_capture(&self) -> bool {
        !self.captures.is_empty()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckersStatus {
    Ongoing,
    Won(CheckersColor),
}

#[derive(Clone, Debug)]
pub struct CheckersBoard {
    pub cells: [[Option<CheckersPiece>; 8]; 8],
    pub turn: CheckersColor,
}

impl Default for CheckersBoard {
    fn default() -> Self {
        Self::new()
    }
}

impl CheckersBoard {
    pub fn new() -> Self {
        let mut cells = [[None; 8]; 8];
        for r in 0..8 {
            for c in 0..8 {
                if (r + c) % 2 == 1 {
                    if r < 3 {
                        cells[r][c] = Some(CheckersPiece {
                            color: CheckersColor::Cream,
                            is_king: false,
                        });
                    } else if r >= 5 {
                        cells[r][c] = Some(CheckersPiece {
                            color: CheckersColor::Red,
                            is_king: false,
                        });
                    }
                }
            }
        }
        Self {
            cells,
            turn: CheckersColor::Red,
        }
    }

    pub fn empty(turn: CheckersColor) -> Self {
        Self {
            cells: [[None; 8]; 8],
            turn,
        }
    }

    pub fn piece_count(&self, color: CheckersColor) -> usize {
        self.cells
            .iter()
            .flatten()
            .filter(|p| p.map(|x| x.color) == Some(color))
            .count()
    }

    fn move_dirs(piece: CheckersPiece) -> &'static [(isize, isize)] {
        if piece.is_king {
            &[(-1, -1), (-1, 1), (1, -1), (1, 1)]
        } else {
            match piece.color {
                CheckersColor::Red => &[(-1, -1), (-1, 1)],
                CheckersColor::Cream => &[(1, -1), (1, 1)],
            }
        }
    }

    /// Generates all legal moves enforcing the mandatory capture & multi-jump rule.
    pub fn legal_moves(&self) -> Vec<CheckersMove> {
        let mut captures = Vec::new();
        let mut quiet = Vec::new();

        for r in 0..8 {
            for c in 0..8 {
                let Some(piece) = self.cells[r][c] else {
                    continue;
                };
                if piece.color != self.turn {
                    continue;
                }
                let mut found_caps = Vec::new();
                self.collect_jumps(
                    r,
                    c,
                    piece,
                    &mut vec![(r, c)],
                    &mut Vec::new(),
                    &mut found_caps,
                );
                if !found_caps.is_empty() {
                    captures.extend(found_caps);
                } else {
                    for &(dr, dc) in Self::move_dirs(piece) {
                        let nr = r as isize + dr;
                        let nc = c as isize + dc;
                        if (0..8).contains(&nr) && (0..8).contains(&nc) {
                            let (nr, nc) = (nr as usize, nc as usize);
                            if self.cells[nr][nc].is_none() {
                                quiet.push(CheckersMove {
                                    path: vec![(r, c), (nr, nc)],
                                    captures: Vec::new(),
                                });
                            }
                        }
                    }
                }
            }
        }

        if !captures.is_empty() {
            captures
        } else {
            quiet
        }
    }

    fn collect_jumps(
        &self,
        r: usize,
        c: usize,
        piece: CheckersPiece,
        path: &mut Vec<(usize, usize)>,
        captures: &mut Vec<(usize, usize)>,
        out: &mut Vec<CheckersMove>,
    ) {
        let mut jumped_any = false;
        for &(dr, dc) in Self::move_dirs(piece) {
            let mr = r as isize + dr;
            let mc = c as isize + dc;
            let lr = r as isize + dr * 2;
            let lc = c as isize + dc * 2;
            if !(0..8).contains(&lr) || !(0..8).contains(&lc) {
                continue;
            }
            let (mr, mc, lr, lc) = (mr as usize, mc as usize, lr as usize, lc as usize);
            if captures.contains(&(mr, mc)) {
                continue;
            }
            let Some(mid) = self.cells[mr][mc] else {
                continue;
            };
            if mid.color == piece.color {
                continue;
            }
            let landing_empty =
                self.cells[lr][lc].is_none() || (lr == path[0].0 && lc == path[0].1);
            if !landing_empty {
                continue;
            }

            jumped_any = true;
            path.push((lr, lc));
            captures.push((mr, mc));
            self.collect_jumps(lr, lc, piece, path, captures, out);
            captures.pop();
            path.pop();
        }

        if !jumped_any && !captures.is_empty() {
            out.push(CheckersMove {
                path: path.clone(),
                captures: captures.clone(),
            });
        }
    }

    pub fn apply_move(&self, mv: &CheckersMove) -> Self {
        let mut next = self.clone();
        let (fr, fc) = mv.from();
        let (tr, tc) = mv.to();
        let mut piece = next.cells[fr][fc].take().expect("piece must exist");
        for &(cr, cc) in &mv.captures {
            next.cells[cr][cc] = None;
        }
        if (piece.color == CheckersColor::Red && tr == 0)
            || (piece.color == CheckersColor::Cream && tr == 7)
        {
            piece.is_king = true;
        }
        next.cells[tr][tc] = Some(piece);
        next.turn = self.turn.opposite();
        next
    }

    pub fn status(&self) -> CheckersStatus {
        if self.legal_moves().is_empty() {
            CheckersStatus::Won(self.turn.opposite())
        } else {
            CheckersStatus::Ongoing
        }
    }

    /// Evaluation from the perspective of `perspective`.
    pub fn evaluate(&self, perspective: CheckersColor) -> i32 {
        let mut score = 0i32;
        for r in 0..8 {
            for c in 0..8 {
                let Some(p) = self.cells[r][c] else {
                    continue;
                };
                let mut val = if p.is_king { 180 } else { 100 };
                // Advancement bonus for men.
                if !p.is_king {
                    val += match p.color {
                        CheckersColor::Red => (7 - r) as i32 * 5,
                        CheckersColor::Cream => r as i32 * 5,
                    };
                }
                // Center control bonus.
                if (2..=5).contains(&c) {
                    val += 8;
                }
                if p.color == perspective {
                    score += val;
                } else {
                    score -= val;
                }
            }
        }
        score
    }

    pub fn choose_ai_move(&self, difficulty: Difficulty) -> Option<CheckersMove> {
        let moves = self.legal_moves();
        if moves.is_empty() {
            return None;
        }
        let depth = match difficulty {
            Difficulty::Novice => 1,
            Difficulty::Club => 2,
            Difficulty::Tactical => 3,
            Difficulty::Master => 4,
        };
        let me = self.turn;
        let mut best_mv = moves[0].clone();
        let mut best_score = i32::MIN + 1;
        for mv in &moves {
            let next = self.apply_move(mv);
            let score = self.minimax(&next, depth - 1, i32::MIN + 1, i32::MAX - 1, me);
            if score > best_score {
                best_score = score;
                best_mv = mv.clone();
            }
        }
        Some(best_mv)
    }

    fn minimax(
        &self,
        pos: &CheckersBoard,
        depth: u8,
        mut alpha: i32,
        mut beta: i32,
        maximizing_color: CheckersColor,
    ) -> i32 {
        let moves = pos.legal_moves();
        if moves.is_empty() {
            return if pos.turn == maximizing_color {
                -10_000 - depth as i32
            } else {
                10_000 + depth as i32
            };
        }
        if depth == 0 {
            return pos.evaluate(maximizing_color);
        }

        if pos.turn == maximizing_color {
            let mut best = i32::MIN + 1;
            for mv in moves {
                let next = pos.apply_move(&mv);
                let s = self.minimax(&next, depth - 1, alpha, beta, maximizing_color);
                if s > best {
                    best = s;
                }
                if s > alpha {
                    alpha = s;
                }
                if alpha >= beta {
                    break;
                }
            }
            best
        } else {
            let mut best = i32::MAX - 1;
            for mv in moves {
                let next = pos.apply_move(&mv);
                let s = self.minimax(&next, depth - 1, alpha, beta, maximizing_color);
                if s < best {
                    best = s;
                }
                if s < beta {
                    beta = s;
                }
                if alpha >= beta {
                    break;
                }
            }
            best
        }
    }
}

pub struct CheckersLesson {
    pub id: &'static str,
    pub title: LocalizedText,
    pub objective: LocalizedText,
    pub principle: LocalizedText,
    pub board_setup: fn() -> CheckersBoard,
    pub expected_from: (usize, usize),
    pub expected_to: (usize, usize),
}

pub fn checkers_lessons() -> &'static [CheckersLesson] {
    CHECKERS_LESSONS
}

fn setup_diag() -> CheckersBoard {
    let mut b = CheckersBoard::empty(CheckersColor::Red);
    b.cells[5][2] = Some(CheckersPiece {
        color: CheckersColor::Red,
        is_king: false,
    });
    b
}

fn setup_capture() -> CheckersBoard {
    let mut b = CheckersBoard::empty(CheckersColor::Red);
    b.cells[5][2] = Some(CheckersPiece {
        color: CheckersColor::Red,
        is_king: false,
    });
    b.cells[4][3] = Some(CheckersPiece {
        color: CheckersColor::Cream,
        is_king: false,
    });
    b
}

fn setup_multijump() -> CheckersBoard {
    let mut b = CheckersBoard::empty(CheckersColor::Red);
    b.cells[6][1] = Some(CheckersPiece {
        color: CheckersColor::Red,
        is_king: false,
    });
    b.cells[5][2] = Some(CheckersPiece {
        color: CheckersColor::Cream,
        is_king: false,
    });
    b.cells[3][4] = Some(CheckersPiece {
        color: CheckersColor::Cream,
        is_king: false,
    });
    b
}

fn setup_king() -> CheckersBoard {
    let mut b = CheckersBoard::empty(CheckersColor::Red);
    b.cells[1][2] = Some(CheckersPiece {
        color: CheckersColor::Red,
        is_king: false,
    });
    b
}

pub const CHECKERS_LESSONS: &[CheckersLesson] = &[
    CheckersLesson {
        id: "chk_diag",
        title: ltext!(
            "Diagonal Movement",
            "Movimiento Diagonal",
            "斜め移動の基本",
            "斜向移动基础"
        ),
        objective: ltext!(
            "Advance your Red checker diagonally toward the center square (row 5, col 4).",
            "Avanza tu ficha roja en diagonal hacia el centro (fila 5, col 4).",
            "赤の駒を斜め前の中心マスへ進めましょう。",
            "将红子斜向前进至中心格。"
        ),
        principle: ltext!(
            "Checkers only move diagonally on dark squares. Controlling the center gives you more flexibility and protects flanks.",
            "Las damas solo se mueven en diagonal por casillas oscuras. Controlar el centro da más movilidad.",
            "チェッカーは暗いマスを斜めにだけ動きます。中央を押さえると有利です。",
            "跳棋仅在深色格斜向移动，控制中心能获得更高灵活性。"
        ),
        board_setup: setup_diag,
        expected_from: (5, 2),
        expected_to: (4, 3),
    },
    CheckersLesson {
        id: "chk_capture",
        title: ltext!(
            "Mandatory Capture",
            "Captura Obligatoria",
            "必須ジャンプ（取り）",
            "强制吃子规则"
        ),
        objective: ltext!(
            "Jump over the Cream checker to capture it!",
            "¡Salta sobre la ficha crema para capturarla!",
            "クリーム色の駒を飛び越えて取りましょう！",
            "跳过米白棋子将其吃掉！"
        ),
        principle: ltext!(
            "Whenever a jump is available, capturing is mandatory. Use this rule tactically to force your opponent into traps!",
            "Siempre que exista un salto disponible, capturar es obligatorio. ¡Úsalo para tender trampas!",
            "相手の駒を取れる時は必ず取らなければなりません。これを罠に利用しましょう。",
            "只要存在可吃的子就必须吃子，善用这一规则能设下精妙陷阱！"
        ),
        board_setup: setup_capture,
        expected_from: (5, 2),
        expected_to: (3, 4),
    },
    CheckersLesson {
        id: "chk_multijump",
        title: ltext!(
            "Double-Jump Combo",
            "Doble Salto en Cadena",
            "連続ジャンプ",
            "连续双跳吃子"
        ),
        objective: ltext!(
            "Capture BOTH Cream pieces in a single unstoppable multi-jump chain!",
            "¡Captura AMBAS fichas crema en una sola cadena de doble salto!",
            "1ターンで2つのクリーム駒を連続ジャンプで取りましょう！",
            "在一次连跳中同时吃掉两枚米白棋子！"
        ),
        principle: ltext!(
            "After landing from a capture, if the same piece can jump again, it continues jumping in the same turn.",
            "Tras aterrizar en una captura, si la misma ficha puede volver a saltar, encadena el salto en el mismo turno.",
            "ジャンプした着地先からさらに取れる時は、同じターンで連続して飛び続けます。",
            "吃子落地后若仍可继续跳吃，必须在本回合内完成整条连跳！"
        ),
        board_setup: setup_multijump,
        expected_from: (6, 1),
        expected_to: (2, 5),
    },
    CheckersLesson {
        id: "chk_king",
        title: ltext!(
            "Crowning a King",
            "Coronación de Dama",
            "キングへの昇格",
            "加冕为王"
        ),
        objective: ltext!(
            "Step onto the opponent's back rank (top row) to crown your piece a King!",
            "¡Llega a la última fila rival para coronar tu ficha como Dama!",
            "最奥の列に進んでキングに昇格しましょう！",
            "踏上对方底线，让棋子加冕为王！"
        ),
        principle: ltext!(
            "Kings can move and capture both forward AND backward diagonally—making them nearly twice as strong.",
            "Las Damas pueden moverse y capturar tanto hacia adelante como hacia atrás.",
            "キングは前後どちらの斜めにも進める最強の駒になります。",
            "王可以向前后四个斜向自由移动与吃子，战力倍增。"
        ),
        board_setup: setup_king,
        expected_from: (1, 2),
        expected_to: (0, 3),
    },
];
