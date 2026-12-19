use crate::games::chess::ai;
use crate::games::chess::board::{
    localize_san, sq_file, sq_rank, ChessMove, Color, PieceKind, Position,
};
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

#[derive(Clone, Debug)]
pub struct CoachFeedback {
    pub quality: MoveQuality,
    pub eval_cp_loss: i32,
    pub message: String,
    pub better_move_san: Option<String>,
    pub better_move_arrow: Option<(u8, u8)>,
}

/// Evaluates a player's move and returns clear didactic feedback.
pub fn evaluate_player_move(
    pos_before: &Position,
    played: ChessMove,
    played_uci_history: &[String],
    lang: Lang,
) -> CoachFeedback {
    let pos_after = pos_before.make_move_unchecked(played);
    let mover = pos_before.side_to_move;
    let moved_piece = pos_before.piece_at(played.from);
    let is_capture = pos_before.piece_at(played.to).is_some() || played.is_en_passant;
    let gives_check = pos_after.is_in_check(pos_after.side_to_move);

    // Check if this move follows the opening book.
    let in_book = OPENING_BOOK.iter().any(|entry| {
        played_uci_history.len() <= entry.moves.len()
            && played_uci_history
                .iter()
                .zip(entry.moves.iter())
                .all(|(a, b)| a.as_str() == *b)
    });

    if in_book {
        let principle = describe_move_principle(pos_before, played, moved_piece.map(|p| p.kind), is_capture, gives_check, lang);
        return CoachFeedback {
            quality: MoveQuality::Book,
            eval_cp_loss: 0,
            message: principle,
            better_move_san: None,
            better_move_arrow: None,
        };
    }

    // Compare player move vs engine best move (depth 2 for snappy UX).
    let best_search = ai::analyze_position(pos_before, 2, 140);
    let best_mv = best_search.best_move;
    let after_eval = -ai::analyze_position(&pos_after, 1, 80).score_cp;
    let cp_loss = (best_search.score_cp - after_eval).max(0);

    let quality = if best_mv == Some(played) || cp_loss <= 15 {
        MoveQuality::Best
    } else if cp_loss <= 60 {
        MoveQuality::Good
    } else if cp_loss <= 140 {
        MoveQuality::Inaccuracy
    } else if cp_loss <= 280 {
        MoveQuality::Mistake
    } else {
        MoveQuality::Blunder
    };

    let (better_move_san, better_move_arrow) = if matches!(
        quality,
        MoveQuality::Inaccuracy | MoveQuality::Mistake | MoveQuality::Blunder
    ) {
        if let Some(bm) = best_mv {
            (Some(pos_before.move_to_san(bm)), Some((bm.from, bm.to)))
        } else {
            (None, None)
        }
    } else {
        (None, None)
    };

    // Praise only moves that deserve it: a move graded as an error gets a reason, never a compliment.
    let mut message = match quality {
        MoveQuality::Book | MoveQuality::Best | MoveQuality::Good => describe_move_principle(
            pos_before,
            played,
            moved_piece.map(|p| p.kind),
            is_capture,
            gives_check,
            lang,
        ),
        MoveQuality::Inaccuracy | MoveQuality::Mistake | MoveQuality::Blunder => {
            let left_hanging = find_hanging_squares(&pos_after, mover).contains(&played.to);
            describe_error(quality, left_hanging, lang).to_string()
        }
    };

    if let Some(san) = better_move_san.as_deref().map(|s| localize_san(s, lang)) {
        let tip = match lang {
            Lang::En => format!(" Strongest idea was {san}."),
            Lang::Es => format!(" La mejor opción era {san}."),
            Lang::Ja => format!(" 最善候補は {san} でした。"),
            Lang::Zh => format!(" 更佳走法是 {san}。"),
        };
        message.push_str(&tip);
    }

    CoachFeedback {
        quality,
        eval_cp_loss: cp_loss,
        message,
        better_move_san,
        better_move_arrow,
    }
}

fn describe_error(quality: MoveQuality, left_hanging: bool, lang: Lang) -> &'static str {
    if left_hanging {
        return ltext!(
            "Careful: that piece is now undefended and can be captured!",
            "¡Cuidado! Esa pieza quedó indefensa y puede ser capturada.",
            "注意！その駒は守りがないため取られる危険があります。",
            "注意！该棋子处于无保护状态，可能被吃掉！"
        )
        .get(lang);
    }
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
    .get(lang)
}

fn describe_move_principle(
    pos_before: &Position,
    mv: ChessMove,
    kind: Option<PieceKind>,
    is_capture: bool,
    gives_check: bool,
    lang: Lang,
) -> String {
    if mv.is_castle {
        return ltext!(
            "Great king safety! Castling tucks the king away and activates the rook.",
            "¡Excelente seguridad del rey! El enroque resguarda al rey y activa la torre.",
            "素晴らしい玉の安全確保！キャスリングで玉を守りつつルークを活性化しました。",
            "极佳的王安全意识！王车易位既保护了王，又激活了车。"
        )
        .get(lang)
        .to_string();
    }
    if gives_check {
        return ltext!(
            "Strong forcing check! The opponent must respond to the king threat immediately.",
            "¡Jaque directo! El rival debe responder de inmediato a la amenaza al rey.",
            "鋭いチェック！相手は玉の危険にすぐ対処しなければなりません。",
            "有力的将军！对手必须立刻应对对王的威胁。"
        )
        .get(lang)
        .to_string();
    }
    if mv.promotion.is_some() {
        return ltext!(
            "Pawn promoted! You converted a passed pawn into a decisive material advantage.",
            "¡Promoción de peón! Convertiste un peón pasado en una gran ventaja material.",
            "昇格成功！通過ポーンを大きな戦力に変えました。",
            "兵成功升变！你将通路兵转化为决定性优势。"
        )
        .get(lang)
        .to_string();
    }
    if is_capture {
        return ltext!(
            "Active capture! Always check whether the recaptured square is well defended.",
            "¡Captura activa! Comprueba siempre si la casilla queda bien defendida.",
            "積極的な駒取り！取った後のマスが守られているか確認しましょう。",
            "积极吃子！请务必确认吃子后的格子是否受保护。"
        )
        .get(lang)
        .to_string();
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
        )
        .get(lang)
        .to_string(),
        Some(PieceKind::Knight | PieceKind::Bishop)
            if pos_before.fullmove_number <= 10 && leaves_back_rank(pos_before, mv) => ltext!(
            "Solid piece development! Bring minor pieces into the game before launching attacks.",
            "¡Buen desarrollo! Activa las piezas menores antes de lanzar un ataque.",
            "堅実な駒組み！攻撃の前にまず軽い駒（ナイト・ビショップ）を展開しましょう。",
            "稳健出子！发起进攻前先把轻子投入战斗。"
        )
        .get(lang)
        .to_string(),
        Some(PieceKind::Rook) if file_free_of_own_pawns(pos_before, mv) => ltext!(
            "Good rook activity! Rooks belong on open or half-open files.",
            "¡Buena actividad de torre! Las torres brillan en columnas abiertas o semiabiertas.",
            "ルークの活性化！ルークは開いた縦筋で最も働きます。",
            "车位积极！车最适合放在开放线或半开放线上。"
        )
        .get(lang)
        .to_string(),
        _ => ltext!(
            "Solid move. Keep aiming for center control, piece harmony, and king safety.",
            "Jugada sólida. Sigue buscando control del centro, armonía y seguridad del rey.",
            "堅実な一手。中央制圧・駒の連携・玉の安全を意識しましょう。",
            "稳健的一步。继续关注中心控制、子力协调与王的安全。"
        )
        .get(lang)
        .to_string(),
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
