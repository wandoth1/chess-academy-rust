//! Tactics puzzles from Lichess (CC0), and the trainer that decides which one comes next.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use super::board::{parse_sq, ChessMove, PieceKind, Position};
use super::tactics::{self, Placed};
use crate::i18n::LocalizedText;
use crate::ltext;
use crate::util::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PuzzleTheme {
    MateIn1,
    MateIn2,
    HangingPiece,
    Fork,
    Pin,
    Skewer,
    DiscoveredAttack,
    CapturingDefender,
    Deflection,
    TrappedPiece,
}

impl PuzzleTheme {
    pub const ALL: [PuzzleTheme; 10] = [
        PuzzleTheme::MateIn1,
        PuzzleTheme::MateIn2,
        PuzzleTheme::HangingPiece,
        PuzzleTheme::Fork,
        PuzzleTheme::Pin,
        PuzzleTheme::Skewer,
        PuzzleTheme::DiscoveredAttack,
        PuzzleTheme::CapturingDefender,
        PuzzleTheme::Deflection,
        PuzzleTheme::TrappedPiece,
    ];

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| format!("{t:?}") == name)
    }

    pub fn label(self) -> LocalizedText {
        match self {
            PuzzleTheme::MateIn1 => ltext!("Mate in 1", "Mate en 1", "1手メイト", "一步杀"),
            PuzzleTheme::MateIn2 => ltext!("Mate in 2", "Mate en 2", "2手メイト", "两步杀"),
            PuzzleTheme::HangingPiece => {
                ltext!("Undefended piece", "Pieza indefensa", "浮き駒", "无保护的子")
            }
            PuzzleTheme::Fork => ltext!("Double attack", "Doble ataque", "両取り", "双重攻击"),
            PuzzleTheme::Pin => ltext!("Pin", "Clavada", "ピン", "牵制"),
            PuzzleTheme::Skewer => ltext!("Skewer", "Pincho", "串刺し", "串击"),
            PuzzleTheme::DiscoveredAttack => {
                ltext!("Discovered attack", "Ataque a la descubierta", "開き攻撃", "闪击")
            }
            PuzzleTheme::CapturingDefender => ltext!(
                "Capture the defender",
                "Capturar al defensor",
                "守り駒を取る",
                "消除保护"
            ),
            PuzzleTheme::Deflection => ltext!("Deflection", "Desviación", "そらし", "引离"),
            PuzzleTheme::TrappedPiece => {
                ltext!("Trapped piece", "Pieza atrapada", "駒の捕獲", "困子")
            }
        }
    }

    /// What to look for. Shown as the first hint and once the puzzle is solved.
    pub fn idea(self) -> LocalizedText {
        match self {
            PuzzleTheme::MateIn1 => ltext!(
                "Look at every check. One of them leaves the king without an escape.",
                "Mira todos los jaques. Uno de ellos deja al rey sin escapatoria.",
                "すべてのチェックを調べましょう。そのうちの一つでキングの逃げ場がなくなります。",
                "检查所有的将军。其中一步让王无路可逃。"
            ),
            PuzzleTheme::MateIn2 => ltext!(
                "Find a move that leaves no good answer, and mate on the next one.",
                "Busca una jugada que no deje buena respuesta y da mate en la siguiente.",
                "相手に良い応手がない手を見つけ、次の手でメイトしましょう。",
                "找到一步让对方无法应对的棋，下一步将死。"
            ),
            PuzzleTheme::HangingPiece => ltext!(
                "A piece is not properly defended. Find it and take it.",
                "Hay una pieza mal defendida. Encuéntrala y captúrala.",
                "十分に守られていない駒があります。見つけて取りましょう。",
                "有一个子没有得到足够的保护。找到它并吃掉。"
            ),
            PuzzleTheme::Fork => ltext!(
                "One piece can attack two targets at once. Only one of them can be saved.",
                "Una pieza puede atacar dos objetivos a la vez. Solo se puede salvar uno.",
                "一つの駒で二つの目標を同時に狙えます。相手が救えるのは一つだけです。",
                "用一个子同时攻击两个目标，对方只能救一个。"
            ),
            PuzzleTheme::Pin => ltext!(
                "A piece that shields a more valuable one cannot move freely. Use that.",
                "Una pieza que tapa a otra más valiosa no puede moverse con libertad. Aprovéchalo.",
                "より価値の高い駒をかばう駒は自由に動けません。それを利用しましょう。",
                "挡在更重要的子前面的棋子不能自由移动。利用这一点。"
            ),
            PuzzleTheme::Skewer => ltext!(
                "Attack a valuable piece. When it steps aside, take the one behind it.",
                "Ataca una pieza valiosa. Cuando se aparte, captura la que hay detrás.",
                "価値の高い駒を攻撃しましょう。逃げたら、後ろの駒を取ります。",
                "攻击一个重要的子。它让开后，吃掉后面的子。"
            ),
            PuzzleTheme::DiscoveredAttack => ltext!(
                "Moving one piece opens the line of another. Look for a move that does two things.",
                "Al mover una pieza se abre la línea de otra. Busca una jugada que haga dos cosas.",
                "駒を動かすと、別の駒の筋が開きます。一手で二つの狙いを持つ手を探しましょう。",
                "移动一个子会打开另一个子的线路。寻找一举两得的棋。"
            ),
            PuzzleTheme::CapturingDefender => ltext!(
                "A piece depends on a single defender. Take the defender first.",
                "Una pieza depende de un solo defensor. Captura primero al defensor.",
                "ある駒は一つの駒だけに守られています。まずその守り駒を取りましょう。",
                "某个子只有一个保护者。先吃掉这个保护者。"
            ),
            PuzzleTheme::Deflection => ltext!(
                "An enemy piece is guarding something important. Force it to leave its post.",
                "Una pieza rival vigila algo importante. Oblígala a abandonar su puesto.",
                "相手の駒が大事な場所を守っています。その駒を持ち場から離れさせましょう。",
                "对方的一个子守着重要的目标。迫使它离开岗位。"
            ),
            PuzzleTheme::TrappedPiece => ltext!(
                "An enemy piece is short of safe squares. Attack it where it cannot run.",
                "Una pieza rival se queda sin casillas seguras. Atácala donde no pueda huir.",
                "相手の駒には安全な逃げ場がほとんどありません。逃げられない所で攻撃しましょう。",
                "对方的一个子缺少安全的格子。在它无处可逃时攻击它。"
            ),
        }
    }
}

const IN_CHECK: LocalizedText = ltext!(
    "You are in check. See which moves get you out of it, and choose the best one.",
    "Estás en jaque. Mira con qué jugadas puedes salir de él y elige la mejor.",
    "チェックされています。逃れる手をすべて調べて、一番良い手を選びましょう。",
    "你正被将军。看看有哪些应将的走法，选出最好的一种。"
);
const WINNING_CAPTURE: LocalizedText = ltext!(
    "One of your captures wins material now. Look at them all.",
    "Una de tus capturas gana material ahora. Míralas todas.",
    "今、駒得になる駒取りがあります。すべて調べましょう。",
    "现在有一个吃子能得子。把所有吃子都检查一遍。"
);
const STRONG_CHECK: LocalizedText = ltext!(
    "One of your checks is strong here. Look at them all.",
    "Uno de tus jaques es fuerte aquí. Míralos todos.",
    "ここでは強いチェックがあります。すべて調べましょう。",
    "这里有一个有力的将军。把所有将军都检查一遍。"
);
const LOOK_AROUND: LocalizedText = ltext!(
    "Look at your checks, your captures and your threats, in that order.",
    "Mira tus jaques, tus capturas y tus amenazas, por ese orden.",
    "チェック、駒取り、狙いの順に調べましょう。",
    "依次检查你的将军、吃子和威胁。"
);

pub struct Puzzle {
    pub id: &'static str,
    pub theme: PuzzleTheme,
    /// Difficulty on Lichess.
    pub rating: i32,
    /// Position before the opponent's move that allows the tactic.
    pub fen: &'static str,
    /// UCI moves: the opponent's first, then the player's and the opponent's in turn.
    pub moves: Vec<&'static str>,
}

impl Puzzle {
    /// What to look for on the turn `ply` of the solution, with `pos` on the board. The idea of
    /// the theme is only right on the turn that carries it out.
    pub fn hint(&self, ply: usize, pos: &Position) -> LocalizedText {
        let Some(mv) = self.moves.get(ply).and_then(|uci| pos.find_legal_move_uci(uci)) else {
            return LOOK_AROUND;
        };
        let after = pos.make_move_unchecked(mv);
        let gives_check = after.is_in_check(after.side_to_move);
        if gives_check && after.generate_legal_moves().is_empty() {
            PuzzleTheme::MateIn1.idea()
        } else if pos.is_in_check(pos.side_to_move) {
            IN_CHECK
        } else if self.carries_out_theme(ply, pos, mv) {
            self.theme.idea()
        } else if wins_on_the_spot(pos, mv) {
            WINNING_CAPTURE
        } else if gives_check {
            STRONG_CHECK
        } else {
            LOOK_AROUND
        }
    }

    fn carries_out_theme(&self, ply: usize, pos: &Position, mv: ChessMove) -> bool {
        let after = pos.make_move_unchecked(mv);
        let victim = tactics::captured_piece(pos, mv);
        match self.theme {
            PuzzleTheme::MateIn1 | PuzzleTheme::MateIn2 => true,
            PuzzleTheme::HangingPiece => wins_on_the_spot(pos, mv),
            PuzzleTheme::Fork => tactics::is_double_attack(&after, mv.to),
            PuzzleTheme::Pin => [pos, &after].into_iter().any(|p| {
                (0..64u8)
                    .filter(|&s| p.piece_at(s).is_some_and(|x| x.color == pos.side_to_move))
                    .flat_map(|s| tactics::lined_up(p, s))
                    .any(|(front, behind)| worth(behind) > worth(front))
            }),
            PuzzleTheme::Skewer => tactics::lined_up(&after, mv.to)
                .into_iter()
                .any(|(front, behind)| worth(front) > worth(behind)),
            PuzzleTheme::DiscoveredAttack => tactics::opens_a_line(pos, mv),
            // The piece taken was guarding a square where the player captures later on.
            PuzzleTheme::CapturingDefender => victim.is_some_and(|victim| {
                self.moves.iter().skip(ply + 2).step_by(2).any(|later| {
                    later.get(2..4).and_then(parse_sq).is_some_and(|target| {
                        pos.piece_at(target).is_some_and(|p| p.color != pos.side_to_move)
                            && tactics::attacks(pos, victim.sq, target)
                    })
                })
            }),
            PuzzleTheme::Deflection => ply == 1,
            PuzzleTheme::TrappedPiece => ply == 1 && victim.is_none(),
        }
    }
}

fn wins_on_the_spot(pos: &Position, mv: ChessMove) -> bool {
    tactics::captured_piece(pos, mv).is_some()
        && tactics::exchange_gain(pos, mv) >= tactics::WORTH_TELLING
}

/// Like the value of the piece, with the king above all.
fn worth(piece: Placed) -> i32 {
    if piece.kind == PieceKind::King {
        i32::MAX
    } else {
        piece.kind.value_cp()
    }
}

/// Every puzzle in the app, grouped by theme and from easy to hard.
pub fn all_puzzles() -> &'static [Puzzle] {
    static PUZZLES: OnceLock<Vec<Puzzle>> = OnceLock::new();
    PUZZLES.get_or_init(|| {
        let mut theme = PuzzleTheme::MateIn1;
        let mut puzzles = Vec::new();
        for line in include_str!("puzzles.txt").lines().filter(|l| !l.starts_with('#')) {
            if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                theme = PuzzleTheme::from_name(name).expect("known theme");
                continue;
            }
            let fields: Vec<&str> = line.split(';').collect();
            let [id, rating, fen, moves] = fields[..] else {
                panic!("malformed puzzle: {line}");
            };
            puzzles.push(Puzzle {
                id,
                theme,
                rating: rating.parse().expect("numeric rating"),
                fen,
                moves: moves.split(' ').collect(),
            });
        }
        puzzles
    })
}

const MINUTE: u64 = 60;
const DAY: u64 = 24 * 60 * MINUTE;

/// Wait before a failed puzzle comes back: first the same day, then further apart each time it is
/// solved without help. After the last one it is considered learned.
const REVIEW_AFTER: [u64; 4] = [10 * MINUTE, DAY, 3 * DAY, 7 * DAY];

const STARTING_RATING: f32 = 900.0;
const RATING_RANGE: (f32, f32) = (400.0, 2400.0);
/// Puzzles to find the player's level quickly, before settling down.
const PROVISIONAL: usize = 15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Review {
    /// Index into `REVIEW_AFTER` of the wait it is serving.
    stage: usize,
    /// Unix time in seconds.
    due: u64,
}

impl Review {
    /// A wait longer than its stage allows means that the clock was wrong when it was noted.
    fn is_due(&self, now: u64) -> bool {
        self.due <= now || self.due > now.saturating_add(REVIEW_AFTER[self.stage])
    }
}

/// The player's level and what they have to practise again.
#[derive(Clone, Debug, PartialEq)]
pub struct Trainer {
    /// Estimated on the same scale as the puzzles.
    rating: f32,
    /// Puzzles attempted at least once.
    seen: BTreeSet<&'static str>,
    reviews: BTreeMap<&'static str, Review>,
    /// `None` mixes all themes.
    pub theme: Option<PuzzleTheme>,
}

impl Default for Trainer {
    fn default() -> Self {
        Self {
            rating: STARTING_RATING,
            seen: BTreeSet::new(),
            reviews: BTreeMap::new(),
            theme: None,
        }
    }
}

impl Trainer {
    pub fn rating(&self) -> i32 {
        self.rating.round() as i32
    }

    /// Attempted and total puzzles in a theme, or in all of them.
    pub fn progress(&self, theme: Option<PuzzleTheme>) -> (usize, usize) {
        let mut counts = (0, 0);
        for p in all_puzzles().iter().filter(|p| theme.is_none_or(|t| p.theme == t)) {
            counts.0 += usize::from(self.seen.contains(p.id));
            counts.1 += 1;
        }
        counts
    }

    /// Puzzles waiting to be learned, and how many of them are due already.
    pub fn review_counts(&self, now: u64) -> (usize, usize) {
        let due = self.reviews.values().filter(|r| r.is_due(now)).count();
        (self.reviews.len(), due)
    }

    pub fn is_review(&self, puzzle: &Puzzle) -> bool {
        self.reviews.contains_key(puzzle.id)
    }

    /// Reviews of the chosen theme still to come, and seconds until the first one.
    pub fn next_reviews(&self, now: u64) -> Option<(usize, u64)> {
        let waits: Vec<u64> = all_puzzles()
            .iter()
            .filter(|p| self.theme.is_none_or(|theme| p.theme == theme))
            .filter_map(|p| self.reviews.get(p.id))
            .map(|r| if r.is_due(now) { 0 } else { r.due - now })
            .collect();
        Some((waits.len(), *waits.iter().min()?))
    }

    /// Index of the next puzzle: reviews that are due, then new puzzles close to the player's
    /// level. `None` if there is nothing to do in the theme for now: reviewing ahead of time
    /// would not help to remember.
    pub fn next(&self, now: u64, rng: &mut Rng) -> Option<usize> {
        let in_theme =
            |p: &Puzzle| -> bool { self.theme.is_none_or(|theme| p.theme == theme) };
        let due_review = all_puzzles()
            .iter()
            .enumerate()
            .filter(|(_, p)| in_theme(p))
            .filter_map(|(i, p)| Some((self.reviews.get(p.id).filter(|r| r.is_due(now))?.due, i)))
            .min();
        if let Some((_, i)) = due_review {
            return Some(i);
        }
        let mut fresh: Vec<(i32, usize)> = all_puzzles()
            .iter()
            .enumerate()
            .filter(|(_, p)| in_theme(p) && !self.seen.contains(p.id))
            .map(|(i, p)| ((p.rating - self.rating()).abs(), i))
            .collect();
        fresh.sort_unstable();
        fresh.truncate(12);
        fresh.get(rng.gen_range(fresh.len())).map(|(_, i)| *i)
    }

    /// Notes the outcome of an attempt. `clean` means solved without mistakes or hints.
    pub fn record(&mut self, puzzle: &Puzzle, clean: bool, now: u64) {
        // Only the first meeting says something about the level.
        if self.seen.insert(puzzle.id) {
            let expected = 1.0 / (1.0 + 10f32.powf((puzzle.rating as f32 - self.rating) / 400.0));
            let k = if self.seen.len() <= PROVISIONAL { 80.0 } else { 24.0 };
            let change = k * (f32::from(u8::from(clean)) - expected);
            self.rating = (self.rating + change).clamp(RATING_RANGE.0, RATING_RANGE.1);
        }
        let stage = match (clean, self.reviews.get(puzzle.id)) {
            (false, _) => 0,
            (true, Some(review)) if !review.is_due(now) => return, // It was not time yet.
            (true, Some(review)) => review.stage + 1,
            (true, None) => return,
        };
        match REVIEW_AFTER.get(stage) {
            Some(wait) => {
                self.reviews.insert(puzzle.id, Review { stage, due: now + wait });
            }
            None => {
                self.reviews.remove(puzzle.id);
            }
        }
    }

    /// One line of text: level, theme, attempted puzzles and reviews.
    pub fn to_text(&self) -> String {
        let theme = self.theme.map_or("All".to_string(), |t| format!("{t:?}"));
        let seen: Vec<&str> = self.seen.iter().copied().collect();
        let reviews: Vec<String> =
            self.reviews.iter().map(|(id, r)| format!("{id}:{}:{}", r.stage, r.due)).collect();
        format!("{};{theme};{};{}", self.rating, seen.join(","), reviews.join(","))
    }

    /// Reads `to_text` back, skipping whatever it does not understand.
    pub fn from_text(text: &str) -> Self {
        let find = |id: &str| all_puzzles().iter().map(|p| p.id).find(|known| *known == id);
        let mut trainer = Self::default();
        let mut fields = text.split(';');
        let mut field = || fields.next().unwrap_or_default();
        if let Some(rating) = field().parse().ok().filter(|r: &f32| r.is_finite()) {
            trainer.rating = rating.clamp(RATING_RANGE.0, RATING_RANGE.1);
        }
        trainer.theme = PuzzleTheme::from_name(field());
        trainer.seen = field().split(',').filter_map(find).collect();
        for entry in field().split(',') {
            let mut parts = entry.split(':');
            let mut part = || parts.next().unwrap_or_default();
            let (id, stage, due) = (find(part()), part().parse::<usize>(), part().parse::<u64>());
            if let (Some(id), Ok(stage), Ok(due)) = (id, stage, due) {
                if stage < REVIEW_AFTER.len() {
                    trainer.seen.insert(id);
                    trainer.reviews.insert(id, Review { stage, due });
                }
            }
        }
        trainer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_mate(pos: &Position) -> bool {
        pos.generate_legal_moves().is_empty() && pos.is_in_check(pos.side_to_move)
    }

    /// The position after each move of the puzzle, starting with the one in its FEN.
    fn play_through(p: &Puzzle) -> Vec<(Position, ChessMove)> {
        let mut pos = Position::from_fen(p.fen).unwrap_or_else(|e| panic!("{}: {e}", p.id));
        let mut line = Vec::new();
        for uci in &p.moves {
            let mv = pos
                .find_legal_move_uci(uci)
                .unwrap_or_else(|| panic!("{}: {uci} is illegal", p.id));
            let next = pos.make_move_unchecked(mv);
            line.push((pos, mv));
            pos = next;
        }
        line
    }

    #[test]
    fn every_puzzle_is_playable_and_ends_with_the_player() {
        let puzzles = all_puzzles();
        assert!(puzzles.len() > 1000);
        let ids: BTreeSet<_> = puzzles.iter().map(|p| p.id).collect();
        assert_eq!(ids.len(), puzzles.len());
        for p in puzzles {
            assert!(p.id.chars().all(|c| c.is_ascii_alphanumeric()));
            assert!(p.moves.len() % 2 == 0 && p.moves.len() >= 2, "{}", p.id);
            assert_eq!(play_through(p).len(), p.moves.len());
        }
        for theme in PuzzleTheme::ALL {
            assert!(puzzles.iter().filter(|p| p.theme == theme).count() >= 90, "{theme:?}");
        }
    }

    #[test]
    fn mates_are_mates_and_the_rest_win_material() {
        let (mut winning, mut material) = (0, 0);
        for p in all_puzzles() {
            let line = play_through(p);
            let (last, mv) = line.last().unwrap();
            let end = last.make_move_unchecked(*mv);
            match p.theme {
                PuzzleTheme::MateIn1 => assert!(p.moves.len() == 2 && is_mate(&end), "{}", p.id),
                PuzzleTheme::MateIn2 => {
                    assert!(p.moves.len() == 4 && is_mate(&end), "{}", p.id);
                    // No faster mate, and no defence against this one.
                    let (start, first) = &line[1];
                    let mates = |pos: &Position| {
                        pos.generate_legal_moves()
                            .into_iter()
                            .any(|m| is_mate(&pos.make_move_unchecked(m)))
                    };
                    assert!(!mates(start), "{} has a mate in 1", p.id);
                    let after = start.make_move_unchecked(*first);
                    for answer in after.generate_legal_moves() {
                        assert!(mates(&after.make_move_unchecked(answer)), "{}", p.id);
                    }
                }
                _ => {
                    assert!(!is_mate(&end), "{}", p.id);
                    // From the first move to the last one, counting what the opponent takes
                    // meanwhile and can still take back.
                    let mut won = tactics::exchange_gain(last, *mv);
                    for (ply, (pos, m)) in line.iter().enumerate().skip(1) {
                        if ply + 1 < line.len() {
                            let sign = if ply % 2 == 1 { 1 } else { -1 };
                            won += sign * tactics::immediate_gain(pos, *m);
                        }
                    }
                    winning += usize::from(won >= tactics::WORTH_TELLING);
                    material += 1;
                    // The player captures or promotes at some point of the solution.
                    let visible = line.iter().skip(1).step_by(2).any(|(pos, m)| {
                        tactics::captured_piece(pos, *m).is_some() || m.promotion.is_some()
                    });
                    assert!(visible, "{} wins nothing", p.id);
                }
            }
        }
        // The others win back what the opponent has just taken, or get a pawn through.
        assert!(winning * 100 >= material * 97, "{winning} of {material}");
    }

    #[test]
    fn failed_puzzles_come_back_further_and_further_apart() {
        let puzzle = &all_puzzles()[0];
        let mut rng = Rng::from_seed(1);
        let mut trainer = Trainer::default();
        let mut now = 1_000_000;
        trainer.record(puzzle, false, now);
        assert_eq!(trainer.review_counts(now), (1, 0));
        assert_ne!(trainer.next(now, &mut rng), Some(0), "it must rest first");

        for wait in REVIEW_AFTER {
            assert_eq!(trainer.review_counts(now + wait - 1), (1, 0));
            now += wait;
            assert_eq!(trainer.next(now, &mut rng), Some(0));
            trainer.record(puzzle, true, now);
        }
        assert_eq!(trainer.review_counts(now + 365 * DAY), (0, 0));

        // Failing a review starts over.
        trainer.record(puzzle, false, now);
        trainer.record(puzzle, true, now + DAY);
        trainer.record(puzzle, false, now + 2 * DAY);
        assert_eq!(trainer.reviews[puzzle.id].stage, 0);
    }

    #[test]
    fn a_wrong_clock_does_not_lose_a_review() {
        let puzzle = &all_puzzles()[0];
        let mut rng = Rng::from_seed(1);
        let now = 1_700_000_000;
        let saved = format!("900;All;{0};{0}:0:{1}", puzzle.id, u64::MAX);
        let mut trainer = Trainer::from_text(&saved);
        assert_eq!(trainer.next(now, &mut rng), Some(0));
        // Noted with the clock ten years ahead.
        trainer.record(puzzle, false, now + 3_650 * DAY);
        assert_eq!(trainer.review_counts(now), (1, 1));
        trainer.record(puzzle, true, now);
        assert_eq!(trainer.review_counts(now), (1, 0));
        assert_eq!(trainer.review_counts(now + DAY), (1, 1));
    }

    #[test]
    fn hints_are_true_on_every_turn() {
        let mut on_theme = BTreeMap::new();
        for p in all_puzzles() {
            let mut shown = false;
            for (ply, (pos, mv)) in play_through(p).into_iter().enumerate().skip(1).step_by(2) {
                let hint = p.hint(ply, &pos).en;
                let captures = pos.piece_at(mv.to).is_some() || mv.is_en_passant;
                let after = pos.make_move_unchecked(mv);
                shown |= hint == p.theme.idea().en;
                assert_eq!(hint == PuzzleTheme::MateIn1.idea().en, is_mate(&after), "{}", p.id);
                if is_mate(&after) {
                    continue;
                }
                assert_eq!(hint == IN_CHECK.en, pos.is_in_check(pos.side_to_move), "{}", p.id);
                let talks_of_captures = [
                    PuzzleTheme::HangingPiece.idea().en,
                    PuzzleTheme::CapturingDefender.idea().en,
                    WINNING_CAPTURE.en,
                ];
                assert!(!talks_of_captures.contains(&hint) || captures, "{} {ply}: {hint}", p.id);
                assert!(hint != STRONG_CHECK.en || after.is_in_check(after.side_to_move));
            }
            let (yes, all) = on_theme.entry(format!("{:?}", p.theme)).or_insert((0, 0));
            *yes += usize::from(shown);
            *all += 1;
        }
        println!("{on_theme:?}");
        for (theme, (yes, all)) in on_theme {
            assert!(yes * 10 >= all * 8, "the idea of {theme} shows up only in {yes} of {all}");
        }
    }

    #[test]
    fn the_level_follows_the_player() {
        // A player who solves exactly what is below their strength ends up near it.
        for strength in [900, 1300, 1700] {
            let mut rng = Rng::from_seed(strength as u64);
            let mut trainer = Trainer::default();
            for _ in 0..150 {
                let p = &all_puzzles()[trainer.next(0, &mut rng).unwrap()];
                trainer.record(p, p.rating <= strength, 0);
            }
            let level = trainer.rating();
            assert!((level - strength).abs() < 150, "{strength} estimated as {level}");
        }
    }

    #[test]
    fn a_theme_can_be_finished() {
        let mut rng = Rng::from_seed(3);
        let mut trainer = Trainer { theme: Some(PuzzleTheme::Skewer), ..Default::default() };
        let total = trainer.progress(trainer.theme).1;
        for done in 0..total {
            assert_eq!(trainer.progress(trainer.theme).0, done);
            let p = &all_puzzles()[trainer.next(0, &mut rng).unwrap()];
            assert_eq!(p.theme, PuzzleTheme::Skewer);
            trainer.record(p, true, 0);
        }
        assert_eq!(trainer.next(0, &mut rng), None);
        assert_eq!(trainer.next_reviews(0), None);

        // What is left to review waits for its time, even with nothing else to do.
        let missed = all_puzzles().iter().find(|p| p.theme == PuzzleTheme::Skewer).unwrap();
        trainer.record(missed, false, 1_000);
        assert_eq!(trainer.next(1_000, &mut rng), None);
        assert_eq!(trainer.next_reviews(1_000), Some((1, REVIEW_AFTER[0])));
        trainer.record(missed, true, 1_001);
        assert_eq!(trainer.reviews[missed.id].stage, 0, "a review ahead of time counts for nothing");
        assert!(trainer.next(1_000 + REVIEW_AFTER[0], &mut rng).is_some());
        trainer.theme = None;
        assert!(trainer.next(0, &mut rng).is_some());
    }

    #[test]
    fn progress_survives_being_saved() {
        let mut trainer = Trainer { theme: Some(PuzzleTheme::Pin), ..Default::default() };
        for (i, p) in all_puzzles().iter().step_by(40).enumerate() {
            trainer.record(p, i % 3 != 0, 1_700_000_000 + i as u64);
        }
        assert_eq!(Trainer::from_text(&trainer.to_text()), trainer);
        assert_eq!(Trainer::from_text(&Trainer::default().to_text()), Trainer::default());
        for garbage in ["", ";;;", "NaN;Nope;x,y;a:b:c,:::,", "inf"] {
            assert_eq!(Trainer::from_text(garbage), Trainer::default(), "{garbage}");
        }
    }

    #[test]
    fn no_promotion_is_left_ambiguous() {
        // The app asks which piece to promote to; the solution must always say it.
        for p in all_puzzles() {
            for (pos, mv) in play_through(p) {
                let pawn = pos.piece_at(mv.from).is_some_and(|x| x.kind == PieceKind::Pawn);
                assert_eq!(mv.promotion.is_some(), pawn && matches!(mv.to / 8, 0 | 7), "{}", p.id);
            }
        }
    }
}
