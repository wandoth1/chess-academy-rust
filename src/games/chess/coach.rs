use crate::games::chess::ai::{self, SearchResult};
use crate::games::chess::board::{
    localize_san, parse_sq, sq_file, sq_rank, ChessMove, Color, PieceKind, Position, CASTLE_BK,
    CASTLE_BQ, CASTLE_WK, CASTLE_WQ,
};
use crate::games::chess::reasons::{Blame, Reason};
use crate::games::chess::tactics::{self, Tactic};
use crate::i18n::{Lang, LocalizedText, UiText};
use crate::ltext;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveQuality {
    Book,
    Best,
    Good,
    Inaccuracy,
    Mistake,
    Blunder,
}

impl MoveQuality {
    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            MoveQuality::Book => UiText::QUALITY_BOOK.get(lang),
            MoveQuality::Best => UiText::QUALITY_BEST.get(lang),
            MoveQuality::Good => UiText::QUALITY_GOOD.get(lang),
            MoveQuality::Inaccuracy => UiText::QUALITY_INACCURACY.get(lang),
            MoveQuality::Mistake => UiText::QUALITY_MISTAKE.get(lang),
            MoveQuality::Blunder => UiText::QUALITY_BLUNDER.get(lang),
        }
    }
}

pub struct OpeningInfo {
    pub moves: &'static [&'static str],
    pub name: LocalizedText,
    pub idea: LocalizedText,
}

pub const OPENING_BOOK: &[OpeningInfo] = &[
    OpeningInfo {
        moves: &["e2e4", "e7e5", "g1f3", "b8c6", "f1c4"],
        name: ltext!("Italian Game", "Apertura Italiana", "イタリアンゲーム", "意大利开局"),
        idea: ltext!(
            "Develop quickly and aim your bishop directly at f7, the weakest square in Black's camp.",
            "Desarrolla rápido y apunta con el alfil a f7, la casilla más débil de las Negras.",
            "素早く展開し、黒の弱点f7をビショップで狙います。",
            "快速出子，用象直指黑方最薄弱的f7格。"
        ),
    },
    OpeningInfo {
        moves: &["e2e4", "e7e5", "g1f3", "b8c6", "f1b5"],
        name: ltext!("Ruy Lopez (Spanish Opening)", "Ruy López (Apertura Española)", "ルイ・ロペス", "西班牙开局"),
        idea: ltext!(
            "Put long-term pressure on the c6 knight defending e5 and fight for the center.",
            "Presiona a largo plazo el caballo de c6 que defiende e5 y lucha por el centro.",
            "e5を守るc6のナイトに圧力をかけ、中央の主導権を握ります。",
            "向保护e5的c6马施压，长期争夺中心控制权。"
        ),
    },
    OpeningInfo {
        moves: &["e2e4", "c7c5"],
        name: ltext!("Sicilian Defense", "Defensa Siciliana", "シシリアン・ディフェンス", "西西里防御"),
        idea: ltext!(
            "Black fights for the center asymmetrically with the c-pawn, creating sharp winning chances.",
            "Las Negras luchan por el centro de forma asimétrica con el peón c buscando contrajuego.",
            "cポーンで非対称に中央を争い、鋭い反撃を狙います。",
            "黑方用c兵不对称争夺中心，追求积极反击。"
        ),
    },
    OpeningInfo {
        moves: &["e2e4", "e7e6"],
        name: ltext!("French Defense", "Defensa Francesa", "フレンチ・ディフェンス", "法兰西防御"),
        idea: ltext!(
            "Prepare ...d5 solidly to challenge White's center pawn chain.",
            "Prepara ...d5 de forma sólida para desafiar la cadena de peones blanca.",
            "堅実に...d5を準備し、白の中央ポーンに挑みます。",
            "稳健准备...d5，挑战白方中心兵链。"
        ),
    },
    OpeningInfo {
        moves: &["e2e4", "c7c6"],
        name: ltext!("Caro-Kann Defense", "Defensa Caro-Kann", "カロ・カン・ディフェンス", "卡罗-康防御"),
        idea: ltext!(
            "A rock-solid defense preparing ...d5 while keeping the light-squared bishop free.",
            "Una defensa muy sólida que prepara ...d5 manteniendo libre el alfil de casillas claras.",
            "白マスビショップの道を塞がずに...d5を準備する堅固な防御。",
            "非常稳固的防御，准备...d5同时保留白格象的通道。"
        ),
    },
    OpeningInfo {
        moves: &["d2d4", "d7d5", "c2c4"],
        name: ltext!("Queen's Gambit", "Gambito de Dama", "クイーンズ・ギャンビット", "后翼弃兵"),
        idea: ltext!(
            "Offer a wing pawn to deflect Black's d5 pawn and seize dominant central space.",
            "Ofrece un peón lateral para desviar el peón d5 y dominar el centro.",
            "端のポーンを差し出してd5のポーンを逸らし、中央を制圧します。",
            "弃掉翼兵调走d5兵，抢占强大的中心空间。"
        ),
    },
    OpeningInfo {
        moves: &["d2d4", "d7d5", "c1f4"],
        name: ltext!("London System", "Sistema Londres", "ロンドン・システム", "伦敦体系"),
        idea: ltext!(
            "A reliable opening setup: bring the dark-squared bishop outside the pawn chain early.",
            "Un esquema fiable: saca el alfil de casillas oscuras fuera de la cadena de peones pronto.",
            "ポーンの壁の前に黒マスビショップを外へ出す、扱いやすい定跡。",
            "可靠易学的布局：尽早把黑格象放在兵链之外。"
        ),
    },
    OpeningInfo {
        moves: &["d2d4", "g8f6", "c2c4", "g7g6"],
        name: ltext!("King's Indian Defense", "Defensa India de Rey", "キングス・インディアン", "古印度防御"),
        idea: ltext!(
            "Let White build a center temporarily, then strike back with a kingside attack.",
            "Deja que Blancas formen el centro para luego contraatacar en el flanco de rey.",
            "一旦白に中央を任せ、後からキング側への反撃を狙います。",
            "先让白方占据中心，随后发起凌厉的王翼反击。"
        ),
    },
    OpeningInfo {
        moves: &["e2e4", "e7e5", "g1f3", "b8c6", "d2d4"],
        name: ltext!("Scotch Game", "Apertura Escocesa", "スコッチ・ゲーム", "苏格兰开局"),
        idea: ltext!(
            "Open the center immediately to maximize piece activity and diagonal lines.",
            "Abre el centro de inmediato para maximizar la actividad de piezas y diagonales.",
            "早めに中央を開いて、駒と斜線の働きを最大化します。",
            "立即打开中心，最大化子力活跃度和斜线空间。"
        ),
    },
    OpeningInfo {
        moves: &["e2e4", "e7e5", "g1f3", "g8f6"],
        name: ltext!("Petrov's Defense", "Defensa Petrov", "ペトロフ・ディフェンス", "俄罗斯防御"),
        idea: ltext!(
            "Counter-attack White's e4 pawn right away for an active, symmetrical game.",
            "Contraataca el peón de e4 de inmediato buscando una partida equilibrada.",
            "白のe4ポーンを即座にカウンター攻撃する積極的な防御。",
            "立即反击白方e4兵，寻求均衡积极的局面。"
        ),
    },
    OpeningInfo {
        moves: &["e2e4", "d7d5"],
        name: ltext!("Scandinavian Defense", "Defensa Escandinava", "スカンジナビアン", "斯堪的纳维亚防御"),
        idea: ltext!(
            "Challenge White's center on move one and open files quickly.",
            "Desafía el centro blanco desde la primera jugada abriendo líneas rápido.",
            "初手から白の中央に挑み、素早く盤面を開きます。",
            "第一手就挑战白方中心，快速打开局面。"
        ),
    },
    OpeningInfo {
        moves: &["c2c4"],
        name: ltext!("English Opening", "Apertura Inglesa", "イングリッシュ・オープニング", "英国式开局"),
        idea: ltext!(
            "Control the critical d5 square from the flank while keeping center options flexible.",
            "Controla la casilla clave d5 desde el flanco manteniendo flexibilidad central.",
            "側面から重要マスd5を牽制し、柔軟に中央を組み立てます。",
            "从侧翼控制关键格d5，保持中心布局的灵活性。"
        ),
    },
];

pub struct MatchedOpening {
    pub name: LocalizedText,
    pub idea: LocalizedText,
    pub next_book_uci: Option<&'static str>,
}

/// Returns the deepest matching opening from the played UCI move list.
pub fn recognize_opening(played_uci: &[String]) -> Option<MatchedOpening> {
    let mut best: Option<&OpeningInfo> = None;
    for entry in OPENING_BOOK {
        if played_uci.len() >= entry.moves.len() {
            let matches = entry
                .moves
                .iter()
                .zip(played_uci.iter())
                .all(|(a, b)| *a == b.as_str());
            if matches && best.is_none_or(|b| entry.moves.len() > b.moves.len()) {
                best = Some(entry);
            }
        }
    }

    if let Some(info) = best {
        // Check if any opening extends this sequence for a book suggestion.
        let next_book_uci = OPENING_BOOK
            .iter()
            .filter(|e| e.moves.len() > played_uci.len())
            .find(|e| {
                played_uci
                    .iter()
                    .zip(e.moves.iter())
                    .all(|(a, b)| a.as_str() == *b)
            })
            .map(|e| e.moves[played_uci.len()]);
        return Some(MatchedOpening {
            name: info.name,
            idea: info.idea,
            next_book_uci,
        });
    }

    // Still in opening prefix before a full name matches? Offer a book nudge.
    let prefix_match = OPENING_BOOK.iter().find(|e| {
        e.moves.len() > played_uci.len()
            && played_uci
                .iter()
                .zip(e.moves.iter())
                .all(|(a, b)| a.as_str() == *b)
    });
    if let Some(info) = prefix_match {
        if !played_uci.is_empty() {
            return Some(MatchedOpening {
                name: info.name,
                idea: info.idea,
                next_book_uci: Some(info.moves[played_uci.len()]),
            });
        }
    }
    None
}

/// The move the coach would have played.
#[derive(Clone, Debug)]
pub struct BetterMove {
    pub san: String,
    pub from: u8,
    pub to: u8,
}

#[derive(Clone, Debug)]
pub struct CoachFeedback {
    pub quality: MoveQuality,
    pub reason: Reason,
    /// Set only for errors.
    pub better: Option<BetterMove>,
}

impl CoachFeedback {
    pub fn message(&self, lang: Lang) -> String {
        let reason = self.reason.text(lang);
        let Some(better) = self.better.as_ref().filter(|_| !self.reason.names_better_move()) else {
            return reason;
        };
        let san = localize_san(&better.san, lang);
        match lang {
            Lang::En => format!("{reason} Better was {san}."),
            Lang::Es => format!("{reason} Era mejor {san}."),
            Lang::Ja => format!("{reason}{san} の方が良い手でした。"),
            Lang::Zh => format!("{reason}更好的走法是{san}。"),
        }
    }
}

/// How deep the coach looks, counting the player's move. Enough to see the opponent's forks and
/// mates in two. The time limit only matters on slow computers.
const COACH_DEPTH: i32 = 4;
const COACH_TIME_MS: u64 = 1_500;

/// Beyond this score the game is decided, and differences no longer tell good moves from bad.
const DECIDED_CP: i32 = 1_000;

/// Grades a player's move and finds out why. `played_uci_history` ends with the move itself.
/// Takes a noticeable fraction of a second: call it from a background thread.
pub fn evaluate_player_move(
    pos_before: &Position,
    played: ChessMove,
    played_uci_history: &[String],
) -> CoachFeedback {
    let after = pos_before.make_move_unchecked(played);

    let in_book = OPENING_BOOK.iter().any(|entry| {
        played_uci_history.len() <= entry.moves.len()
            && played_uci_history
                .iter()
                .zip(entry.moves.iter())
                .all(|(a, b)| a.as_str() == *b)
    });
    if in_book {
        return CoachFeedback {
            quality: MoveQuality::Book,
            reason: Reason::General(describe_move_principle(pos_before, played, &after)),
            better: None,
        };
    }

    let best = ai::analyze_position(pos_before, COACH_DEPTH, COACH_TIME_MS);
    // Same horizon for both moves, so that their scores can be compared.
    let reply = ai::analyze_position(&after, (best.depth - 1).max(1), COACH_TIME_MS);
    let quality = grade(&best, played, -reply.score_cp);

    if matches!(quality, MoveQuality::Best | MoveQuality::Good) {
        return CoachFeedback {
            quality,
            reason: explain_success(pos_before, played, played_uci_history, &after, &reply),
            better: None,
        };
    }
    CoachFeedback {
        quality,
        reason: explain_error(pos_before, played, &after, &best, &reply, quality),
        better: best.best_move.map(|m| BetterMove {
            san: pos_before.move_to_san(m),
            from: m.from,
            to: m.to,
        }),
    }
}

fn grade(best: &SearchResult, played: ChessMove, after_score: i32) -> MoveQuality {
    if best.best_move == Some(played) {
        return MoveQuality::Best;
    }
    let clamp = |cp: i32| cp.clamp(-DECIDED_CP, DECIDED_CP);
    let by_score = match clamp(best.score_cp) - clamp(after_score) {
        ..=15 => MoveQuality::Best,
        16..=60 => MoveQuality::Good,
        61..=140 => MoveQuality::Inaccuracy,
        141..=280 => MoveQuality::Mistake,
        _ => MoveQuality::Blunder,
    };
    let missed_mate = ai::mate_in(best.score_cp).is_some() && ai::mate_in(after_score).is_none();
    let walked_into_mate =
        ai::mate_in(-after_score).is_some() && ai::mate_in(-best.score_cp).is_none();
    match by_score {
        _ if walked_into_mate => MoveQuality::Blunder,
        MoveQuality::Best | MoveQuality::Good if missed_mate => MoveQuality::Inaccuracy,
        other => other,
    }
}

fn explain_success(
    before: &Position,
    played: ChessMove,
    history: &[String],
    after: &Position,
    reply: &SearchResult,
) -> Reason {
    if reply.best_move.is_none() && after.is_in_check(after.side_to_move) {
        return Reason::ForcesMate { moves: 0 };
    }
    if let Some(moves) = ai::mate_in(-reply.score_cp) {
        return Reason::ForcesMate { moves };
    }
    // Taking back a piece that has just captured is not a discovery worth celebrating.
    let opponent_went_to = history
        .len()
        .checked_sub(2)
        .and_then(|i| history[i].get(2..4))
        .and_then(parse_sq);
    if opponent_went_to != Some(played.to) {
        if let Some(tactic) = tactics::find_tactic(before, played) {
            return Reason::Plays(tactic);
        }
    }
    Reason::General(describe_move_principle(before, played, after))
}

fn explain_error(
    before: &Position,
    played: ChessMove,
    after: &Position,
    best: &SearchResult,
    reply: &SearchResult,
    quality: MoveQuality,
) -> Reason {
    if let (Some(moves), Some(mv)) = (ai::mate_in(reply.score_cp), reply.best_move) {
        return Reason::AllowsMate { moves, san: after.move_to_san(mv) };
    }
    if let (Some(moves), Some(mv)) = (ai::mate_in(best.score_cp), best.best_move) {
        return Reason::MissedMate { moves, san: before.move_to_san(mv) };
    }

    let allowed = || explain_reply(before, played, after, reply.best_move?);
    let missed = || {
        let mv = best.best_move?;
        let tactic = tactics::find_tactic(before, mv)?;
        Some(Reason::Missed { san: before.move_to_san(mv), tactic })
    };
    // Start with whatever accounts for most of the difference: what the move gives away or what
    // it passes up.
    let now = ai::evaluate(before);
    let given_away = now + reply.score_cp;
    let passed_up = best.score_cp - now;
    let concrete = if passed_up > given_away {
        missed().or_else(allowed)
    } else {
        allowed().or_else(missed)
    };
    concrete.unwrap_or_else(|| {
        let mover = before.side_to_move;
        if !played.is_castle && can_castle_later(before, mover) && !can_castle_later(after, mover) {
            return Reason::General(LOSES_CASTLING);
        }
        Reason::General(describe_error(quality))
    })
}

/// Explains how the opponent's best `reply` wins material, if it does.
fn explain_reply(
    before: &Position,
    played: ChessMove,
    after: &Position,
    reply: ChessMove,
) -> Option<Reason> {
    let tactic = tactics::find_tactic(after, reply)?;
    let Tactic::Capture { by, victim, defended } = tactic else {
        return Some(Reason::Allows { san: after.move_to_san(reply), tactic });
    };
    let won = tactics::captured_piece(before, played).map(|p| p.kind);
    let net = tactics::exchange_gain(after, reply) - won.map_or(0, |k| k.value_cp());
    if net < tactics::WORTH_TELLING {
        return None; // An even trade: the problem lies elsewhere.
    }
    let blame = if let Some(won) = won {
        Blame::BadTrade { won }
    } else if victim.sq == played.to {
        Blame::Moved
    } else if was_in_danger(before, victim.sq) {
        Blame::StillInDanger
    } else if tactics::attacks(before, played.from, victim.sq) && !defended {
        Blame::Unguarded { defender: before.piece_at(played.from)?.kind }
    } else {
        Blame::Exposed
    };
    Some(Reason::Loses { by, victim, defended, blame })
}

/// Whether the opponent could already win the piece on `sq` before the player moved.
fn was_in_danger(before: &Position, sq: u8) -> bool {
    if before.is_in_check(before.side_to_move) {
        return false; // Passing is meaningless here: the check had to be answered.
    }
    let mut passed = before.clone();
    passed.side_to_move = before.side_to_move.opposite();
    passed.en_passant = None;
    passed
        .generate_legal_moves()
        .into_iter()
        .any(|m| m.to == sq && tactics::exchange_gain(&passed, m) >= tactics::WORTH_TELLING)
}

fn can_castle_later(pos: &Position, color: Color) -> bool {
    let rights = match color {
        Color::White => CASTLE_WK | CASTLE_WQ,
        Color::Black => CASTLE_BK | CASTLE_BQ,
    };
    pos.castling & rights != 0
}

const LOSES_CASTLING: LocalizedText = ltext!(
    "You give up the right to castle, the easiest way to keep your king safe.",
    "Pierdes el derecho a enrocar, la forma más sencilla de proteger a tu rey.",
    "キングを守る一番簡単な方法、キャスリングの権利を失います。",
    "你失去了王车易位的权利，而这是保护王最简单的方法。"
);

fn describe_error(quality: MoveQuality) -> LocalizedText {
    match quality {
        MoveQuality::Inaccuracy => ltext!(
            "Playable, but there was something more useful.",
            "Se puede jugar, pero había algo más útil.",
            "悪くはありませんが、もっと良い手がありました。",
            "可以走，但有更有用的走法。"
        ),
        MoveQuality::Mistake => ltext!(
            "This move makes your position clearly worse. Before moving, check what your opponent can reply.",
            "Esta jugada empeora claramente tu posición. Antes de mover, mira qué puede responder tu rival.",
            "この手で形勢がはっきり悪くなりました。指す前に相手の応手を確認しましょう。",
            "这步棋明显使局面变差。走棋前先看看对手能如何应对。"
        ),
        _ => ltext!(
            "This move loses a lot. Before moving, look at every capture and check your opponent has.",
            "Esta jugada pierde mucho. Antes de mover, mira todas las capturas y jaques que tiene tu rival.",
            "この手は大きな損失です。指す前に、相手の駒取りとチェックをすべて確認しましょう。",
            "这步棋损失很大。走棋前请检查对手所有的吃子和将军。"
        ),
    }
}

fn describe_move_principle(pos_before: &Position, mv: ChessMove, after: &Position) -> LocalizedText {
    let kind = pos_before.piece_at(mv.from).map(|p| p.kind);
    let is_capture = tactics::captured_piece(pos_before, mv).is_some();
    let gives_check = after.is_in_check(after.side_to_move);
    if mv.is_castle {
        return ltext!(
            "Great king safety! Castling tucks the king away and activates the rook.",
            "¡Excelente seguridad del rey! El enroque resguarda al rey y activa la torre.",
            "素晴らしい玉の安全確保！キャスリングで玉を守りつつルークを活性化しました。",
            "极佳的王安全意识！王车易位既保护了王，又激活了车。"
        );
    }
    if gives_check {
        return ltext!(
            "Strong forcing check! The opponent must respond to the king threat immediately.",
            "¡Jaque directo! El rival debe responder de inmediato a la amenaza al rey.",
            "鋭いチェック！相手は玉の危険にすぐ対処しなければなりません。",
            "有力的将军！对手必须立刻应对对王的威胁。"
        );
    }
    if mv.promotion.is_some() {
        return ltext!(
            "Pawn promoted! You converted a passed pawn into a decisive material advantage.",
            "¡Promoción de peón! Convertiste un peón pasado en una gran ventaja material.",
            "昇格成功！通過ポーンを大きな戦力に変えました。",
            "兵成功升变！你将通路兵转化为决定性优势。"
        );
    }
    if is_capture {
        return ltext!(
            "Active capture! Always check whether the recaptured square is well defended.",
            "¡Captura activa! Comprueba siempre si la casilla queda bien defendida.",
            "積極的な駒取り！取った後のマスが守られているか確認しましょう。",
            "积极吃子！请务必确认吃子后的格子是否受保护。"
        );
    }

    let to_f = sq_file(mv.to);
    let to_r = sq_rank(mv.to);
    let in_center = (2..=5).contains(&to_f) && (2..=5).contains(&to_r);

    match kind {
        Some(PieceKind::Pawn) if in_center => ltext!(
            "Good central space! Pawns in the center restrict enemy pieces and open diagonals.",
            "¡Buen control central! Los peones en el centro limitan al rival y abren diagonales.",
            "中央の空間確保！中央のポーンは相手の駒を制限し、斜線を開きます。",
            "良好的中心控制！中心兵能限制对手并打开斜线。"
        ),
        Some(PieceKind::Knight | PieceKind::Bishop)
            if pos_before.fullmove_number <= 10 && leaves_back_rank(pos_before, mv) => ltext!(
            "Solid piece development! Bring minor pieces into the game before launching attacks.",
            "¡Buen desarrollo! Activa las piezas menores antes de lanzar un ataque.",
            "堅実な駒組み！攻撃の前にまず軽い駒（ナイト・ビショップ）を展開しましょう。",
            "稳健出子！发起进攻前先把轻子投入战斗。"
        ),
        Some(PieceKind::Rook) if file_free_of_own_pawns(pos_before, mv) => ltext!(
            "Good rook activity! Rooks belong on open or half-open files.",
            "¡Buena actividad de torre! Las torres brillan en columnas abiertas o semiabiertas.",
            "ルークの活性化！ルークは開いた縦筋で最も働きます。",
            "车位积极！车最适合放在开放线或半开放线上。"
        ),
        _ => ltext!(
            "Solid move. Keep aiming for center control, piece harmony, and king safety.",
            "Jugada sólida. Sigue buscando control del centro, armonía y seguridad del rey.",
            "堅実な一手。中央制圧・駒の連携・玉の安全を意識しましょう。",
            "稳健的一步。继续关注中心控制、子力协调与王的安全。"
        ),
    }
}

fn leaves_back_rank(pos: &Position, mv: ChessMove) -> bool {
    let back = if pos.side_to_move == Color::White { 0 } else { 7 };
    sq_rank(mv.from) == back && sq_rank(mv.to) != back
}

/// True when a rook move lands on an open or half-open file.
fn file_free_of_own_pawns(pos: &Position, mv: ChessMove) -> bool {
    (0..64u8).filter(|&s| sq_file(s) == sq_file(mv.to)).all(|s| {
        pos.piece_at(s)
            .is_none_or(|p| p.kind != PieceKind::Pawn || p.color != pos.side_to_move)
    })
}

/// Returns squares holding `color`'s pieces that are attacked by the opponent and undefended.
pub fn find_hanging_squares(pos: &Position, color: Color) -> Vec<u8> {
    let enemy = color.opposite();
    let mut hanging = Vec::new();
    for sq in 0..64u8 {
        let Some(p) = pos.piece_at(sq) else {
            continue;
        };
        if p.color != color || p.kind == PieceKind::King {
            continue;
        }
        let attacked = pos.square_attacked_by(sq, enemy);
        if !attacked {
            continue;
        }
        let defended = pos.square_attacked_by(sq, color);
        if !defended {
            hanging.push(sq);
        }
    }
    hanging
}
