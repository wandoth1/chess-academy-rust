//! Monte Carlo evaluation: plays a position out with random moves and counts who wins.

use super::{GoBoard, Stone, GO_KOMI, GO_SIZE};
use crate::util::Rng;

const N: usize = GO_SIZE * GO_SIZE;
const MAX_MOVES: usize = 2 * N;

const EMPTY: u8 = 0;
const BLACK: u8 = 1;
const WHITE: u8 = 2;

/// `NEIGHBORS[p]` lists the points next to `p`; unused slots hold `N`.
const NEIGHBORS: [[usize; 4]; N] = {
    let mut table = [[N; 4]; N];
    let mut p = 0;
    while p < N {
        let (r, c) = (p / GO_SIZE, p % GO_SIZE);
        let mut n = 0;
        if r > 0 {
            table[p][n] = p - GO_SIZE;
            n += 1;
        }
        if r + 1 < GO_SIZE {
            table[p][n] = p + GO_SIZE;
            n += 1;
        }
        if c > 0 {
            table[p][n] = p - 1;
            n += 1;
        }
        if c + 1 < GO_SIZE {
            table[p][n] = p + 1;
        }
        p += 1;
    }
    table
};

fn neighbors(p: usize) -> impl Iterator<Item = usize> {
    NEIGHBORS[p].into_iter().take_while(|&n| n < N)
}

struct FastBoard {
    cells: [u8; N],
    turn: u8,
    ko: usize,
}

impl FastBoard {
    fn new(board: &GoBoard) -> Self {
        let mut cells = [EMPTY; N];
        for (p, cell) in cells.iter_mut().enumerate() {
            *cell = match board.cells[p / GO_SIZE][p % GO_SIZE] {
                None => EMPTY,
                Some(Stone::Black) => BLACK,
                Some(Stone::White) => WHITE,
            };
        }
        Self {
            cells,
            turn: if board.turn == Stone::Black { BLACK } else { WHITE },
            ko: board.ko_point.map_or(N, |(r, c)| r * GO_SIZE + c),
        }
    }

    /// Collects the group at `start` into `group`; returns its size and whether it has a liberty.
    fn group(&self, start: usize, group: &mut [usize; N]) -> (usize, bool) {
        let color = self.cells[start];
        let mut seen = [false; N];
        let mut len = 1;
        let mut next = 0;
        let mut alive = false;
        group[0] = start;
        seen[start] = true;
        while next < len {
            for n in neighbors(group[next]) {
                if self.cells[n] == EMPTY {
                    alive = true;
                } else if self.cells[n] == color && !seen[n] {
                    seen[n] = true;
                    group[len] = n;
                    len += 1;
                }
            }
            next += 1;
        }
        (len, alive)
    }

    fn is_own_eye(&self, p: usize) -> bool {
        neighbors(p).all(|n| self.cells[n] == self.turn)
    }

    /// Plays at `p` if legal.
    fn play(&mut self, p: usize) -> bool {
        if self.cells[p] != EMPTY || p == self.ko {
            return false;
        }
        let (me, enemy) = (self.turn, BLACK + WHITE - self.turn);
        let mut group = [0; N];
        let mut captured = 0;
        let mut last_captured = N;
        self.cells[p] = me;
        for n in neighbors(p) {
            if self.cells[n] == enemy {
                let (len, alive) = self.group(n, &mut group);
                if !alive {
                    for &stone in &group[..len] {
                        self.cells[stone] = EMPTY;
                    }
                    captured += len;
                    last_captured = n;
                }
            }
        }
        if captured == 0 && neighbors(p).all(|n| self.cells[n] != EMPTY) && !self.group(p, &mut group).1 {
            self.cells[p] = EMPTY;
            return false;
        }
        // Ko: a lone stone that captured one stone and whose only liberty is the captured point.
        let boxed_in = neighbors(p).all(|n| n == last_captured || self.cells[n] == enemy);
        self.ko = if captured == 1 && boxed_in { last_captured } else { N };
        self.turn = enemy;
        true
    }

    fn play_out(mut self, rng: &mut Rng) -> Stone {
        let mut passes = 0;
        for _ in 0..MAX_MOVES {
            // Try the points in a random cyclic order (the stride is coprime with 81).
            const STRIDES: [usize; 6] = [1, 2, 4, 5, 7, 8];
            let start = rng.gen_range(N);
            let stride = STRIDES[rng.gen_range(STRIDES.len())] + 9 * rng.gen_range(9);
            let moved = (0..N)
                .map(|i| (start + i * stride) % N)
                .any(|p| self.cells[p] == EMPTY && !self.is_own_eye(p) && self.play(p));
            if moved {
                passes = 0;
            } else {
                passes += 1;
                self.turn = BLACK + WHITE - self.turn;
                self.ko = N;
                if passes == 2 {
                    break;
                }
            }
        }
        self.winner()
    }

    fn winner(&self) -> Stone {
        let owns = |p: usize, color: u8| {
            self.cells[p] == color
                || (self.cells[p] == EMPTY && neighbors(p).all(|n| self.cells[n] == color))
        };
        let black = (0..N).filter(|&p| owns(p, BLACK)).count() as f32;
        let white = (0..N).filter(|&p| owns(p, WHITE)).count() as f32;
        if black > white + GO_KOMI {
            Stone::Black
        } else {
            Stone::White
        }
    }
}

/// How many of `games` random games starting from `board` are won by `color`.
pub(super) fn wins(board: &GoBoard, color: Stone, games: usize, rng: &mut Rng) -> usize {
    (0..games)
        .filter(|_| FastBoard::new(board).play_out(rng) == color)
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fast rules must agree with the real ones on every point, throughout random games.
    #[test]
    fn fast_rules_match_the_real_board() {
        let mut rng = Rng::from_seed(7);
        for _ in 0..20 {
            let mut board = GoBoard::new();
            for _ in 0..120 {
                let mut legal = Vec::new();
                for p in 0..N {
                    let mut fast = FastBoard::new(&board);
                    let played = board.play(p / GO_SIZE, p % GO_SIZE);
                    assert_eq!(fast.play(p), played.is_ok(), "point {p}\n{board:?}");
                    if let Ok(next) = played {
                        let expected = FastBoard::new(&next);
                        assert_eq!(fast.cells, expected.cells);
                        assert_eq!((fast.turn, fast.ko), (expected.turn, expected.ko));
                        legal.push(next);
                    }
                }
                if legal.is_empty() {
                    break;
                }
                board = legal.swap_remove(rng.gen_range(legal.len()));
            }
        }
    }
}
