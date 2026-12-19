use crate::games::chess::board::Color;
use crate::i18n::{Lang, LocalizedText, UiText};
use crate::ltext;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChessTrack {
    Movements,
    Openings,
    Endgames,
    Tactics,
}

impl ChessTrack {
    pub const ALL: [ChessTrack; 4] = [
        ChessTrack::Movements,
        ChessTrack::Openings,
        ChessTrack::Endgames,
        ChessTrack::Tactics,
    ];

    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            ChessTrack::Movements => UiText::TRACK_MOVEMENTS.get(lang),
            ChessTrack::Openings => UiText::TRACK_OPENINGS.get(lang),
            ChessTrack::Endgames => UiText::TRACK_ENDGAMES.get(lang),
            ChessTrack::Tactics => UiText::TRACK_TACTICS.get(lang),
        }
    }
}

pub struct LessonStep {
    pub expected_uci: &'static str,
    pub auto_reply_uci: Option<&'static str>,
    pub explanation: LocalizedText,
    pub hint: LocalizedText,
}

pub struct ChessLesson {
    pub id: &'static str,
    pub track: ChessTrack,
    pub title: LocalizedText,
    pub summary: LocalizedText,
    pub principle: LocalizedText,
    pub fen: &'static str,
    pub player_color: Color,
    pub steps: &'static [LessonStep],
}

pub fn all_lessons() -> &'static [ChessLesson] {
    CHESS_LESSONS
}

pub fn lessons_in_track(track: ChessTrack) -> Vec<(usize, &'static ChessLesson)> {
    CHESS_LESSONS
        .iter()
        .enumerate()
        .filter(|(_, l)| l.track == track)
        .collect()
}

pub const CHESS_LESSONS: &[ChessLesson] = &[
    // =========================================================================
    // TRACK 1: PIECE MOVEMENTS (6 lessons)
    // =========================================================================
    ChessLesson {
        id: "mov_pawn_ep",
        track: ChessTrack::Movements,
        title: ltext!(
            "Pawn Push & En Passant",
            "Avance de Peón y Captura al Paso",
            "ポーンとアンパッサン",
            "兵的前进与吃过路兵"
        ),
        summary: ltext!(
            "Capture the Black pawn that just jumped two squares past your e5 pawn using en passant!",
            "Captura al paso el peón negro que acaba de avanzar dos casillas junto a tu peón en e5.",
            "e5のポーンの横を2マス抜けた黒ポーンをアンパッサンで取りましょう！",
            "用“吃过路兵”吃掉刚刚连走两步经过你e5兵的黑兵！"
        ),
        principle: ltext!(
            "When an enemy pawn advances two squares landing beside yours on the 5th rank, you may capture it diagonally as if it moved one square—only on the very next move.",
            "Si un peón rival avanza dos casillas quedando al lado del tuyo en 5ª fila, puedes capturarlo en diagonal solo en la jugada siguiente.",
            "相手のポーンが2マス進み横に並んだ直後の1手だけ、斜めに取ることができます。",
            "敌方兵连走两步并排停在你的5线兵旁时，仅限下一手可以斜向吃掉它。"
        ),
        fen: "4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1",
        player_color: Color::White,
        steps: &[LessonStep {
            expected_uci: "e5d6",
            auto_reply_uci: None,
            explanation: ltext!(
                "Nice en passant capture! Your pawn moves diagonally to d6 and removes the d5 pawn.",
                "¡Excelente captura al paso! Tu peón va a d6 y elimina el peón de d5.",
                "アンパッサン成功！d6へ斜めに進みながらd5の黒ポーンを取りました。",
                "漂亮的吃过路兵！你的兵斜进d6并移走d5黑兵。"
            ),
            hint: ltext!(
                "Move your e5 pawn diagonally onto the empty d6 square.",
                "Mueve tu peón de e5 en diagonal a la casilla vacía d6.",
                "e5のポーンを空いているd6マスへ斜めに動かしてください。",
                "将e5兵斜向移到空格d6。"
            ),
        }],
    },
    ChessLesson {
        id: "mov_knight_fork",
        track: ChessTrack::Movements,
        title: ltext!(
            "Knight L-Jump & Capture",
            "Salto en L del Caballo",
            "ナイトのL字ジャンプ",
            "马走日字与双捉"
        ),
        summary: ltext!(
            "Jump your knight in an L-shape, right over the black pawns, to attack the king and the a8 rook at the same time!",
            "Salta en forma de L por encima de los peones negros y ataca a la vez al rey y a la torre de a8.",
            "黒ポーンを飛び越えてナイトをL字に跳ばし、キングとa8のルークを同時に攻撃しましょう！",
            "让马走“日”字越过黑兵，同时攻击黑王和a8的车！"
        ),
        principle: ltext!(
            "Knights move 2 squares in one direction and 1 square perpendicular—and they are the only piece that can jump over others.",
            "El caballo mueve 2 casillas en una dirección y 1 perpendicular; es la única pieza que salta sobre otras.",
            "ナイトは2マス進んで横に1マス動く駒で、他の駒を飛び越えられる唯一の駒です。",
            "马先直走两格再横走一格，是唯一能越过其他棋子的棋子。"
        ),
        fen: "r3k3/pp1p1ppp/3p4/3N4/4P3/8/PPP2PPP/4K3 w - - 0 1",
        player_color: Color::White,
        steps: &[
            LessonStep {
                expected_uci: "d5c7",
                auto_reply_uci: Some("e8e7"),
                explanation: ltext!(
                    "Check—and a fork! From c7 the knight attacks the king on e8 and the rook on a8. The king had to move.",
                    "¡Jaque y doble ataque! Desde c7 el caballo ataca al rey en e8 y a la torre en a8. El rey ha tenido que moverse.",
                    "チェックと同時に両取り！c7のナイトはe8のキングとa8のルークを攻撃しています。キングは逃げるしかありませんでした。",
                    "将军并双捉！c7的马同时攻击e8的王和a8的车，黑王只能走开。"
                ),
                hint: ltext!(
                    "Look for the square that attacks both e8 and a8: from d5, jump to c7.",
                    "Busca la casilla desde la que se atacan e8 y a8: salta de d5 a c7.",
                    "e8とa8の両方を攻撃できるマスを探しましょう。d5からc7へ。",
                    "寻找能同时攻击e8和a8的格子：从d5跳到c7。"
                ),
            },
            LessonStep {
                expected_uci: "c7a8",
                auto_reply_uci: None,
                explanation: ltext!(
                    "Rook captured! The king escaped, but it could not save both pieces.",
                    "¡Torre capturada! El rey se puso a salvo, pero no podía salvar también la torre.",
                    "ルーク獲得！キングは逃げましたが、ルークまでは守れませんでした。",
                    "吃掉黑车！黑王虽然脱险，却无法同时保住车。"
                ),
                hint: ltext!(
                    "Now capture the rook: c7 to a8.",
                    "Ahora captura la torre: de c7 a a8.",
                    "c7からa8へ跳んでルークを取りましょう。",
                    "从c7跳到a8吃掉黑车。"
                ),
            },
        ],
    },
    ChessLesson {
        id: "mov_bishop_diag",
        track: ChessTrack::Movements,
        title: ltext!(
            "Bishop Long Diagonal",
            "Diagonales Largas del Alfil",
            "ビショップの長い斜線",
            "象的斜线攻击"
        ),
        summary: ltext!(
            "Slide your dark-squared bishop across the open diagonal to capture the undefended rook on h8.",
            "Desliza tu alfil de casillas oscuras por la diagonal abierta para capturar la torre indefensa de h8.",
            "黒マスビショップを開いた斜線で滑らせて、h8の無防備なルークを取りましょう。",
            "沿开放斜线滑动黑格象，吃掉h8格无保护的黑车。"
        ),
        principle: ltext!(
            "Each bishop stays on its starting color forever. Place them on long open diagonals where no pawns block their sight.",
            "Cada alfil permanece siempre en el color de su casilla inicial. Colócalos en diagonales abiertas sin peones que los bloqueen.",
            "ビショップは常に同じ色のマスを動きます。ポーンに遮られない長い斜線が最強です。",
            "每个象终身只在同色格活动，将其放在无兵阻挡的长斜线上威力最大。"
        ),
        fen: "4k2r/pp3p1p/8/8/8/2B5/PP3PPP/4K3 w - - 0 1",
        player_color: Color::White,
        steps: &[LessonStep {
            expected_uci: "c3h8",
            auto_reply_uci: None,
            explanation: ltext!(
                "Bullseye! Your bishop swept 5 squares diagonally from c3 to h8 in a single move.",
                "¡En el blanco! Tu alfil recorrió 5 casillas en diagonal de c3 a h8 en un solo movimiento.",
                "見事！c3からh8まで一気に5マス斜め移動してルークを取りました。",
                "正中目标！象一步斜行5格，直取h8黑车。"
            ),
            hint: ltext!(
                "Look along the c3–h8 diagonal.",
                "Mira a lo largo de la diagonal c3–h8.",
                "c3–h8の斜線を確認してください。",
                "观察c3–h8这条斜线。"
            ),
        }],
    },
    ChessLesson {
        id: "mov_rook_file",
        track: ChessTrack::Movements,
        title: ltext!(
            "Rook Open File Invasion",
            "Torre en Columna Abierta",
            "ルークの縦筋侵入",
            "车占开放线"
        ),
        summary: ltext!(
            "Bring your rook up the open d-file all the way to the 8th rank to give check!",
            "Lleva tu torre por la columna d abierta hasta la octava fila para dar jaque.",
            "開いたd筋から8段目へルークを侵入させてチェックをかけましょう！",
            "沿开放d线长驱直入底线将军！"
        ),
        principle: ltext!(
            "Rooks move horizontally and vertically in straight lines. They thrive on open files and on the opponent's back ranks.",
            "Las torres se mueven en líneas rectas horizontales y verticales. Son más fuertes en columnas abiertas y en la octava fila rival.",
            "ルークは縦横にまっすぐ進みます。開いた筋から敵陣奥へ侵入すると非常に強力です。",
            "车走直线（横线与竖线），在开放线和对方底线最为强大。"
        ),
        fen: "6k1/5ppp/8/8/8/8/8/3R2K1 w - - 0 1",
        player_color: Color::White,
        steps: &[LessonStep {
            expected_uci: "d1d8",
            auto_reply_uci: None,
            explanation: ltext!(
                "Checkmate! Because Black's king is trapped behind its own pawns, Rd8# wins immediately.",
                "¡Jaque mate! El rey negro está atrapado tras sus propios peones: Td8# gana al instante.",
                "チェックメイト！黒玉は自分のポーンに塞がれて逃げ場がありません。",
                "将死！黑王被自己的兵挡住去路，Rd8# 一击制胜。"
            ),
            hint: ltext!(
                "Slide the rook from d1 straight up to d8.",
                "Desliza la torre de d1 recto hasta d8.",
                "d1のルークをまっすぐd8へ進めてください。",
                "把车从d1直线推至d8。"
            ),
        }],
    },
    ChessLesson {
        id: "mov_queen_coord",
        track: ChessTrack::Movements,
        title: ltext!(
            "Queen Power & Double Attack",
            "Poder de la Dama",
            "クイーンの機動力",
            "后的全能攻击"
        ),
        summary: ltext!(
            "Use your queen's combined rook + bishop power to deliver checkmate on g7 supported by the pawn on f6.",
            "Usa el poder combinado de la dama para dar jaque mate en g7 apoyada por tu peón en f6.",
            "f6のポーンの援護を受けて、クイーンをg7へ進めてチェックメイトしましょう！",
            "借助f6兵的掩护，用后直插g7完成将杀！"
        ),
        principle: ltext!(
            "The queen moves like a rook and bishop combined, making her the strongest piece—always pair her with a defender for mating nets.",
            "La dama combina torre y alfil, siendo la pieza más fuerte. Apóyala con otra pieza o peón para rematar.",
            "クイーンはルークとビショップを合わせた最強の駒。味方の支えがあると決定打になります。",
            "后兼备车与象的走法，是威力最大的棋子；配合保护者能织出将杀网。"
        ),
        fen: "6k1/1Q6/5P2/8/8/8/8/6K1 w - - 0 1",
        player_color: Color::White,
        steps: &[LessonStep {
            expected_uci: "b7g7",
            auto_reply_uci: None,
            explanation: ltext!(
                "Checkmate! The queen glides along the seventh rank to g7, safely protected by the f6 pawn.",
                "¡Jaque mate! La dama recorre la séptima fila hasta g7, protegida por el peón de f6.",
                "チェックメイト！f6のポーンに守られたg7クイーンは取れません。",
                "将死！后沿第7横线直达g7，受f6兵保护，黑王无处可逃。"
            ),
            hint: ltext!(
                "Slide the queen along the seventh rank from b7 to g7.",
                "Desliza la dama por la séptima fila, de b7 a g7.",
                "b7のクイーンを横にまっすぐg7へ進めてください。",
                "将后沿第7横线从b7移到g7。"
            ),
        }],
    },
    ChessLesson {
        id: "mov_castling",
        track: ChessTrack::Movements,
        title: ltext!(
            "King Safety & Castling",
            "Seguridad del Rey y Enroque",
            "キャスリング（入城）",
            "王的安全与王车易位"
        ),
        summary: ltext!(
            "Castle kingside (move the king two squares from e1 to g1) to tuck your king behind pawns and bring the rook out.",
            "Enrócate corto (mueve el rey dos casillas de e1 a g1) para proteger al rey y activar la torre.",
            "キングサイドへキャスリング（e1からg1へ2マス移動）して玉を安全にしましょう！",
            "进行短易位（王从e1走两格至g1），保护王并激活车。"
        ),
        principle: ltext!(
            "You can castle only if neither the king nor the rook has moved, squares between are empty, and the king does not start in, pass through, or land in check.",
            "Puedes enrocar solo si ni el rey ni la torre se movieron, las casillas intermedias están vacías y el rey no cruza ni queda en jaque.",
            "玉もルークも未移動で、間のマスが空いており、通過マスも含め攻撃されていなければキャスリングできます。",
            "王和车均未移动、中间格为空且王不处于/经过/落入被攻击格时，方可易位。"
        ),
        fen: "r1bqk2r/pppp1ppp/2n2n2/2b1p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4",
        player_color: Color::White,
        steps: &[LessonStep {
            expected_uci: "e1g1",
            auto_reply_uci: None,
            explanation: ltext!(
                "Perfect castling (O-O)! Your king is shielded and your h1 rook leaps into f1 ready to play.",
                "¡Enroque perfecto (O-O)! Tu rey queda protegido y la torre salta a f1 lista para actuar.",
                "キャスリング成功（O-O）！玉が守られ、ルークもf1へ出て活躍の準備完了です。",
                "完美易位（O-O）！王已安全藏身，h1车也来到f1准备投入战斗。"
            ),
            hint: ltext!(
                "Click your King on e1, then click g1 to castle kingside.",
                "Haz clic en tu rey en e1 y luego en g1 para enrocar corto.",
                "e1のキングをクリックし、次にg1をクリックしてください。",
                "点击e1王，再点击g1完成短易位。"
            ),
        }],
    },

    // =========================================================================
    // TRACK 2: OPENINGS / "ENTRADAS" (6 lessons)
    // =========================================================================
    ChessLesson {
        id: "open_italian",
        track: ChessTrack::Openings,
        title: ltext!(
            "Italian Game (Giuoco Piano)",
            "Apertura Italiana",
            "イタリアンゲーム",
            "意大利开局"
        ),
        summary: ltext!(
            "Learn the most classic beginner opening: control the center, develop knights and bishops fast, and target f7.",
            "Aprende la apertura clásica por excelencia: domina el centro, desarrolla rápido y apunta a f7.",
            "最も古典的で学びやすい序盤定跡。中央制圧と素早い駒展開でf7を狙います。",
            "最经典的入门开局：控制中心、快速出子并瞄准f7。"
        ),
        principle: ltext!(
            "In the opening: (1) Control the center, (2) Develop knights before bishops, (3) Aim for quick castling.",
            "En la apertura: (1) Controla el centro, (2) Desarrolla caballos y alfiles, (3) Enrócate pronto.",
            "序盤の3原則：①中央を制圧、②軽い駒を展開、③早めにキャスリング。",
            "开局三原则：抢占中心、先出轻子、尽早易位。"
        ),
        fen: "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        player_color: Color::White,
        steps: &[
            LessonStep {
                expected_uci: "e2e4",
                auto_reply_uci: Some("e7e5"),
                explanation: ltext!(
                    "1. e4 claims the center and opens diagonals for both the queen and the light-squared bishop.",
                    "1. e4 ocupa el centro y abre diagonales para la dama y el alfil de casillas claras.",
                    "1. e4 で中央を主張し、クイーンとビショップの道を開きます。",
                    "1. e4 占据中心，同时打开后与白格象的斜线。"
                ),
                hint: ltext!("Start with the king's pawn: e2 to e4.", "Empieza con el peón de rey: e2 a e4.", "キング前のポーンをe4へ。", "走王前兵 e2-e4。"),
            },
            LessonStep {
                expected_uci: "g1f3",
                auto_reply_uci: Some("b8c6"),
                explanation: ltext!(
                    "2. Nf3 develops a knight toward the center with tempo, immediately attacking Black's e5 pawn.",
                    "2. Cf3 desarrolla un caballo hacia el centro con tiempo, atacando el peón e5.",
                    "2. Nf3 は黒のe5ポーンを攻撃しながら自然にナイトを展開します。",
                    "2. Nf3 积极出马，立刻攻击黑方e5兵。"
                ),
                hint: ltext!("Develop your kingside knight attacking e5.", "Desarrolla el caballo de rey atacando e5.", "e5を狙ってナイトをf3へ。", "跳出王翼马攻击e5。"),
            },
            LessonStep {
                expected_uci: "f1c4",
                auto_reply_uci: None,
                explanation: ltext!(
                    "3. Bc4! The Italian Game. The bishop eyes f7 directly and clears the kingside for castling.",
                    "3. Ac4! La Apertura Italiana. El alfil apunta directo a f7 y prepara el enroque corto.",
                    "3. Bc4! イタリアンゲーム完成。f7を狙いつつキャスリングの準備も完了です。",
                    "3. Bc4! 意大利开局成形，直指f7并随时准备易位。"
                ),
                hint: ltext!("Place the light-squared bishop on the active c4 diagonal.", "Coloca el alfil de casillas claras en c4.", "白マスビショップをc4へ展開。", "将白格象出至活跃的c4格。"),
            },
        ],
    },
    ChessLesson {
        id: "open_ruy_lopez",
        track: ChessTrack::Openings,
        title: ltext!(
            "Ruy Lopez (Spanish Opening)",
            "Apertura Española (Ruy López)",
            "ルイ・ロペス",
            "西班牙开局"
        ),
        summary: ltext!(
            "Develop classically and apply lasting pressure to the c6 knight that defends Black's center pawn.",
            "Desarrolla con armonía y presiona el caballo c6 que defiende el centro negro.",
            "e5を守るc6のナイトに圧力をかけ、長期的に中央の主導権を握る名定跡です。",
            "向保护e5中心兵的c6马施压，奠定长远优势。"
        ),
        principle: ltext!(
            "Attacking the defender of a central pawn (c6 defends e5) is one of chess's strongest strategic ideas.",
            "Atacar al defensor de un peón central (c6 defiende e5) es una de las ideas estratégicas más fuertes.",
            "中央のポーンを守る駒を攻めるのは、チェスで非常に強力な戦略です。",
            "攻击中心兵的保护者（c6马保护e5兵）是极强的战略思想。"
        ),
        fen: "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        player_color: Color::White,
        steps: &[
            LessonStep {
                expected_uci: "e2e4",
                auto_reply_uci: Some("e7e5"),
                explanation: ltext!("1. e4 fights immediately for central space.", "1. e4 lucha de inmediato por el espacio central.", "1. e4 で中央の主導権を争います。", "1. e4 立即争夺中心空间。"),
                hint: ltext!("Push e2 to e4.", "Avanza e2 a e4.", "e2からe4へ。", "走 e2-e4。"),
            },
            LessonStep {
                expected_uci: "g1f3",
                auto_reply_uci: Some("b8c6"),
                explanation: ltext!("2. Nf3 develops a piece and attacks the e5 pawn. Black chooses to defend it with Nc6.", "2. Cf3 desarrolla una pieza y ataca el peón de e5. Las negras eligen defenderlo con Cc6.", "2. Nf3 は駒を展開しながらe5のポーンを狙います。黒はNc6で守ることを選びました。", "2. Nf3 出子并攻击e5兵。黑方选择用Nc6保护它。"),
                hint: ltext!("Play Nf3 (g1 to f3).", "Juega Cf3 (g1 a f3).", "g1のナイトをf3へ。", "跳马 g1-f3。"),
            },
            LessonStep {
                expected_uci: "f1b5",
                auto_reply_uci: None,
                explanation: ltext!(
                    "3. Bb5! The Ruy Lopez. You keep maximum flexibility while threatening Bxc6 later.",
                    "3. Ab5! La Ruy López. Mantienes máxima presión y preparas el enroque.",
                    "3. Bb5! ルイ・ロペス成立。c6のナイトへ鋭い圧力をかけています。",
                    "3. Bb5! 西班牙开局成立，向保护e5兵的c6马施压。"
                ),
                hint: ltext!("Put the bishop on b5 to attack the c6 knight.", "Coloca el alfil en b5 atacando el caballo de c6.", "ビショップをb5へ出しc6のナイトを狙います。", "出象到b5格压迫c6马。"),
            },
        ],
    },
    ChessLesson {
        id: "open_sicilian",
        track: ChessTrack::Openings,
        title: ltext!(
            "Sicilian Defense (Black)",
            "Defensa Siciliana (Negras)",
            "シシリアン・ディフェンス（黒）",
            "西西里防御（执黑）"
        ),
        summary: ltext!(
            "Play Black's most ambitious reply to 1. e4, fighting for the center asymmetrically with the c-pawn.",
            "Juega la respuesta más ambiciosa de las Negras contra 1. e4 luchando por d4.",
            "1. e4に対する黒の最強カウンター。cポーンでd4のマスを争います。",
            "执黑走出最积极的应手，用c兵不对称争夺中心d4格。"
        ),
        principle: ltext!(
            "When you play ...c5 against e4, you trade a wing pawn for a central pawn if White opens with d4.",
            "Al jugar ...c5 contra e4, cambias un peón lateral por uno central si Blancas abren con d4.",
            "cポーンで中央のd4を睨み、将来的に半開いたc筋を活かして反撃できます。",
            "用翼兵c5挑战d4中心格，未来还可利用半开放c线反击。"
        ),
        fen: "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1",
        player_color: Color::Black,
        steps: &[
            LessonStep {
                expected_uci: "c7c5",
                auto_reply_uci: Some("g1f3"),
                explanation: ltext!(
                    "1... c5! You immediately stop White from comfortably building d4+e4.",
                    "1... c5! Impides que Blancas construyan cómodamente d4+e4.",
                    "1... c5! 白に楽に中央を固めさせません。",
                    "1... c5! 阻止白方轻松筑成d4+e4双兵中心。"
                ),
                hint: ltext!("Reply with the c-pawn: c7 to c5.", "Responde con el peón c: de c7 a c5.", "c7のポーンをc5へ。", "走黑方c7-c5。"),
            },
            LessonStep {
                expected_uci: "d7d6",
                auto_reply_uci: None,
                explanation: ltext!(
                    "2... d6! Solid Najdorf/Dragon setup: controls e5 and opens the light-squared bishop.",
                    "2... d6! Sólido esquema que controla e5 y abre el alfil de casillas claras.",
                    "2... d6! e5を抑え、白マスビショップの道を開く堅実な準備です。",
                    "2... d6! 稳固控制e5格并打开白格象的斜线。"
                ),
                hint: ltext!("Support c5 and control e5 with d7 to d6.", "Apoya c5 y controla e5 con d7 a d6.", "d7からd6へ進めます。", "走 d7-d6。"),
            },
        ],
    },
    ChessLesson {
        id: "open_queens_gambit",
        track: ChessTrack::Openings,
        title: ltext!(
            "Queen's Gambit",
            "Gambito de Dama",
            "クイーンズ・ギャンビット",
            "后翼弃兵"
        ),
        summary: ltext!(
            "Master the foundational d4 opening: challenge Black's d5 pawn with c4 to seize the center.",
            "Domina la apertura clásica de peón de dama: desafía d5 con c4 para tomar el centro.",
            "d4からc4と進めて黒のd5ポーンに挑戦する、王道のポジショナル定跡。",
            "经典的d4体系开局：以c4挑战d5兵，抢占中心优势。"
        ),
        principle: ltext!(
            "The Queen's Gambit is not a true sacrifice—if Black captures ...dxc4, White regains the pawn easily while owning the center.",
            "El Gambito de Dama no es un sacrificio real: si Negras toman ...dxc4, Blancas recuperan el peón con gran ventaja central.",
            "もし黒が...dxc4と取っても、白は中央を支配しながら簡単に取り返せます。",
            "后翼弃兵并非真弃子：若黑吃掉c4，白方既能轻松收回又独霸中心。"
        ),
        fen: "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        player_color: Color::White,
        steps: &[
            LessonStep {
                expected_uci: "d2d4",
                auto_reply_uci: Some("d7d5"),
                explanation: ltext!("1. d4 grabs central space and is naturally protected by the Queen.", "1. d4 toma el centro y nace protegido por la Dama.", "1. d4 はクイーンに守られた堅実な中央制圧です。", "1. d4 抢占中心，且天然受后保护。"),
                hint: ltext!("Open with the queen's pawn: d2 to d4.", "Abre con el peón de dama: d2 a d4.", "d2からd4へ。", "走后前兵 d2-d4。"),
            },
            LessonStep {
                expected_uci: "c2c4",
                auto_reply_uci: None,
                explanation: ltext!(
                    "2. c4! The Queen's Gambit. You attack d5 immediately and prepare Nc3 with big central pressure.",
                    "2. c4! El Gambito de Dama. Atacas d5 de inmediato y preparas Cc3 con gran presión central.",
                    "2. c4! クイーンズ・ギャンビット成立。d5のポーンに鋭く挑戦します。",
                    "2. c4! 后翼弃兵成立，立刻冲击黑方d5中心兵。"
                ),
                hint: ltext!("Offer the c-pawn with c2 to c4.", "Ofrece el peón c con c2 a c4.", "c2からc4へ進めます。", "走 c2-c4。"),
            },
        ],
    },
    ChessLesson {
        id: "open_london",
        track: ChessTrack::Openings,
        title: ltext!(
            "London System",
            "Sistema Londres",
            "ロンドン・システム",
            "伦敦体系"
        ),
        summary: ltext!(
            "Build one of the most reliable and beginner-friendly setups in chess: d4 followed by Bf4.",
            "Construye uno de los sistemas más sólidos y fáciles de aprender: d4 seguido de Af4.",
            "初心者から上級者まで愛される、とても組みやすく堅固な定跡です。",
            "最容易上手、最稳固的开局体系之一：d4 接 Bf4。"
        ),
        principle: ltext!(
            "Bring the dark-squared bishop outside your pawn chain (to f4) BEFORE closing the chain with e3.",
            "Saca el alfil de casillas oscuras fuera de la cadena de peones (a f4) ANTES de cerrarla con e3.",
            "e3で道を閉じる前に、黒マスビショップを外（f4）へ出しておくのがコツです。",
            "在走e3封闭兵链之前，先把黑格象放在链外的f4格。"
        ),
        fen: "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        player_color: Color::White,
        steps: &[
            LessonStep {
                expected_uci: "d2d4",
                auto_reply_uci: Some("d7d5"),
                explanation: ltext!("1. d4 anchors your center firmly.", "1. d4 ancla tu centro con firmeza.", "1. d4 で中央の土台を作ります。", "1. d4 稳固扎根中心。"),
                hint: ltext!("Play d2 to d4.", "Juega d2 a d4.", "d2からd4へ。", "走 d2-d4。"),
            },
            LessonStep {
                expected_uci: "c1f4",
                auto_reply_uci: Some("g8f6"),
                explanation: ltext!("2. Bf4! The signature London move, developing actively outside the pawn chain.", "2. Af4! La jugada sello del Sistema Londres, fuera de la cadena de peones.", "2. Bf4! ロンドン・システムの代名詞となる展開です。", "2. Bf4! 伦敦体系标志性出象，抢在兵链关闭前活跃出子。"),
                hint: ltext!("Develop your dark-squared bishop to f4.", "Desarrolla tu alfil de casillas oscuras a f4.", "黒マスビショップをf4へ。", "将黑格象出至f4。"),
            },
            LessonStep {
                expected_uci: "e2e3",
                auto_reply_uci: None,
                explanation: ltext!("3. e3! Locks in a rock-solid pawn pyramid supporting d4 while opening the light-squared bishop.", "3. e3! Forma una pirámide de peones solidísima apoyando d4.", "3. e3! d4を守る盤石のピラミッドが完成しました。", "3. e3! 形成坚不可摧的兵金字塔并解放白格象。"),
                hint: ltext!("Support d4 solidly with e2 to e3.", "Refuerza d4 con e2 a e3.", "e2からe3へ進めてd4を守ります。", "走 e2-e3 巩固d4。"),
            },
        ],
    },
    ChessLesson {
        id: "open_french",
        track: ChessTrack::Openings,
        title: ltext!(
            "French Defense (Black)",
            "Defensa Francesa (Negras)",
            "フレンチ・ディフェンス（黒）",
            "法兰西防御（执黑）"
        ),
        summary: ltext!(
            "Use ...e6 and ...d5 to challenge White's e4 pawn solidly right in the center.",
            "Usa ...e6 y ...d5 para desafiar con solidez el peón blanco de e4.",
            "...e6から...d5と進めて、白のe4ポーンに堅実に挑戦します。",
            "用 ...e6 接 ...d5 稳健冲击白方e4中心兵。"
        ),
        principle: ltext!(
            "A well-prepared central counter-push (...e6 then ...d5) ensures your pawn structure stays resilient.",
            "Un contragolpe central bien preparado (...e6 y luego ...d5) mantiene tu estructura muy firme.",
            "事前に...e6で支えてから...d5と突くことで、堅固な陣形を保てます。",
            "先以 ...e6 准备再走 ...d5 反击，兵形极其稳固。"
        ),
        fen: "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1",
        player_color: Color::Black,
        steps: &[
            LessonStep {
                expected_uci: "e7e6",
                auto_reply_uci: Some("d2d4"),
                explanation: ltext!("1... e6! Prepares ...d5 with strong pawn support.", "1... e6! Prepara ...d5 con sólido apoyo de peón.", "1... e6! 次の...d5を堅実に準備します。", "1... e6! 为下一步 ...d5 做好坚实支撑。"),
                hint: ltext!("Play e7 to e6.", "Juega e7 a e6.", "e7からe6へ。", "走 e7-e6。"),
            },
            LessonStep {
                expected_uci: "d7d5",
                auto_reply_uci: None,
                explanation: ltext!("2... d5! Directly challenges White's center pawn on e4.", "2... d5! Desafía directamente el peón central de e4.", "2... d5! 白のe4ポーンに正面から挑みます。", "2... d5! 正面挑战白方e4中心兵。"),
                hint: ltext!("Strike the center with d7 to d5.", "Golpea el centro con d7 a d5.", "d7からd5へ進めます。", "走 d7-d5。"),
            },
        ],
    },

    // =========================================================================
    // TRACK 3: ENDGAMES / "SALIDAS" (5 lessons)
    // =========================================================================
    ChessLesson {
        id: "end_back_rank",
        track: ChessTrack::Endgames,
        title: ltext!(
            "Back-Rank Checkmate",
            "Mate del Pasillo",
            "バックランクメイト",
            "底线闷杀"
        ),
        summary: ltext!(
            "Punish the trapped Black king hiding behind its own three pawns with a rook checkmate on the back rank.",
            "Castiga al rey negro atrapado tras sus propios tres peones con un mate de torre en la octava fila.",
            "自分のポーンに塞がれた黒玉を、最奥列のルークで仕留めましょう！",
            "黑王被己方三兵困住，用车在底线完成闷杀！"
        ),
        principle: ltext!(
            "Always remember to give your king an escape square ('luft') in the endgame so you don't fall victim to back-rank mate.",
            "Recuerda siempre dar una casilla de escape ('aire') a tu rey en el final para evitar el mate del pasillo.",
            "終盤では玉の逃げ道（ルフト）を作っておくことが非常に大切です。",
            "残局时记得给王留一个透气格，防止遭到底线闷杀。"
        ),
        fen: "6k1/5ppp/8/8/8/8/5PPP/R5K1 w - - 0 1",
        player_color: Color::White,
        steps: &[LessonStep {
            expected_uci: "a1a8",
            auto_reply_uci: None,
            explanation: ltext!(
                "Checkmate! Ra8# leaves the king completely trapped behind its own f7, g7, and h7 pawns.",
                "¡Jaque mate! Ta8# deja al rey completamente atrapado detrás de sus peones f7, g7 y h7.",
                "チェックメイト！Ra8# で黒玉に逃げ場がありません。",
                "将死！Ra8# 将黑王彻底封死在底线。"
            ),
            hint: ltext!("Bring your rook from a1 all the way to a8.", "Lleva tu torre de a1 hasta a8.", "a1のルークをa8へ。", "将车从a1推至a8。"),
        }],
    },
    ChessLesson {
        id: "end_ladder_mate",
        track: ChessTrack::Endgames,
        title: ltext!(
            "Two-Rook Ladder Mate",
            "Mate de la Escalera (2 Torres)",
            "2本のルークで段階メイト",
            "双车滚梯杀"
        ),
        summary: ltext!(
            "Deliver the final blow in the classic Two-Rook Ladder (Lawnmower) checkmate.",
            "Da el golpe final en el clásico mate de la escalera con dos torres.",
            "2本のルークで一段ずつ追い詰める基本メイトを完成させましょう。",
            "完成经典的“双车滚梯”最后一击！"
        ),
        principle: ltext!(
            "One rook cuts off the king's rank while the second rook leaps past it to deliver check—forcing the king to the edge.",
            "Una torre corta la fila del rey mientras la segunda salta para dar jaque, empujándolo hacia el borde.",
            "1本目が逃げ道を塞ぎ、2本目がチェックをかけて端へ押し込みます。",
            "一车封线，另一车将军，交替把敌王逼至棋盘边缘将死。"
        ),
        fen: "4k3/6R1/7R/8/8/8/8/4K3 w - - 0 1",
        player_color: Color::White,
        steps: &[LessonStep {
            expected_uci: "h6h8",
            auto_reply_uci: None,
            explanation: ltext!(
                "Checkmate! Rg7 cuts off the 7th rank while Rh8# finishes the ladder mate.",
                "¡Jaque mate! Tg7 corta la 7ª fila mientras Th8# completa la escalera.",
                "チェックメイト！g7のルークが7段目を封鎖し、Rh8# で決めました。",
                "将死！g7车封住7线，h8车完成绝杀。"
            ),
            hint: ltext!("Slide the h6 rook to h8 while Rg7 guards the 7th rank.", "Desliza la torre de h6 a h8 mientras Tg7 corta la 7ª fila.", "h6のルークをh8へ上げてチェックメイト。", "将h6车推至h8将死。"),
        }],
    },
    ChessLesson {
        id: "end_kq_mate",
        track: ChessTrack::Endgames,
        title: ltext!(
            "King & Queen Mating Net",
            "Mate con Rey y Dama",
            "キング＆クイーンのメイト",
            "王后联合将杀"
        ),
        summary: ltext!(
            "Your king already takes away f7, g7 and h7. Find the queen check on the back rank that ends the game.",
            "Tu rey ya controla f7, g7 y h7. Encuentra el jaque de dama en la octava fila que termina la partida.",
            "白キングがf7・g7・h7を押さえています。8段目のクイーンのチェックで決めましょう。",
            "白王已控制f7、g7和h7，用后在底线将军完成将杀。"
        ),
        principle: ltext!(
            "A queen cannot checkmate alone—always bring your own king close to support the mating square and prevent stalemate.",
            "La dama sola no da mate: acerca siempre tu rey para apoyar la casilla final y evitar ahogar al rival.",
            "クイーン単体ではメイトできません。必ず自分のキングを近づけて援護しましょう。",
            "单后无法将死，务必让自己的王靠前支援并避免逼和。"
        ),
        fen: "6k1/8/6K1/8/5Q2/8/8/8 w - - 0 1",
        player_color: Color::White,
        steps: &[LessonStep {
            expected_uci: "f4b8",
            auto_reply_uci: None,
            explanation: ltext!(
                "Checkmate! Qb8# seals the 8th rank while your king guards f7, g7, and h7.",
                "¡Jaque mate! Db8# sella la octava fila mientras tu rey controla f7, g7 y h7.",
                "チェックメイト！Qb8# が8段目を封鎖し、白玉がf7・g7・h7を守っています。",
                "将死！Qb8# 封锁底线，白王守住f7、g7和h7。"
            ),
            hint: ltext!("Give checkmate on the 8th rank with the queen: f4 to b8.", "Da jaque mate en la octava fila con la dama: f4 a b8.", "クイーンをf4からb8へ動かしてメイト。", "将后从f4移到b8完成将杀。"),
        }],
    },
    ChessLesson {
        id: "end_pawn_promo",
        track: ChessTrack::Endgames,
        title: ltext!(
            "King & Pawn Promotion",
            "Coronación de Peón",
            "ポーンの昇格",
            "王兵残局升变"
        ),
        summary: ltext!(
            "Your pawn is one step from becoming a queen, but Black's king is guarding d8. Make the promotion safe, then promote!",
            "Tu peón está a un paso de coronar, pero el rey negro vigila d8. Asegura primero la coronación y después corona.",
            "昇格まであと1歩ですが、黒のキングがd8を見張っています。まず安全を確保してから昇格しましょう！",
            "你的兵只差一步升变，但黑王正看守d8。先确保升变安全，再升变！"
        ),
        principle: ltext!(
            "Before promoting, check who controls the promotion square. If only the enemy king does, your new queen is simply captured.",
            "Antes de coronar, mira quién controla la casilla de coronación. Si solo la controla el rey rival, capturará tu nueva dama.",
            "昇格する前に、昇格マスを誰が支配しているか確認しましょう。相手のキングだけなら、新しいクイーンは取られてしまいます。",
            "升变之前先看谁控制升变格。若只有敌王控制，新后会被直接吃掉。"
        ),
        fen: "8/3Pk3/2K5/8/8/8/8/8 w - - 0 1",
        player_color: Color::White,
        steps: &[
            LessonStep {
                expected_uci: "c6c7",
                auto_reply_uci: Some("e7e6"),
                explanation: ltext!(
                    "Well done! Your king now defends d8. Promoting at once would have been a draw: 1. d8=Q+ Kxd8.",
                    "¡Muy bien! Ahora tu rey defiende d8. Coronar enseguida habría sido tablas: 1. d8=D+ Rxd8.",
                    "お見事！これで自分のキングがd8を守っています。すぐに昇格すると 1. d8=Q+ Kxd8 で引き分けでした。",
                    "很好！你的王现在保护d8。若立即升变，1. d8=Q+ Kxd8 就是和棋。"
                ),
                hint: ltext!(
                    "Don't promote yet: bring your king next to d8, from c6 to c7.",
                    "No corones todavía: acerca tu rey a d8, de c6 a c7.",
                    "まだ昇格せず、キングをc6からc7へ動かしてd8を守りましょう。",
                    "先别升变：把王从c6走到c7，保护d8。"
                ),
            },
            LessonStep {
                expected_uci: "d7d8q",
                auto_reply_uci: None,
                explanation: ltext!(
                    "You have a new queen! Your king on c7 defends d8, so nobody can capture it.",
                    "¡Ya tienes una dama nueva! Tu rey en c7 defiende d8, así que nadie puede capturarla.",
                    "クイーン誕生！c7のキングがd8を守っているので取られません。",
                    "新后诞生！c7的王保护着d8，谁也吃不掉它。"
                ),
                hint: ltext!(
                    "Push your d7 pawn to d8 and choose Queen.",
                    "Avanza el peón de d7 a d8 y elige Dama.",
                    "d7のポーンをd8へ進めてクイーンに昇格。",
                    "推进d7兵至d8并选择升变为后。"
                ),
            },
        ],
    },
    ChessLesson {
        id: "end_opposition",
        track: ChessTrack::Endgames,
        title: ltext!(
            "The Opposition (Key Square)",
            "La Oposición del Rey",
            "キングのオポジション",
            "王的对峙（关键格）"
        ),
        summary: ltext!(
            "Place your king directly in front of the Black king, with one square between them, and force him to give way.",
            "Coloca tu rey justo enfrente del rey negro, con una casilla entre ambos, y oblígalo a ceder el paso.",
            "1マス空けて相手のキングと正面から向かい合い、道を譲らせましょう！",
            "让你的王与黑王隔一格正面相对，迫使黑王让路。"
        ),
        principle: ltext!(
            "When the kings face each other with one square between them, the player who does NOT have to move has the opposition: the other king must step aside.",
            "Cuando los reyes están frente a frente con una casilla entre ambos, tiene la oposición quien NO debe mover: el otro rey tiene que apartarse.",
            "1マス空けて向かい合った時、手番でない側がオポジションを握り、相手のキングは道を譲らなければなりません。",
            "双王隔一格相对时，不需要走棋的一方握有对峙，另一方的王必须让开。"
        ),
        fen: "8/4k3/8/8/3KP3/8/8/8 w - - 0 1",
        player_color: Color::White,
        steps: &[
            LessonStep {
                expected_uci: "d4e5",
                auto_reply_uci: Some("e7d7"),
                explanation: ltext!(
                    "You have the opposition! Black had to move, and his king had to leave your path.",
                    "¡Tienes la oposición! Le tocaba mover a las Negras y su rey ha tenido que dejarte paso.",
                    "オポジション獲得！手番の黒は、キングの道を空けるしかありませんでした。",
                    "你取得了对峙！轮到黑方走棋，黑王只能让路。"
                ),
                hint: ltext!(
                    "Face the king on e7 with one square between you: d4 to e5.",
                    "Ponte frente al rey de e7 dejando una casilla en medio: de d4 a e5.",
                    "e7のキングと1マス空けて向かい合いましょう。d4からe5へ。",
                    "与e7的黑王隔一格相对：从d4走到e5。"
                ),
            },
            LessonStep {
                expected_uci: "e5f6",
                auto_reply_uci: None,
                explanation: ltext!(
                    "Your king reaches f6, a key square. From here the e-pawn promotes whatever Black does.",
                    "Tu rey llega a f6, una casilla clave. Desde aquí el peón e corona, haga lo que haga el rival.",
                    "キングがキースクエアのf6に到達！ここからは黒がどう指してもeポーンが昇格できます。",
                    "你的王到达关键格f6。从这里起，无论黑方怎么走，e兵都能升变。"
                ),
                hint: ltext!(
                    "The Black king stepped to d7, so go around the other side: e5 to f6.",
                    "El rey negro se ha ido a d7: entra por el otro lado, de e5 a f6.",
                    "黒のキングがd7へ動いたので、反対側から回り込みましょう。e5からf6へ。",
                    "黑王走到了d7，从另一侧绕过去：e5到f6。"
                ),
            },
        ],
    },

    // =========================================================================
    // TRACK 4: TACTICS (5 lessons)
    // =========================================================================
    ChessLesson {
        id: "tac_fork",
        track: ChessTrack::Tactics,
        title: ltext!(
            "Royal Knight Fork",
            "Doble Ataque Real de Caballo",
            "ナイトの王・クイーン両取り",
            "马的王后双捉"
        ),
        summary: ltext!(
            "Jump your knight to fork Black's King AND Queen simultaneously—winning the Queen!",
            "Salta con tu caballo para dar jaque al rey y atacar la dama al mismo tiempo.",
            "ナイトの一手で黒のキングとクイーンを同時に狙いましょう！",
            "跳出一手马，同时将军并捉住黑后！"
        ),
        principle: ltext!(
            "Look for checks! Knights excel at royal forks because queens cannot defend against a knight's L-jump.",
            "¡Busca siempre los jaques! Los caballos brillan en los dobles ataques porque nadie bloquea su salto.",
            "まずはチェックを探す癖をつけましょう。ナイトの両取りは防御不能です。",
            "优先计算将军！马的双捉极难防御，是战术利器。"
        ),
        fen: "2q1k3/pp3ppp/8/8/2N5/8/PP3PPP/6K1 w - - 0 1",
        player_color: Color::White,
        steps: &[
            LessonStep {
                expected_uci: "c4d6",
                auto_reply_uci: Some("e8e7"),
                explanation: ltext!(
                    "Royal fork! Nd6+ checks the king on e8 and attacks the queen on c8 at the exact same time!",
                    "¡Doble ataque real! Cd6+ da jaque al rey en e8 y ataca la dama en c8 al mismo tiempo.",
                    "王・クイーン両取り！Nd6+ でe8のキングにチェックをかけつつc8のクイーンを狙います。",
                    "王后双捉！Nd6+ 同时将军e8黑王并捉住c8黑后！"
                ),
                hint: ltext!("Jump your c4 knight to d6 to fork the king and queen.", "Salta con el caballo de c4 a d6 para atacar rey y dama.", "c4のナイトをd6へ跳んで両取りを決めましょう。", "将c4马跳至d6，双捉黑王与黑后。"),
            },
            LessonStep {
                expected_uci: "d6c8",
                auto_reply_uci: None,
                explanation: ltext!(
                    "Queen captured! The king had to answer the check, so the queen was lost.",
                    "¡Dama capturada! El rey tenía que responder al jaque y la dama se ha perdido.",
                    "クイーン獲得！キングはチェックに対応するしかなく、クイーンは助かりませんでした。",
                    "吃掉黑后！黑王必须应将，黑后因此丢失。"
                ),
                hint: ltext!("Now capture the queen: d6 to c8.", "Ahora captura la dama: de d6 a c8.", "d6からc8へ跳んでクイーンを取りましょう。", "从d6跳到c8吃掉黑后。"),
            },
        ],
    },
    ChessLesson {
        id: "tac_pin",
        track: ChessTrack::Tactics,
        title: ltext!(
            "Absolute Pin",
            "Clavada Absoluta",
            "絶対ピン",
            "绝对牵制"
        ),
        summary: ltext!(
            "Pin Black's knight against its king with your bishop, then attack it while it cannot move!",
            "Clava el caballo negro contra su rey con tu alfil y atácalo después, cuando ya no puede moverse.",
            "ビショップで黒のナイトをキングにピン（釘付け）し、動けなくなったところを攻めましょう！",
            "用象把黑马牵制在黑王身前，再趁它无法移动时进攻！"
        ),
        principle: ltext!(
            "In an absolute pin, a piece may not leave the line of its king: that would expose it to check, which is illegal. A knight cannot move at all; a queen, rook or bishop may still slide along that line.",
            "En una clavada absoluta, la pieza no puede salir de la línea de su rey: lo dejaría en jaque, y eso es ilegal. Un caballo no puede moverse; una dama, torre o alfil a veces sí, sin salir de esa línea.",
            "絶対ピンでは、駒はキングとの直線上から離れられません。離れるとキングがチェックになり、反則だからです。ナイトは全く動けませんが、クイーン、ルーク、ビショップはその線上なら動けることがあります。",
            "绝对牵制中，棋子不能离开与王相连的直线，否则王会被将军，属于违例。马完全不能动；后、车、象有时仍可沿这条线移动。"
        ),
        fen: "4k3/pp3ppp/2n5/8/3P4/8/PP3PPP/4KB2 w - - 0 1",
        player_color: Color::White,
        steps: &[
            LessonStep {
                expected_uci: "f1b5",
                auto_reply_uci: Some("g7g6"),
                explanation: ltext!(
                    "Pinned! The knight on c6 cannot move: if it did, your bishop would be attacking the king on e8.",
                    "¡Clavado! El caballo de c6 no puede moverse: si lo hiciera, tu alfil atacaría al rey de e8.",
                    "ピン成功！c6のナイトが動くとe8のキングがビショップに攻撃されるため、動けません。",
                    "牵制成功！c6的马不能动，否则你的象就会攻击e8的王。"
                ),
                hint: ltext!(
                    "Put your bishop on the diagonal of the knight and the king: f1 to b5.",
                    "Pon tu alfil en la diagonal del caballo y el rey: de f1 a b5.",
                    "ナイトとキングが並ぶ斜線へ。f1からb5へ動かしましょう。",
                    "把象放到马和王所在的斜线上：f1到b5。"
                ),
            },
            LessonStep {
                expected_uci: "d4d5",
                auto_reply_uci: None,
                explanation: ltext!(
                    "The pinned knight is attacked by a pawn and cannot run away. You will win it next move!",
                    "Un peón ataca al caballo clavado, que no puede escapar. ¡Lo ganarás en la próxima jugada!",
                    "ピンされたナイトをポーンで攻撃！逃げられないので、次の手で取れます。",
                    "兵攻击被牵制的马，它无法逃走，下一步就能吃掉！"
                ),
                hint: ltext!(
                    "Attack the frozen knight with your least valuable piece: pawn d4 to d5.",
                    "Ataca al caballo inmóvil con tu pieza de menos valor: el peón, de d4 a d5.",
                    "動けないナイトを一番価値の低い駒で攻撃しましょう。ポーンをd4からd5へ。",
                    "用价值最低的棋子攻击动弹不得的马：兵从d4到d5。"
                ),
            },
        ],
    },
    ChessLesson {
        id: "tac_skewer",
        track: ChessTrack::Tactics,
        title: ltext!(
            "The Skewer (X-Ray Attack)",
            "Pincho (Ataque de Rayos X)",
            "串刺し（スキュワー）",
            "串击战术"
        ),
        summary: ltext!(
            "Check the Black king along the rank so it must step aside, letting your rook capture the queen behind it!",
            "Da jaque al rey negro en la fila para obligarlo a apartarse y capturar la dama detrás.",
            "キングにチェックをかけて退かし、後ろにいるクイーンを取りましょう！",
            "将军迫使黑王让开，顺势吃掉其身后的黑后！"
        ),
        principle: ltext!(
            "A skewer is a reverse pin: the MORE valuable piece (often the king) is in front and forced to move away.",
            "El pincho es una clavada al revés: la pieza más valiosa está delante y debe apartarse.",
            "串刺しはピンの逆版。価値の高い駒が前にいるため、逃げざるを得ません。",
            "串击是反向牵制：高价值棋子在前面，被迫逃离后丢掉后方子力。"
        ),
        fen: "4k2q/8/8/8/8/8/8/R5K1 w - - 0 1",
        player_color: Color::White,
        steps: &[
            LessonStep {
                expected_uci: "a1a8",
                auto_reply_uci: Some("e8e7"),
                explanation: ltext!(
                    "Skewer! The Black king MUST move out of check, exposing the queen on h8!",
                    "¡Pincho perfecto! El rey debe apartarse dejando expuesta a la dama en h8.",
                    "串刺し成功！キングが逃げたので後ろのクイーンが丸裸です。",
                    "完美串击！黑王被迫躲开，后方h8黑后无处可逃。"
                ),
                hint: ltext!("Give check on a8 to line up the king and queen.", "Da jaque en a8 alineando rey y dama.", "a8へ進んでキングとクイーンを串刺しに！", "推车到a8将王和后串在一条线上。"),
            },
            LessonStep {
                expected_uci: "a8h8",
                auto_reply_uci: None,
                explanation: ltext!(
                    "Queen captured! Skewers win massive material when pieces share a rank, file, or diagonal.",
                    "¡Dama capturada! Los pinchos ganan material decisivo en filas, columnas o diagonales.",
                    "クイーン獲得！縦・横・斜線に並んだ敵を見逃さないようにしましょう。",
                    "成功吃后！多留意同线或同斜线的串击机会。"
                ),
                hint: ltext!("Now capture the exposed queen on h8.", "Ahora captura la dama indefensa en h8.", "h8のクイーンを取りましょう。", "吃掉暴露的h8黑后。"),
            },
        ],
    },
    ChessLesson {
        id: "tac_mate_in_1",
        track: ChessTrack::Tactics,
        title: ltext!(
            "Scholar's Mate Finish (Mate in 1)",
            "Mate del Pastor (Mate en 1)",
            "スカラーズ・メイト（1手詰み）",
            "四步杀（一步将杀）"
        ),
        summary: ltext!(
            "With your bishop eyeing f7, capture on f7 with your queen for instant checkmate!",
            "Con tu alfil mirando a f7, captura con la dama en f7 para un jaque mate inmediato.",
            "ビショップに守られたクイーンでf7を取り、1手詰みを決めましょう！",
            "象已瞄准f7，用后直取f7完成经典一步将杀！"
        ),
        principle: ltext!(
            "The f7 (and f2) square is guarded ONLY by the king at the start of the game—protect it carefully!",
            "La casilla f7 (y f2) solo la defiende el rey al inicio de la partida. ¡Vigílala siempre!",
            "序盤のf7（白ならf2）はキングだけで守られている最弱点です。",
            "开局阶段f7（白方f2）仅由王单独防守，是最薄弱的格子。"
        ),
        fen: "r1bqkb1r/pppp1ppp/2n2n2/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR w KQkq - 4 4",
        player_color: Color::White,
        steps: &[LessonStep {
            expected_uci: "h5f7",
            auto_reply_uci: None,
            explanation: ltext!(
                "Checkmate! Qxf7# is defended by the c4 bishop, so the king cannot capture.",
                "¡Jaque mate! Dxf7# está defendida por el alfil de c4 y el rey no puede tomarla.",
                "チェックメイト！c4ビショップに守られているため黒玉は取れません。",
                "将死！f7后受c4象保护，黑王无法反吃。"
            ),
            hint: ltext!("Capture the weak f7 pawn with your Queen.", "Captura el débil peón f7 con tu Dama.", "クイーンで弱点のf7ポーンを取りましょう。", "用后吃掉薄弱的f7兵。"),
        }],
    },
    ChessLesson {
        id: "tac_discovered",
        track: ChessTrack::Tactics,
        title: ltext!(
            "Discovered Attack",
            "Ataque a la Descubierta",
            "開き攻撃（ディスカバードアタック）",
            "闪击战术"
        ),
        summary: ltext!(
            "Move your knight so it attacks the queen while uncovering the check from the rook behind it!",
            "Mueve tu caballo para atacar la dama y, a la vez, destapar el jaque de la torre que tiene detrás.",
            "ナイトを動かしてクイーンを狙いながら、後ろのルークのチェックを開きましょう！",
            "移动马攻击黑后，同时闪出身后车的将军！"
        ),
        principle: ltext!(
            "A discovered attack creates two threats in a single move: the piece that moves AND the hidden slider behind it.",
            "Un ataque a la descubierta crea dos amenazas en una sola jugada: la pieza que se mueve y la que se libera.",
            "駒を動かすことで後ろのルーク・ビショップ・クイーンの筋を開き、同時に2つの脅威を作ります。",
            "闪击一步制造双重威胁：移开之子与后方显露的远程子力。"
        ),
        fen: "1q2k3/pp3ppp/8/4N3/8/8/PP3PPP/4R1K1 w - - 0 1",
        player_color: Color::White,
        steps: &[
            LessonStep {
                expected_uci: "e5c6",
                auto_reply_uci: Some("e8f8"),
                explanation: ltext!(
                    "Discovered check! The rook on e1 checks the king, and the knight on c6 attacks the queen on b8.",
                    "¡Jaque a la descubierta! La torre de e1 da jaque al rey y el caballo de c6 ataca la dama de b8.",
                    "ディスカバードチェック！e1のルークがチェックし、c6のナイトがb8のクイーンを狙っています。",
                    "闪将成功！e1的车将军，c6的马同时攻击b8的黑后。"
                ),
                hint: ltext!(
                    "Move the e5 knight to the square that attacks b8 and where the king can't take it: c6.",
                    "Lleva el caballo de e5 a una casilla que ataque b8 y donde el rey no pueda capturarlo: c6.",
                    "b8を攻撃できて、キングに取られないマスへ。e5からc6へ動かしましょう。",
                    "把e5的马走到能攻击b8且黑王吃不到的格子：c6。"
                ),
            },
            LessonStep {
                expected_uci: "c6b8",
                auto_reply_uci: None,
                explanation: ltext!(
                    "Queen captured! Black could only answer one of the two threats.",
                    "¡Dama capturada! Las Negras solo podían responder a una de las dos amenazas.",
                    "クイーン獲得！黒は2つの脅威のうち1つにしか対応できませんでした。",
                    "吃掉黑后！黑方只能应对两个威胁中的一个。"
                ),
                hint: ltext!(
                    "Now capture the queen: c6 to b8.",
                    "Ahora captura la dama: de c6 a b8.",
                    "c6からb8へ跳んでクイーンを取りましょう。",
                    "从c6跳到b8吃掉黑后。"
                ),
            },
        ],
    },
];
