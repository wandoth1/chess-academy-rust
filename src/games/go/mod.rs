mod playout;

use std::collections::{HashSet, VecDeque};

use crate::games::Difficulty;
use crate::i18n::{LocalizedText, UiText};
use crate::ltext;
use crate::util::Rng;

pub const GO_SIZE: usize = 9;
pub const GO_KOMI: f32 = 5.5;

/// Row and column.
type Point = (usize, usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stone {
    Black, // Human (plays first)
    White, // AI
}

impl Stone {
    pub fn opposite(self) -> Self {
        match self {
            Stone::Black => Stone::White,
            Stone::White => Stone::Black,
        }
    }
}

#[derive(Clone, Debug)]
pub struct GoScore {
    pub black_area: usize,
    pub white_area: usize,
    pub black_captures: usize,
    pub white_captures: usize,
}

impl GoScore {
    pub fn white_total(&self) -> f32 {
        self.white_area as f32 + GO_KOMI
    }
    pub fn black_total(&self) -> f32 {
        self.black_area as f32
    }
}

#[derive(Clone, Debug)]
pub struct GoBoard {
    pub cells: [[Option<Stone>; GO_SIZE]; GO_SIZE],
    pub turn: Stone,
    pub last_move: Option<(usize, usize)>,
    pub ko_point: Option<(usize, usize)>,
    pub consecutive_passes: u8,
    pub black_captures: usize,
    pub white_captures: usize,
}

impl Default for GoBoard {
    fn default() -> Self {
        Self::new()
    }
}

impl GoBoard {
    pub fn new() -> Self {
        Self {
            cells: [[None; GO_SIZE]; GO_SIZE],
            turn: Stone::Black,
            last_move: None,
            ko_point: None,
            consecutive_passes: 0,
            black_captures: 0,
            white_captures: 0,
        }
    }

    pub fn is_over(&self) -> bool {
        self.consecutive_passes >= 2
    }

    fn neighbors(r: usize, c: usize) -> Vec<(usize, usize)> {
        let mut n = Vec::with_capacity(4);
        if r > 0 {
            n.push((r - 1, c));
        }
        if r + 1 < GO_SIZE {
            n.push((r + 1, c));
        }
        if c > 0 {
            n.push((r, c - 1));
        }
        if c + 1 < GO_SIZE {
            n.push((r, c + 1));
        }
        n
    }

    /// Flood-fills the connected group containing `(r, c)` and returns `(stones, liberties)`.
    pub fn group_and_liberties(&self, r: usize, c: usize) -> (Vec<Point>, HashSet<Point>) {
        let Some(color) = self.cells[r][c] else {
            return (Vec::new(), HashSet::new());
        };
        let mut visited = HashSet::new();
        let mut liberties = HashSet::new();
        let mut stones = Vec::new();
        let mut queue = VecDeque::new();
        visited.insert((r, c));
        queue.push_back((r, c));

        while let Some((cr, cc)) = queue.pop_front() {
            stones.push((cr, cc));
            for (nr, nc) in Self::neighbors(cr, cc) {
                match self.cells[nr][nc] {
                    None => {
                        liberties.insert((nr, nc));
                    }
                    Some(sc) if sc == color && visited.insert((nr, nc)) => {
                        queue.push_back((nr, nc));
                    }
                    _ => {}
                }
            }
        }
        (stones, liberties)
    }

    /// Returns all stones currently in Atari (exactly 1 liberty left).
    pub fn atari_stones(&self) -> Vec<(usize, usize)> {
        let mut seen = HashSet::new();
        let mut atari = Vec::new();
        for r in 0..GO_SIZE {
            for c in 0..GO_SIZE {
                if self.cells[r][c].is_some() && !seen.contains(&(r, c)) {
                    let (group, libs) = self.group_and_liberties(r, c);
                    for &s in &group {
                        seen.insert(s);
                    }
                    if libs.len() == 1 {
                        atari.extend(group);
                    }
                }
            }
        }
        atari
    }

    /// Attempts to play a stone at `(r, c)`. Returns a message for the player if illegal (occupied, Ko, suicide).
    pub fn play(&self, r: usize, c: usize) -> Result<GoBoard, LocalizedText> {
        if r >= GO_SIZE || c >= GO_SIZE {
            return Err(UiText::GO_ERR_OCCUPIED);
        }
        if self.cells[r][c].is_some() {
            return Err(UiText::GO_ERR_OCCUPIED);
        }
        if self.ko_point == Some((r, c)) {
            return Err(UiText::GO_ERR_KO);
        }

        let mut next = self.clone();
        let me = self.turn;
        let enemy = me.opposite();
        next.cells[r][c] = Some(me);

        // Capture any adjacent enemy groups reduced to 0 liberties.
        let mut captured_stones = Vec::new();
        for (nr, nc) in Self::neighbors(r, c) {
            if next.cells[nr][nc] == Some(enemy) {
                let (group, libs) = next.group_and_liberties(nr, nc);
                if libs.is_empty() {
                    for &(gr, gc) in &group {
                        next.cells[gr][gc] = None;
                        captured_stones.push((gr, gc));
                    }
                }
            }
        }

        // Reject suicide if our own group still has zero liberties after captures.
        let (my_group, my_libs) = next.group_and_liberties(r, c);
        if my_libs.is_empty() {
            return Err(UiText::GO_ERR_SUICIDE);
        }

        // Update capture counts.
        match me {
            Stone::Black => next.black_captures += captured_stones.len(),
            Stone::White => next.white_captures += captured_stones.len(),
        }

        // Simple Ko detection: single-stone capture leaving our stone with 1 liberty.
        next.ko_point = if captured_stones.len() == 1 && my_group.len() == 1 && my_libs.len() == 1 {
            Some(captured_stones[0])
        } else {
            None
        };

        next.last_move = Some((r, c));
        next.consecutive_passes = 0;
        next.turn = enemy;
        Ok(next)
    }

    pub fn pass(&self) -> GoBoard {
        let mut next = self.clone();
        next.consecutive_passes = next.consecutive_passes.saturating_add(1);
        next.ko_point = None;
        next.turn = self.turn.opposite();
        next
    }

    /// Chinese area scoring (stones on board + empty intersections surrounded by one color).
    pub fn score(&self) -> GoScore {
        let mut black_area = 0usize;
        let mut white_area = 0usize;
        let mut visited = HashSet::new();

        for r in 0..GO_SIZE {
            for c in 0..GO_SIZE {
                match self.cells[r][c] {
                    Some(Stone::Black) => black_area += 1,
                    Some(Stone::White) => white_area += 1,
                    None if !visited.contains(&(r, c)) => {
                        let mut region = Vec::new();
                        let mut touches_black = false;
                        let mut touches_white = false;
                        let mut queue = VecDeque::new();
                        visited.insert((r, c));
                        queue.push_back((r, c));
                        while let Some((cr, cc)) = queue.pop_front() {
                            region.push((cr, cc));
                            for (nr, nc) in Self::neighbors(cr, cc) {
                                match self.cells[nr][nc] {
                                    Some(Stone::Black) => touches_black = true,
                                    Some(Stone::White) => touches_white = true,
                                    None if visited.insert((nr, nc)) => queue.push_back((nr, nc)),
                                    _ => {}
                                }
                            }
                        }
                        if touches_black && !touches_white {
                            black_area += region.len();
                        } else if touches_white && !touches_black {
                            white_area += region.len();
                        }
                    }
                    None => {}
                }
            }
        }

        GoScore {
            black_area,
            white_area,
            black_captures: self.black_captures,
            white_captures: self.white_captures,
        }
    }

    /// Chooses the AI's move, or `None` to pass.
    ///
    /// Novice and Club use the one-move heuristic below (Novice often picks another move at random);
    /// Tactical and Master also play each promising move out many times at random.
    pub fn choose_ai_move(&self, difficulty: Difficulty) -> Option<(usize, usize)> {
        // The opponent passed and we are ahead: passing too ends the game with a win.
        let score = self.score();
        let white_ahead = score.white_total() > score.black_total();
        if self.consecutive_passes == 1 && white_ahead == (self.turn == Stone::White) {
            return None;
        }

        let mut moves = self.ranked_moves();
        moves.retain(|&(_, score)| score >= -100);
        let best = moves.first()?.0;
        let mut rng = Rng::from_entropy();
        let playouts = match difficulty {
            Difficulty::Novice => {
                let pick = if rng.gen_range(100) < 50 { rng.gen_range(moves.len()) } else { 0 };
                return Some(moves[pick].0);
            }
            Difficulty::Club => return Some(best),
            Difficulty::Tactical => 15,
            Difficulty::Master => 60,
        };

        // Moves are ranked by the heuristic, so on equal results the more sensible one stays first.
        let mut chosen = (best, 0);
        for &(point, _) in moves.iter().take(30) {
            let Ok(after) = self.play(point.0, point.1) else {
                continue;
            };
            let wins = playout::wins(&after, self.turn, playouts, &mut rng);
            if wins > chosen.1 {
                chosen = (point, wins);
            }
        }
        Some(chosen.0)
    }

    /// All legal moves with a tactical score (captures, Atari escapes, Atari threats, hoshi, eyes),
    /// best first.
    fn ranked_moves(&self) -> Vec<((usize, usize), i32)> {
        let me = self.turn;
        let enemy = me.opposite();
        let mut moves = Vec::new();

        for r in 0..GO_SIZE {
            for c in 0..GO_SIZE {
                if self.cells[r][c].is_some() {
                    continue;
                }
                let Ok(after) = self.play(r, c) else {
                    continue;
                };
                let captured = match me {
                    Stone::Black => after.black_captures - self.black_captures,
                    Stone::White => after.white_captures - self.white_captures,
                };
                let mut score = captured as i32 * 500;

                // Avoid filling own single-point eye.
                let neighbors = Self::neighbors(r, c);
                let all_mine = neighbors.iter().all(|&(nr, nc)| self.cells[nr][nc] == Some(me));
                if all_mine && captured == 0 {
                    score -= 300;
                }

                // Prefer moves that put enemy in Atari.
                let mut enemy_atari_bonus = 0;
                for &(nr, nc) in &neighbors {
                    if after.cells[nr][nc] == Some(enemy) {
                        let (_, libs) = after.group_and_liberties(nr, nc);
                        if libs.len() == 1 {
                            enemy_atari_bonus += 120;
                        }
                    }
                }
                score += enemy_atari_bonus;

                // Penalize self-atari unless capturing.
                let (_, my_libs) = after.group_and_liberties(r, c);
                if my_libs.len() == 1 && captured == 0 {
                    score -= 220;
                } else {
                    score += (my_libs.len() as i32).min(6) * 14;
                }

                // Escape own group that was in Atari before this move.
                for &(nr, nc) in &neighbors {
                    if self.cells[nr][nc] == Some(me) {
                        let (_, old_libs) = self.group_and_liberties(nr, nc);
                        if old_libs.len() == 1 && my_libs.len() >= 2 {
                            score += 240;
                        }
                    }
                }

                // Favor star points (hoshi) & 3rd/4th line in early game.
                let is_hoshi = matches!(
                    (r, c),
                    (2, 2) | (2, 6) | (6, 2) | (6, 6) | (4, 4)
                );
                if is_hoshi {
                    score += 45;
                }
                let center_dist = (r as i32 - 4).abs() + (c as i32 - 4).abs();
                score += (8 - center_dist) * 4;

                moves.push(((r, c), score));
            }
        }
        moves.sort_by_key(|&(_, score)| -score);
        moves
    }
}

pub struct GoLesson {
    pub id: &'static str,
    pub title: LocalizedText,
    pub objective: LocalizedText,
    pub principle: LocalizedText,
    pub setup: fn() -> GoBoard,
    pub expected: (usize, usize),
}

pub fn go_lessons() -> &'static [GoLesson] {
    GO_LESSONS
}

fn go_setup_atari() -> GoBoard {
    let mut b = GoBoard::new();
    b.cells[4][4] = Some(Stone::White);
    b.cells[3][4] = Some(Stone::Black);
    b.cells[5][4] = Some(Stone::Black);
    b.cells[4][3] = Some(Stone::Black);
    b
}

fn go_setup_capture() -> GoBoard {
    let mut b = GoBoard::new();
    b.cells[2][2] = Some(Stone::White);
    b.cells[2][3] = Some(Stone::White);
    b.cells[1][2] = Some(Stone::Black);
    b.cells[1][3] = Some(Stone::Black);
    b.cells[2][1] = Some(Stone::Black);
    b.cells[3][2] = Some(Stone::Black);
    b.cells[3][3] = Some(Stone::Black);
    b
}

fn go_setup_escape() -> GoBoard {
    let mut b = GoBoard::new();
    b.cells[4][4] = Some(Stone::Black);
    b.cells[3][4] = Some(Stone::White);
    b.cells[5][4] = Some(Stone::White);
    b.cells[4][3] = Some(Stone::White);
    b
}

fn go_setup_two_eyes() -> GoBoard {
    let mut b = GoBoard::new();
    // Black group on the top edge needing one more stone to separate into 2 eyes.
    b.cells[0][1] = Some(Stone::Black);
    b.cells[1][0] = Some(Stone::Black);
    b.cells[1][2] = Some(Stone::Black);
    b.cells[0][3] = Some(Stone::Black);
    b.cells[1][3] = Some(Stone::Black);
    b.cells[2][0] = Some(Stone::White);
    b.cells[2][1] = Some(Stone::White);
    b.cells[2][2] = Some(Stone::White);
    b.cells[2][3] = Some(Stone::White);
    b
}

pub const GO_LESSONS: &[GoLesson] = &[
    GoLesson {
        id: "go_atari",
        title: ltext!(
            "Capture from Atari",
            "Capturar desde Atari",
            "アタリから石を取る",
            "叫吃提子"
        ),
        objective: ltext!(
            "The White stone at center has only 1 liberty left (Atari). Place Black on its last liberty to capture it!",
            "La piedra blanca central solo tiene 1 libertad (Atari). Coloca Negra en su última libertad para capturarla.",
            "中央の白石は呼吸点が残り1つ（アタリ）です。最後の呼吸点に打って取りましょう！",
            "中央白子仅剩最后一口气（叫吃），落子提掉它！"
        ),
        principle: ltext!(
            "Every stone or connected group survives on its 'liberties' (empty adjacent intersections). Remove the last liberty to capture!",
            "Cada piedra o grupo vive por sus 'libertades' (intersecciones vacías adyacentes). ¡Quita la última para capturar!",
            "石は上下左右の空き交点（呼吸点）で生きています。最後の1つを塞げば取れます！",
            "棋子依靠上下左右相邻的空交叉点（气）存活，紧光最后一口气即可提子！"
        ),
        setup: go_setup_atari,
        expected: (4, 5),
    },
    GoLesson {
        id: "go_capture_group",
        title: ltext!(
            "Capturing a Group",
            "Capturar un Grupo",
            "石の塊（グループ）を取る",
            "整块提子"
        ),
        objective: ltext!(
            "Capture BOTH connected White stones at once by closing their final shared liberty!",
            "¡Captura AMBAS piedras blancas conectadas cerrando su última libertad compartida!",
            "つながった2つの白石の最後の呼吸点を塞いで同時に取りましょう！",
            "封住相连两枚白子的最后一口气，将整块棋全部提掉！"
        ),
        principle: ltext!(
            "Connected stones of the same color share their liberties as one single group.",
            "Las piedras conectadas del mismo color comparten sus libertades como un solo grupo.",
            "縦横につながった同じ色の石は呼吸点を共有し、一体として扱われます。",
            "横向或纵向相连的同色棋子共享“气”，视为一个整体棋块。"
        ),
        setup: go_setup_capture,
        expected: (2, 4),
    },
    GoLesson {
        id: "go_escape",
        title: ltext!(
            "Escaping Atari",
            "Escapar del Atari",
            "アタリから逃げる",
            "逃出叫吃"
        ),
        objective: ltext!(
            "Your Black stone is in Atari! Extend into the empty liberty to jump from 1 liberty to 3 liberties.",
            "¡Tu piedra negra está en Atari! Extiéndete hacia la libertad vacía para ganar 3 libertades.",
            "黒石がアタリです！空いている呼吸点へ伸ばして3呼吸点に増やしましょう。",
            "你的黑子被叫吃了！向空点长出一手，从1气扩充到3气。"
        ),
        principle: ltext!(
            "When a stone is in Atari, extending it creates a stronger group with more liberties and fighting potential.",
            "Cuando una piedra está en Atari, extenderla crea un grupo más fuerte con más libertades.",
            "アタリの石を伸ばすと呼吸点が増え、戦える形になります。",
            "叫吃时长气可以增加棋块的生存空间与战斗力。"
        ),
        setup: go_setup_escape,
        expected: (4, 5),
    },
    GoLesson {
        id: "go_two_eyes",
        title: ltext!(
            "Living with Two Eyes",
            "Vivir con Dos Ojos",
            "二眼で生きる",
            "做活：两眼活棋"
        ),
        objective: ltext!(
            "Play inside your corner wall to seal two separate eyes so White can never capture your group!",
            "Juega en tu pared de la esquina para formar dos ojos separados y hacer tu grupo inmortal.",
            "隅の自分の石をつないで2つの独立した眼を作りましょう！",
            "在角部补一手分隔出两个独立真眼，让棋块永活！"
        ),
        principle: ltext!(
            "A group with TWO separate eyes can never be captured, because the opponent would commit illegal suicide trying to fill either eye.",
            "Un grupo con DOS ojos separados nunca puede ser capturado: llenar cualquiera sería suicidio ilegal.",
            "独立した2つの眼がある石は、どちらを埋めても自殺手になるため絶対に取られません。",
            "拥有两个独立真眼的棋块永远不会被提掉，因为对手无法同时填满两眼。"
        ),
        setup: go_setup_two_eyes,
        expected: (1, 1),
    },
];
