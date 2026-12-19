/// Supported UI and coaching languages.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lang {
    En,
    Es,
    Ja,
    Zh,
}

impl Lang {
    pub const ALL: [Lang; 4] = [Lang::En, Lang::Es, Lang::Ja, Lang::Zh];

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "EN",
            Lang::Es => "ES",
            Lang::Ja => "JA",
            Lang::Zh => "ZH",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Es => "Español",
            Lang::Ja => "日本語",
            Lang::Zh => "中文",
        }
    }
}

/// Static text localized into English, Spanish, Japanese, and Chinese.
#[derive(Clone, Copy, Debug)]
pub struct LocalizedText {
    pub en: &'static str,
    pub es: &'static str,
    pub ja: &'static str,
    pub zh: &'static str,
}

impl LocalizedText {
    pub const fn new(
        en: &'static str,
        es: &'static str,
        ja: &'static str,
        zh: &'static str,
    ) -> Self {
        Self { en, es, ja, zh }
    }

    pub fn get(self, lang: Lang) -> &'static str {
        match lang {
            Lang::En => self.en,
            Lang::Es => self.es,
            Lang::Ja => self.ja,
            Lang::Zh => self.zh,
        }
    }
}

/// Helper macro for concise LocalizedText constants.
#[macro_export]
macro_rules! ltext {
    ($en:expr, $es:expr, $ja:expr, $zh:expr $(,)?) => {
        $crate::i18n::LocalizedText::new($en, $es, $ja, $zh)
    };
}

pub struct UiText;

impl UiText {
    pub const APP_TITLE: LocalizedText = ltext!(
        "Chess Academy",
        "Academia de Ajedrez",
        "チェスアカデミー",
        "国际象棋学院"
    );
    pub const MODE_PLAY: LocalizedText = ltext!(
        "Play vs AI",
        "Jugar vs IA",
        "AIと対戦",
        "人机对战"
    );
    pub const MODE_ACADEMY: LocalizedText = ltext!(
        "Academy",
        "Academia",
        "アカデミー",
        "学院模式"
    );

    pub const GAME_CHESS: LocalizedText = ltext!("Chess", "Ajedrez", "チェス", "国际象棋");
    pub const GAME_CHECKERS: LocalizedText = ltext!("Checkers", "Damas", "チェッカー", "跳棋(8x8)");
    pub const GAME_CHINESE_CHECKERS: LocalizedText = ltext!(
        "Chinese Checkers",
        "Damas Chinas",
        "ダイヤモンドゲーム",
        "中国跳棋"
    );
    pub const GAME_GO: LocalizedText = ltext!(
        "Go 9×9 (Igo/Weiqi)",
        "Go 9×9 (Igo/Weiqi)",
        "囲碁 9路",
        "围棋 9路"
    );
    pub const GAME_GOMOKU: LocalizedText = ltext!(
        "Gomoku 15×15",
        "Gomoku 15×15",
        "五目並べ 15×15",
        "五子棋 15×15"
    );

    pub const DIFF_NOVICE: LocalizedText = ltext!("Novice", "Principiante", "入門", "新手");
    pub const DIFF_CLUB: LocalizedText = ltext!("Club", "Club", "初級", "进阶");
    pub const DIFF_TACTICAL: LocalizedText = ltext!("Tactical", "Táctico", "中級", "战术");
    pub const DIFF_MASTER: LocalizedText = ltext!("Master", "Maestro", "上級", "大师");

    pub const THEME_WALNUT: LocalizedText = ltext!("Walnut", "Nogal", "ウォールナット", "胡桃木");
    pub const THEME_SLATE: LocalizedText = ltext!("Midnight", "Nocturno", "ミッドナイト", "暗夜");
    pub const THEME_SAKURA: LocalizedText = ltext!("Sakura Zen", "Sakura Zen", "桜禅", "樱花禅");

    pub const BTN_HINT: LocalizedText = ltext!("Hint", "Pista", "ヒント", "提示");
    pub const BTN_UNDO: LocalizedText = ltext!("Undo", "Deshacer", "戻す", "悔棋");
    pub const BTN_FLIP: LocalizedText = ltext!("Flip", "Girar", "反転", "翻转");
    pub const VIEW_3D: LocalizedText = ltext!("3D View", "Vista 3D", "3D表示", "3D视角");
    pub const VIEW_2D: LocalizedText = ltext!("2D View", "Vista 2D", "2D表示", "2D视角");
    pub const BTN_NEW_GAME: LocalizedText = ltext!("New Game", "Nueva partida", "新規対局", "新对局");
    pub const BTN_PASS: LocalizedText = ltext!("Pass", "Pasar", "パス", "停一手");
    pub const BTN_RETRY: LocalizedText = ltext!("Retry", "Reintentar", "やり直し", "重试");
    pub const BTN_NEXT_LESSON: LocalizedText = ltext!(
        "Next Lesson",
        "Siguiente lección",
        "次のレッスン",
        "下一课"
    );
    pub const BTN_RESET_PROGRESS: LocalizedText = ltext!(
        "Reset",
        "Reiniciar",
        "リセット",
        "重置"
    );

    pub const LABEL_LIVE_COACH: LocalizedText = ltext!(
        "Live AI Coach",
        "Entrenador IA en vivo",
        "AIコーチ",
        "AI实时教练"
    );
    pub const LABEL_COACH_OVERLAYS: LocalizedText = ltext!(
        "Coach Overlays",
        "Guías del entrenador",
        "コーチ表示",
        "教练辅助层"
    );
    pub const LABEL_SAFE_SQUARES: LocalizedText = ltext!(
        "Safe / Attacked Squares",
        "Casillas seguras / atacadas",
        "安全/危険マス表示",
        "安全/受攻格"
    );
    pub const LABEL_MOVE_HISTORY: LocalizedText = ltext!(
        "Move History",
        "Historial de jugadas",
        "棋譜",
        "走棋记录"
    );
    pub const LABEL_AI_THINKING: LocalizedText = ltext!(
        "AI is thinking...",
        "La IA está pensando...",
        "AIが思考中...",
        "AI思考中..."
    );
    pub const LABEL_OPENING: LocalizedText = ltext!("Opening", "Apertura", "序盤定跡", "开局");
    pub const LABEL_OBJECTIVE: LocalizedText = ltext!("Objective", "Objetivo", "目標", "目标");
    pub const LABEL_PRINCIPLE: LocalizedText = ltext!(
        "Key Principle",
        "Principio clave",
        "重要原則",
        "核心原则"
    );
    pub const LABEL_STEP: LocalizedText = ltext!("Step", "Paso", "ステップ", "步骤");
    pub const LABEL_LESSONS: LocalizedText = ltext!("Lessons", "Lecciones", "レッスン", "课程");
    pub const LABEL_CHOOSE_PROMOTION: LocalizedText = ltext!(
        "Promote pawn to:",
        "Coronar peón a:",
        "昇格する駒を選択:",
        "兵升变为："
    );

    pub const WHITE: LocalizedText = ltext!("White", "Blancas", "白", "白方");
    pub const BLACK: LocalizedText = ltext!("Black", "Negras", "黒", "黑方");
    pub const RED: LocalizedText = ltext!("Red", "Rojas", "赤", "红方");
    pub const CREAM: LocalizedText = ltext!("Cream", "Crema", "クリーム", "米白方");
    pub const SOUTH: LocalizedText = ltext!("South", "Sur", "南", "南方");
    pub const NORTH: LocalizedText = ltext!("North", "Norte", "北", "北方");
    pub const CAPTURES: LocalizedText = ltext!("captures", "capturas", "アゲハマ", "提子");
    pub const LABEL_MATERIAL: LocalizedText = ltext!("Material", "Material", "駒得", "子力");

    pub const WHITE_TURN: LocalizedText = ltext!(
        "White to move",
        "Turno de Blancas",
        "白の手番",
        "白方走棋"
    );
    pub const BLACK_TURN: LocalizedText = ltext!(
        "Black to move",
        "Turno de Negras",
        "黒の手番",
        "黑方走棋"
    );
    pub const CHECK: LocalizedText = ltext!("Check!", "¡Jaque!", "チェック！", "将军！");
    pub const CHECKMATE_WHITE: LocalizedText = ltext!(
        "Checkmate! White wins.",
        "¡Jaque mate! Ganan Blancas.",
        "チェックメイト！白の勝ち。",
        "将死！白方胜。"
    );
    pub const CHECKMATE_BLACK: LocalizedText = ltext!(
        "Checkmate! Black wins.",
        "¡Jaque mate! Ganan Negras.",
        "チェックメイト！黒の勝ち。",
        "将死！黑方胜。"
    );
    pub const STALEMATE: LocalizedText = ltext!(
        "Stalemate — Draw!",
        "Ahogado — ¡Tablas!",
        "ステイルメイト（引き分け）",
        "逼和（平局）！"
    );
    pub const DRAW_FIFTY: LocalizedText = ltext!(
        "Draw (50-move rule)",
        "Tablas (regla de 50 jugadas)",
        "引き分け（50手ルール）",
        "和棋（50步规则）"
    );
    pub const DRAW_INSUFFICIENT: LocalizedText = ltext!(
        "Draw (insufficient material)",
        "Tablas (material insuficiente)",
        "引き分け（駒不足）",
        "和棋（子力不足）"
    );
    pub const DRAW_REPETITION: LocalizedText = ltext!(
        "Draw (threefold repetition)",
        "Tablas (triple repetición)",
        "引き分け（千日手）",
        "和棋（三次重复局面）"
    );

    pub const QUALITY_BOOK: LocalizedText = ltext!("Book", "Teórica", "定跡", "定式");
    pub const QUALITY_BEST: LocalizedText = ltext!("Best", "Mejor", "最善", "最佳");
    pub const QUALITY_GOOD: LocalizedText = ltext!("Good", "Buena", "好手", "好棋");
    pub const QUALITY_INACCURACY: LocalizedText = ltext!(
        "Inaccuracy",
        "Imprecisión",
        "疑問手",
        "不精确"
    );
    pub const QUALITY_MISTAKE: LocalizedText = ltext!("Mistake", "Error", "悪手", "失误");
    pub const QUALITY_BLUNDER: LocalizedText = ltext!(
        "Blunder",
        "Error grave",
        "大悪手",
        "漏着"
    );

    pub const COACH_THINKING: LocalizedText = ltext!(
        "Studying your move…",
        "Estudiando tu jugada…",
        "あなたの手を調べています…",
        "正在分析你的走法…"
    );

    pub const WELCOME_CHESS: LocalizedText = ltext!(
        "Welcome! Drag and drop or click any piece with your mouse to move. Green dots are safe squares; red dots are attacked.",
        "¡Bienvenido! Arrastra y suelta o haz clic en cualquier pieza con el ratón para mover. Verde = segura; rojo = atacada.",
        "ようこそ！マウスで駒をドラッグ＆ドロップまたはクリックして動かせます。緑は安全、赤は攻撃されているマスです。",
        "欢迎！用鼠标拖拽或点击任意棋子即可走棋。绿点表示安全格，红点表示受攻击格。"
    );

    pub const LESSON_COMPLETE: LocalizedText = ltext!(
        "Excellent! Lesson completed.",
        "¡Excelente! Lección completada.",
        "素晴らしい！レッスン完了です。",
        "太棒了！本课已完成。"
    );
    pub const LESSON_WRONG_MOVE: LocalizedText = ltext!(
        "Not quite the lesson move. Try again or press Hint for guidance.",
        "No es la jugada exacta de la lección. Inténtalo de nuevo o pulsa Pista.",
        "少し違います。もう一度試すか、ヒントを押してください。",
        "不是本课目标走法。请再试一次，或点击“提示”。"
    );

    pub const TRACK_MOVEMENTS: LocalizedText = ltext!(
        "Movements",
        "Movimientos",
        "駒の動き",
        "基础走法"
    );
    pub const TRACK_OPENINGS: LocalizedText = ltext!(
        "Openings",
        "Aperturas",
        "序盤定跡",
        "开局入门"
    );
    pub const TRACK_ENDGAMES: LocalizedText = ltext!(
        "Endgames",
        "Finales",
        "終盤技術",
        "残局技巧"
    );
    pub const TRACK_TACTICS: LocalizedText = ltext!(
        "Tactics",
        "Tácticas",
        "戦術",
        "战术训练"
    );

    pub const CHECKERS_YOUR_TURN: LocalizedText = ltext!(
        "Your turn (Red). Captures are mandatory!",
        "Tu turno (Rojas). ¡Las capturas son obligatorias!",
        "あなたの手番（赤）。取れる時は必ず取ります！",
        "轮到你（红方）。有吃必吃！"
    );
    pub const CHECKERS_AI_TURN: LocalizedText = ltext!(
        "AI turn (Cream)",
        "Turno de IA (Crema)",
        "AIの手番（クリーム）",
        "AI回合（米白）"
    );
    pub const CHECKERS_YOU_WIN: LocalizedText = ltext!(
        "Victory! Red wins!",
        "¡Victoria! ¡Ganan Rojas!",
        "勝利！赤の勝ち！",
        "胜利！红方获胜！"
    );
    pub const CHECKERS_AI_WIN: LocalizedText = ltext!(
        "Cream wins! Try again.",
        "Ganan Crema. Inténtalo de nuevo.",
        "クリームの勝ち。もう一度挑戦！",
        "米白方胜，再来一局！"
    );
    pub const CHECKERS_WELCOME: LocalizedText = ltext!(
        "Move diagonally forward, jump over enemy pieces to capture, and reach the back rank to crown a King!",
        "Muévete en diagonal, salta sobre fichas rivales para capturar y llega al fondo para coronar Dama.",
        "斜め前に進み、相手の駒を飛び越えて取ります。最奥の列に着くとキングに昇格します。",
        "斜向前进，跳过敌子吃子，抵达底线即可加冕为王！"
    );

    pub const CC_YOUR_TURN: LocalizedText = ltext!(
        "Your turn (South — Coral). Reach the North star triangle!",
        "Tu turno (Sur — Coral). ¡Llega al triángulo Norte!",
        "あなたの手番（南・コーラル）。北の三角形を目指そう！",
        "轮到你（南・珊瑚色）。抵达北侧星角即胜！"
    );
    pub const CC_YOU_WIN: LocalizedText = ltext!(
        "Victory! All your marbles reached the North home!",
        "¡Victoria! ¡Todas tus canicas llegaron al Norte!",
        "勝利！すべての駒が北の陣地に到達しました！",
        "胜利！所有棋子均已抵达北角！"
    );
    pub const CC_AI_WIN: LocalizedText = ltext!(
        "AI reached the South home first!",
        "¡La IA llegó primero al Sur!",
        "AIが先に南の陣地に到達しました！",
        "AI率先抵达南角！"
    );
    pub const CC_WELCOME: LocalizedText = ltext!(
        "Step to an adjacent hole or chain-jump over ANY marbles (yours or enemy) to cross the star quickly! One or two rival marbles still in your goal count as filled holes.",
        "Avanza un hueco o encadena saltos sobre CUALQUIER canica (tuya o rival) para cruzar la estrella. Si quedan una o dos canicas rivales en tu meta, cuentan como huecos llenos.",
        "隣のマスへ進むか、味方・相手の駒を連続で飛び越えて素早く星を渡りましょう！ゴールに残った相手の駒1〜2個は、埋まったマスとして数えます。",
        "可移动至相邻孔位，或连续跳过任意棋子（己方或敌方）快速穿越六角星！若目标角内仍留有对方一两枚棋子，视为已填满。"
    );

    pub const GO_YOUR_TURN: LocalizedText = ltext!(
        "Black to play. Click any intersection.",
        "Turno de Negras. Haz clic en una intersección.",
        "黒の手番。交点をクリックしてください。",
        "黑方落子。请点击任意交叉点。"
    );
    pub const GO_AI_TURN: LocalizedText = ltext!(
        "White to play.",
        "Turno de Blancas.",
        "白の手番。",
        "白方落子。"
    );
    pub const GO_ATARI_ALERT: LocalizedText = ltext!(
        "Atari alert! Highlighted groups have only 1 liberty left.",
        "¡Alerta de Atari! Los grupos marcados tienen solo 1 libertad.",
        "アタリ警告！強調された石の呼吸点は残り1つです。",
        "叫吃警告！高亮棋块仅剩 1 口气。"
    );
    pub const GO_WELCOME: LocalizedText = ltext!(
        "Surround territory and remove opponent liberties. A group with 1 liberty is in Atari; 2 separate eyes make a group alive forever.",
        "Rodea territorio y quita libertades al rival. Con 1 libertad es Atari; 2 ojos separados dan vida eterna.",
        "陣地を囲み、相手の呼吸点を奪いましょう。残り1呼吸点はアタリ、2つの独立した眼で生きられます。",
        "围地并紧对方气。仅剩1气为“叫吃”，做出两个独立真眼即可永活。"
    );
    pub const GO_GAME_OVER: LocalizedText = ltext!(
        "Game finished (double pass).",
        "Partida terminada (doble pase).",
        "終局（連続パス）。",
        "对局结束（双方停一手）。"
    );

    pub const GO_ERR_OCCUPIED: LocalizedText = ltext!(
        "There is already a stone there.",
        "Ya hay una piedra en esa intersección.",
        "その交点にはすでに石があります。",
        "该交叉点已有棋子。"
    );
    pub const GO_ERR_KO: LocalizedText = ltext!(
        "Ko rule: you cannot recapture immediately. Play somewhere else first.",
        "Regla del ko: no puedes recapturar de inmediato. Juega antes en otro sitio.",
        "コウのルール：すぐには取り返せません。先に別の場所へ打ちましょう。",
        "打劫规则：不能立即提回，请先在别处落子。"
    );
    pub const GO_ERR_SUICIDE: LocalizedText = ltext!(
        "Illegal: your stone would have no liberties there.",
        "Jugada ilegal: tu piedra se quedaría sin libertades.",
        "反則です：そこに打つと自分の石の呼吸点がなくなります。",
        "禁着点：在此落子后己方棋子将没有气。"
    );

    pub const GOMOKU_YOUR_TURN: LocalizedText = ltext!(
        "Your turn (Black). Connect 5 in a row!",
        "Tu turno (Negras). ¡Conecta 5 en línea!",
        "あなたの手番（黒）。5つ並べよう！",
        "轮到你（黑方）。连成五子即胜！"
    );
    pub const GOMOKU_YOU_WIN: LocalizedText = ltext!(
        "Five in a row! Black wins!",
        "¡Cinco en línea! ¡Ganan Negras!",
        "五目並べ成功！黒の勝ち！",
        "五子连珠！黑方胜！"
    );
    pub const GOMOKU_AI_WIN: LocalizedText = ltext!(
        "White connects five! Try again.",
        "¡Blancas conectan cinco! Inténtalo de nuevo.",
        "白が5つ並べました！もう一度挑戦！",
        "白方连成五子！再来一局！"
    );
    pub const GOMOKU_DRAW: LocalizedText = ltext!(
        "Board full — Draw!",
        "Tablero lleno — ¡Tablas!",
        "盤面が満杯です（引き分け）。",
        "棋盘已满——平局！"
    );
    pub const GOMOKU_WELCOME: LocalizedText = ltext!(
        "Build Open Threes and Open Fours to create unstoppable double threats. Watch red rings to block AI threats!",
        "Crea Tres y Cuatro abiertos para generar amenazas dobles. ¡Vigila los anillos rojos para bloquear!",
        "活三や活四を作って防げない両面待ちを狙いましょう。赤い警告リングで相手を阻止！",
        "制造活三与活四形成双杀。注意红圈警告及时防守！"
    );
}
