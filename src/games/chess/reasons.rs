//! Why the coach graded a move the way it did, and how to say it in each language.

use super::board::{localize_san, sq_name, PieceKind};
use super::tactics::{Placed, Tactic};
use crate::i18n::{Lang, LocalizedText};

/// How a piece came to be lost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blame {
    /// It is the piece just moved.
    Moved,
    /// The move captured `won`, but costs more than that.
    BadTrade { won: PieceKind },
    /// It was already in danger and the move ignored it.
    StillInDanger,
    /// The piece just moved was its only defender.
    Unguarded { defender: PieceKind },
    /// The move opened the way to it, or similar.
    Exposed,
}

#[derive(Clone, Debug)]
pub enum Reason {
    /// The opponent can now force mate.
    AllowsMate { moves: i32, san: String },
    /// The player could have forced mate.
    MissedMate { moves: i32, san: String },
    /// The player forces mate; 0 moves means it is already on the board.
    ForcesMate { moves: i32 },
    /// A piece can be captured right away.
    Loses { by: Placed, victim: Placed, defended: bool, blame: Blame },
    /// The opponent's reply `san` wins material.
    Allows { san: String, tactic: Tactic },
    /// `san` would have won material.
    Missed { san: String, tactic: Tactic },
    /// The move wins material.
    Plays(Tactic),
    /// Nothing concrete: a general principle.
    General(LocalizedText),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Owner {
    Player,
    Opponent,
}
use Owner::{Opponent, Player};

fn noun(kind: PieceKind, lang: Lang) -> &'static str {
    let [en, es, ja, zh] = match kind {
        PieceKind::Pawn => ["pawn", "peón", "ポーン", "兵"],
        PieceKind::Knight => ["knight", "caballo", "ナイト", "马"],
        PieceKind::Bishop => ["bishop", "alfil", "ビショップ", "象"],
        PieceKind::Rook => ["rook", "torre", "ルーク", "车"],
        PieceKind::Queen => ["queen", "dama", "クイーン", "后"],
        PieceKind::King => ["king", "rey", "キング", "王"],
    };
    LocalizedText::new(en, es, ja, zh).get(lang)
}

fn is_feminine(kind: PieceKind) -> bool {
    matches!(kind, PieceKind::Rook | PieceKind::Queen)
}

/// "a pawn", "un peón", "una torre".
fn one(kind: PieceKind, lang: Lang) -> String {
    let n = noun(kind, lang);
    match lang {
        Lang::En => format!("a {n}"),
        Lang::Es if is_feminine(kind) => format!("una {n}"),
        Lang::Es => format!("un {n}"),
        Lang::Ja | Lang::Zh => n.to_string(),
    }
}

/// "your bishop on a6", "el peón de b7". Kings need no square.
fn name(p: Placed, owner: Owner, lang: Lang) -> String {
    let n = noun(p.kind, lang);
    let sq = sq_name(p.sq);
    let king = p.kind == PieceKind::King;
    let mine = owner == Player;
    match lang {
        Lang::En => {
            let the = if mine { "your" } else { "the" };
            if king {
                format!("{the} {n}")
            } else {
                format!("{the} {n} on {sq}")
            }
        }
        Lang::Es => {
            let the = match owner {
                Player => "tu",
                Opponent if is_feminine(p.kind) => "la",
                Opponent => "el",
            };
            if king {
                format!("{the} {n}")
            } else {
                format!("{the} {n} de {sq}")
            }
        }
        Lang::Ja => {
            let whose = if mine { "自分の" } else { "相手の" };
            if king {
                format!("{whose}{n}")
            } else {
                format!("{sq}の{whose}{n}")
            }
        }
        Lang::Zh => {
            let whose = if mine { "你" } else { "对方" };
            if king {
                format!("{whose}的{n}")
            } else {
                format!("{whose}{sq}的{n}")
            }
        }
    }
}

/// Hint that points at one of the player's pieces.
pub fn look_at(piece: Placed, lang: Lang) -> String {
    let piece = name(piece, Player, lang);
    match lang {
        Lang::En => format!("Look at {piece}."),
        Lang::Es => format!("Fíjate en {piece}."),
        Lang::Ja => format!("{piece}に注目しましょう。"),
        Lang::Zh => format!("注意{piece}。"),
    }
}

/// Spanish "a" before a name, contracted with "el": "al rey", "a la torre".
fn es_to(name: &str) -> String {
    match name.strip_prefix("el ") {
        Some(rest) => format!("al {rest}"),
        None => format!("a {name}"),
    }
}

/// Spanish "de" before a name, contracted with "el": "del rey", "de la torre".
fn es_of(name: &str) -> String {
    match name.strip_prefix("el ") {
        Some(rest) => format!("del {rest}"),
        None => format!("de {name}"),
    }
}

/// Spanish object pronoun: "capturarlo", "capturarla".
fn es_it(p: Placed) -> &'static str {
    if is_feminine(p.kind) {
        "la"
    } else {
        "lo"
    }
}

fn capitalized(s: &str, lang: Lang) -> String {
    if matches!(lang, Lang::Ja | Lang::Zh) {
        return s.to_string(); // It may start with a square, as in "e4の".
    }
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

impl Reason {
    /// Whether the text already names the move that should have been played.
    pub fn names_better_move(&self) -> bool {
        matches!(self, Reason::Missed { .. } | Reason::MissedMate { .. })
    }

    pub fn text(&self, lang: Lang) -> String {
        let text = match self {
            Reason::General(text) => text.get(lang).to_string(),
            Reason::AllowsMate { moves, san } => allows_mate(*moves, &localize_san(san, lang), lang),
            Reason::MissedMate { moves, san } => missed_mate(*moves, &localize_san(san, lang), lang),
            Reason::ForcesMate { moves } => forces_mate(*moves, lang),
            Reason::Loses { by, victim, defended, blame } => {
                loses(*by, *victim, *defended, *blame, lang)
            }
            Reason::Allows { san, tactic } => allows(&localize_san(san, lang), *tactic, lang),
            Reason::Missed { san, tactic } => missed(&localize_san(san, lang), *tactic, lang),
            Reason::Plays(tactic) => plays(*tactic, lang),
        };
        capitalized(&text, lang)
    }
}

fn allows_mate(moves: i32, san: &str, lang: Lang) -> String {
    match lang {
        Lang::En => format!("This allows mate in {moves}, starting with {san}."),
        Lang::Es => format!("Permites mate en {moves}, empezando por {san}."),
        Lang::Ja => format!("{san} から{moves}手でメイトされてしまいます。"),
        Lang::Zh => format!("对方可从{san}开始，{moves}步将死你。"),
    }
}

fn missed_mate(moves: i32, san: &str, lang: Lang) -> String {
    match lang {
        Lang::En => format!("You had mate in {moves}, starting with {san}."),
        Lang::Es => format!("Tenías mate en {moves}, empezando por {san}."),
        Lang::Ja => format!("{san} から{moves}手でメイトできました。"),
        Lang::Zh => format!("你本可从{san}开始，{moves}步将死对方。"),
    }
}

fn forces_mate(moves: i32, lang: Lang) -> String {
    match (moves, lang) {
        (0, Lang::En) => "Checkmate! The king has no way out.".into(),
        (0, Lang::Es) => "¡Jaque mate! El rey no tiene escapatoria.".into(),
        (0, Lang::Ja) => "チェックメイト！キングに逃げ場はありません。".into(),
        (0, Lang::Zh) => "将死！对方的王无路可逃。".into(),
        (_, Lang::En) => format!("Excellent! You can now force mate in {moves}."),
        (_, Lang::Es) => format!("¡Excelente! Ahora puedes forzar mate en {moves}."),
        (_, Lang::Ja) => format!("素晴らしい！あと{moves}手で必ずメイトできます。"),
        (_, Lang::Zh) => format!("漂亮！现在你可以{moves}步强制将死对方。"),
    }
}

/// `by` (the opponent's) can capture `victim` (the player's).
fn loses(by: Placed, victim: Placed, defended: bool, blame: Blame, lang: Lang) -> String {
    let b = name(by, Opponent, lang);
    let v = name(victim, Player, lang);
    match lang {
        Lang::En => match blame {
            Blame::BadTrade { won } => {
                let won = one(won, lang);
                format!("You capture {won}, but {b} can capture {v}: you lose more than you win.")
            }
            Blame::StillInDanger => {
                format!("{v} was already in danger and still is: {b} can capture it.")
            }
            Blame::Unguarded { defender } => {
                let defender = noun(defender, lang);
                format!("Your {defender} was defending {v}. Now {b} can capture it.")
            }
            _ if defended => {
                format!("{b} can capture {v}. Even if you recapture, you come out behind.")
            }
            Blame::Moved => format!("You lose {v}: {b} can capture it and nothing defends it."),
            Blame::Exposed => format!("Now {b} can capture {v}, and nothing defends it."),
        },
        Lang::Es => {
            let it = es_it(victim);
            match blame {
                Blame::BadTrade { won } => {
                    let won = one(won, lang);
                    format!("Capturas {won}, pero {b} puede capturar {v}: pierdes más de lo que ganas.")
                }
                Blame::StillInDanger => {
                    format!("{v} ya estaba en peligro y lo sigue estando: {b} puede capturar{it}.")
                }
                Blame::Unguarded { defender } => {
                    let defender = noun(defender, lang);
                    format!("Tu {defender} defendía {v}. Ahora {b} puede capturar{it}.")
                }
                _ if defended => {
                    format!("{b} puede capturar {v}. Aunque recaptures, sales perdiendo.")
                }
                Blame::Moved => {
                    format!("Pierdes {v}: {b} puede capturar{it} y nada {it} defiende.")
                }
                Blame::Exposed => {
                    format!("Ahora {b} puede capturar {v}, y nada {it} defiende.")
                }
            }
        }
        Lang::Ja => match blame {
            Blame::BadTrade { won } => {
                let won = one(won, lang);
                format!("{won}を取りましたが、{b}に{v}を取られます。得より損が大きい交換です。")
            }
            Blame::StillInDanger => {
                format!("{v}はすでに狙われていて、まだ危険なままです。{b}に取られます。")
            }
            Blame::Unguarded { defender } => {
                let defender = noun(defender, lang);
                format!("動かした{defender}が{v}を守っていました。これで{b}に取られます。")
            }
            _ if defended => format!("{b}に{v}を取られます。取り返しても損になります。"),
            Blame::Moved | Blame::Exposed => {
                format!("{v}を守る駒がなく、{b}に取られてしまいます。")
            }
        },
        Lang::Zh => match blame {
            Blame::BadTrade { won } => {
                let won = one(won, lang);
                format!("你吃掉了{won}，但{b}可以吃掉{v}：得不偿失。")
            }
            Blame::StillInDanger => {
                format!("{v}本来就受到威胁，现在依然危险：{b}可以吃掉它。")
            }
            Blame::Unguarded { defender } => {
                let defender = noun(defender, lang);
                format!("你走开的{defender}原本保护着{v}，现在{b}可以吃掉它。")
            }
            _ if defended => format!("{b}可以吃掉{v}，即使你吃回来也会吃亏。"),
            Blame::Moved | Blame::Exposed => format!("{v}没有保护，{b}可以吃掉它。"),
        },
    }
}

/// The opponent's reply `san` carries out `tactic` against the player.
fn allows(san: &str, tactic: Tactic, lang: Lang) -> String {
    let mine = |p| name(p, Player, lang);
    match tactic {
        Tactic::Fork { targets, .. } => {
            let [a, b] = targets.map(mine);
            match lang {
                Lang::En => format!("This allows a double attack: {san} hits {a} and {b} at once."),
                Lang::Es => {
                    format!("Permites un doble ataque: {san} ataca a la vez a {a} y a {b}.")
                }
                Lang::Ja => format!("両取りを許します。{san} で{a}と{b}が同時に狙われます。"),
                Lang::Zh => format!("你让对方有了双重攻击：{san}同时攻击{a}和{b}。"),
            }
        }
        Tactic::Pin { victim } => {
            let v = mine(victim);
            match lang {
                Lang::En => format!(
                    "This allows a pin: after {san}, {v} cannot leave the line of your king, and you lose material."
                ),
                Lang::Es => format!(
                    "Permites una clavada: con {san}, {v} no puede salir de la línea de tu rey y pierdes material."
                ),
                Lang::Ja => format!(
                    "ピンを許します。{san} で{v}はキングとの直線上から離れられなくなり、駒損になります。"
                ),
                Lang::Zh => format!("你让对方有了牵制：{san}之后，{v}不能离开与王相连的直线，你会失子。"),
            }
        }
        Tactic::Skewer { front, behind } => {
            let [f, b] = [front, behind].map(mine);
            match lang {
                Lang::En => {
                    format!("This allows a skewer: after {san}, {f} must step aside and {b} falls.")
                }
                Lang::Es => {
                    format!("Permites un pincho: con {san}, {f} tiene que apartarse y cae {b}.")
                }
                Lang::Ja => format!("串刺しを許します。{san} で{f}が逃げると、{b}を取られます。"),
                Lang::Zh => format!("你让对方有了串击：{san}之后，{f}必须让开，{b}就会丢掉。"),
            }
        }
        Tactic::Discovered { by, victim } => {
            let (by, v) = (name(by, Opponent, lang), mine(victim));
            match lang {
                Lang::En => format!(
                    "This allows a discovered attack: {san} opens the line of {by} and you lose {v}."
                ),
                Lang::Es => format!(
                    "Permites un ataque a la descubierta: {san} abre paso {} y pierdes {v}.",
                    es_to(&by)
                ),
                Lang::Ja => {
                    format!("開き攻撃を許します。{san} で{by}の筋が開き、{v}を取られます。")
                }
                Lang::Zh => format!("你让对方有了闪击：{san}打开了{by}的线路，{v}会丢掉。"),
            }
        }
        Tactic::Wins { victim } | Tactic::Capture { victim, .. } => {
            let v = mine(victim);
            match lang {
                Lang::En => format!("The reply {san} is strong: you end up losing {v}."),
                Lang::Es => format!("La respuesta {san} es fuerte: acabas perdiendo {v}."),
                Lang::Ja => format!("{san} が強い応手で、{v}を失います。"),
                Lang::Zh => format!("对方的{san}很有力，你最终会丢掉{v}。"),
            }
        }
    }
}

/// The player could have carried out `tactic` with `san`.
fn missed(san: &str, tactic: Tactic, lang: Lang) -> String {
    let theirs = |p| name(p, Opponent, lang);
    match tactic {
        Tactic::Capture { victim, defended: false, .. } => {
            let v = theirs(victim);
            match lang {
                Lang::En => format!("You could win {v}, which nothing defends: {san}."),
                Lang::Es => {
                    format!("Podías ganar {v}, porque nada {} defiende: {san}.", es_it(victim))
                }
                Lang::Ja => format!("守りのない{v}を {san} で取れました。"),
                Lang::Zh => format!("{v}没有保护，你本可用{san}吃掉它。"),
            }
        }
        Tactic::Capture { victim, .. } => {
            let v = theirs(victim);
            match lang {
                Lang::En => format!("You could win material by capturing {v}: {san}."),
                Lang::Es => format!("Podías ganar material capturando {v}: {san}."),
                Lang::Ja => format!("{san} で{v}を取れば駒得でした。"),
                Lang::Zh => format!("你本可用{san}吃掉{v}而得子。"),
            }
        }
        Tactic::Wins { victim } => {
            let v = theirs(victim);
            match lang {
                Lang::En => format!("{san} was strong: it ends up winning {v}."),
                Lang::Es => format!("{san} era fuerte: acaba ganando {v}."),
                Lang::Ja => format!("{san} が強い手で、{v}を取れました。"),
                Lang::Zh => format!("{san}很有力，最终能赢得{v}。"),
            }
        }
        Tactic::Fork { targets, .. } => {
            let [a, b] = targets.map(theirs);
            match lang {
                Lang::En => format!("You had a double attack: {san} hits {a} and {b} at once."),
                Lang::Es => format!(
                    "Tenías un doble ataque: {san} ataca a la vez {} y {}.",
                    es_to(&a),
                    es_to(&b)
                ),
                Lang::Ja => format!("{san} で{a}と{b}の両取りがありました。"),
                Lang::Zh => format!("你本有双重攻击：{san}同时攻击{a}和{b}。"),
            }
        }
        Tactic::Pin { victim } => {
            let v = theirs(victim);
            match lang {
                Lang::En => format!(
                    "You had a pin: after {san}, {v} cannot leave the line of its king, and you win material."
                ),
                Lang::Es => format!(
                    "Tenías una clavada: con {san}, {v} no puede salir de la línea de su rey y ganas material."
                ),
                Lang::Ja => format!(
                    "{san} のピンがありました。{v}はキングとの直線上から離れられず、駒得できます。"
                ),
                Lang::Zh => {
                    format!("你本有牵制：{san}之后，{v}不能离开与王相连的直线，你能得子。")
                }
            }
        }
        Tactic::Skewer { front, behind } => {
            let [f, b] = [front, behind].map(theirs);
            match lang {
                Lang::En => format!("You had a skewer: after {san}, {f} must step aside and {b} falls."),
                Lang::Es => format!("Tenías un pincho: con {san}, {f} tiene que apartarse y cae {b}."),
                Lang::Ja => format!("{san} の串刺しがありました。{f}が逃げれば{b}を取れます。"),
                Lang::Zh => format!("你本有串击：{san}之后，{f}必须让开，即可吃掉{b}。"),
            }
        }
        Tactic::Discovered { by, victim } => {
            let (by, v) = (name(by, Player, lang), theirs(victim));
            match lang {
                Lang::En => format!(
                    "You had a discovered attack: {san} opens the line of {by} and wins {v}."
                ),
                Lang::Es => format!(
                    "Tenías un ataque a la descubierta: {san} abre paso a {by} y gana {v}."
                ),
                Lang::Ja => format!("{san} の開き攻撃がありました。{by}の筋が開き、{v}を取れます。"),
                Lang::Zh => format!("你本有闪击：{san}打开{by}的线路，可以吃掉{v}。"),
            }
        }
    }
}

/// The player's move carries out `tactic`.
fn plays(tactic: Tactic, lang: Lang) -> String {
    let theirs = |p| name(p, Opponent, lang);
    match tactic {
        Tactic::Capture { victim, defended: false, .. } => {
            let v = theirs(victim);
            match lang {
                Lang::En => format!("Well spotted! Nothing was defending {v}."),
                Lang::Es => format!("¡Bien visto! Nada defendía {v}."),
                Lang::Ja => format!("よく見つけました！{v}には守りがありませんでした。"),
                Lang::Zh => format!("好眼力！{v}没有任何保护。"),
            }
        }
        Tactic::Capture { victim, .. } => {
            let v = theirs(victim);
            match lang {
                Lang::En => format!("Good capture! Taking {v} wins material even if they recapture."),
                Lang::Es => format!(
                    "¡Buena captura! Ganas material a costa {}, aunque recapturen.",
                    es_of(&v)
                ),
                Lang::Ja => format!("良い取り方です！{v}を取れば、取り返されても駒得です。"),
                Lang::Zh => format!("吃得好！吃掉{v}，即使对方吃回来你也得子。"),
            }
        }
        Tactic::Wins { victim } => {
            let v = theirs(victim);
            match lang {
                Lang::En => format!("Strong move! It ends up winning {v}."),
                Lang::Es => format!("¡Jugada fuerte! Acaba ganando {v}."),
                Lang::Ja => format!("強い手です！{v}を取れる形になりました。"),
                Lang::Zh => format!("有力的一步！最终能赢得{v}。"),
            }
        }
        Tactic::Fork { by, targets } => {
            let by = capitalized(&name(by, Player, lang), lang);
            let [a, b] = targets.map(theirs);
            match lang {
                Lang::En => format!("Double attack! {by} hits {a} and {b} at once."),
                Lang::Es => {
                    format!("¡Doble ataque! {by} ataca a la vez {} y {}.", es_to(&a), es_to(&b))
                }
                Lang::Ja => format!("両取り！{by}が{a}と{b}を同時に狙っています。"),
                Lang::Zh => format!("双重攻击！{by}同时攻击{a}和{b}。"),
            }
        }
        Tactic::Pin { victim } => {
            let v = capitalized(&theirs(victim), lang);
            match lang {
                Lang::En => {
                    format!("Pin! {v} cannot leave the line of its king, and you win material.")
                }
                Lang::Es => format!(
                    "¡Clavada! {v} no puede salir de la línea de su rey y ganas material."
                ),
                Lang::Ja => {
                    format!("ピン！{v}はキングとの直線上から離れられず、駒得できます。")
                }
                Lang::Zh => format!("牵制！{v}不能离开与王相连的直线，你能得子。"),
            }
        }
        Tactic::Skewer { front, behind } => {
            let [f, b] = [front, behind].map(theirs);
            match lang {
                Lang::En => format!("Skewer! When {f} steps aside, {b} falls."),
                Lang::Es => format!("¡Pincho! Cuando {f} se aparte, caerá {b}."),
                Lang::Ja => format!("串刺し！{f}が逃げれば、{b}を取れます。"),
                Lang::Zh => format!("串击！{f}一让开，{b}就会丢掉。"),
            }
        }
        Tactic::Discovered { by, victim } => {
            let (by, v) = (name(by, Player, lang), theirs(victim));
            match lang {
                Lang::En => format!("Discovered attack! You open the line of {by} and win {v}."),
                Lang::Es => format!("¡Ataque a la descubierta! Abres paso a {by} y ganas {v}."),
                Lang::Ja => format!("開き攻撃！{by}の筋が開き、{v}を取れます。"),
                Lang::Zh => format!("闪击！你打开了{by}的线路，可以吃掉{v}。"),
            }
        }
    }
}
