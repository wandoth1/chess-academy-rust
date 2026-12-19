use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use crate::i18n::Lang;

pub const STARTING_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

// Castling rights bitmask.
pub const CASTLE_WK: u8 = 0b0001;
pub const CASTLE_WQ: u8 = 0b0010;
pub const CASTLE_BK: u8 = 0b0100;
pub const CASTLE_BQ: u8 = 0b1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Color {
    White,
    Black,
}

impl Color {
    #[inline]
    pub fn opposite(self) -> Self {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PieceKind {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

impl PieceKind {
    #[inline]
    pub fn value_cp(self) -> i32 {
        match self {
            PieceKind::Pawn => 100,
            PieceKind::Knight => 320,
            PieceKind::Bishop => 330,
            PieceKind::Rook => 500,
            PieceKind::Queen => 900,
            PieceKind::King => 20_000,
        }
    }

    #[inline]
    pub fn material_points(self) -> i32 {
        match self {
            PieceKind::Pawn => 1,
            PieceKind::Knight | PieceKind::Bishop => 3,
            PieceKind::Rook => 5,
            PieceKind::Queen => 9,
            PieceKind::King => 0,
        }
    }

    pub fn fen_char(self) -> char {
        match self {
            PieceKind::Pawn => 'p',
            PieceKind::Knight => 'n',
            PieceKind::Bishop => 'b',
            PieceKind::Rook => 'r',
            PieceKind::Queen => 'q',
            PieceKind::King => 'k',
        }
    }

    pub fn san_letter(self) -> &'static str {
        match self {
            PieceKind::Pawn => "",
            PieceKind::Knight => "N",
            PieceKind::Bishop => "B",
            PieceKind::Rook => "R",
            PieceKind::Queen => "Q",
            PieceKind::King => "K",
        }
    }

    pub fn from_char(c: char) -> Option<Self> {
        match c.to_ascii_lowercase() {
            'p' => Some(PieceKind::Pawn),
            'n' => Some(PieceKind::Knight),
            'b' => Some(PieceKind::Bishop),
            'r' => Some(PieceKind::Rook),
            'q' => Some(PieceKind::Queen),
            'k' => Some(PieceKind::King),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Piece {
    pub color: Color,
    pub kind: PieceKind,
}

impl Piece {
    #[inline]
    pub const fn new(color: Color, kind: PieceKind) -> Self {
        Self { color, kind }
    }

    #[cfg(test)]
    pub fn to_fen_char(self) -> char {
        let c = self.kind.fen_char();
        match self.color {
            Color::White => c.to_ascii_uppercase(),
            Color::Black => c,
        }
    }

    pub fn from_fen_char(c: char) -> Option<Self> {
        let kind = PieceKind::from_char(c)?;
        let color = if c.is_ascii_uppercase() {
            Color::White
        } else {
            Color::Black
        };
        Some(Self { color, kind })
    }
}

/// Square indexing: 0 = a1, 7 = h1, 56 = a8, 63 = h8.
#[inline]
pub fn sq_index(file: u8, rank: u8) -> u8 {
    rank * 8 + file
}

#[inline]
pub fn sq_file(sq: u8) -> u8 {
    sq & 7
}

#[inline]
pub fn sq_rank(sq: u8) -> u8 {
    sq >> 3
}

pub fn sq_name(sq: u8) -> String {
    let f = (b'a' + sq_file(sq)) as char;
    let r = (b'1' + sq_rank(sq)) as char;
    format!("{f}{r}")
}

pub fn parse_sq(s: &str) -> Option<u8> {
    let b = s.as_bytes();
    if b.len() != 2 {
        return None;
    }
    let file = b[0].wrapping_sub(b'a');
    let rank = b[1].wrapping_sub(b'1');
    if file < 8 && rank < 8 {
        Some(sq_index(file, rank))
    } else {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChessMove {
    pub from: u8,
    pub to: u8,
    pub promotion: Option<PieceKind>,
    pub is_en_passant: bool,
    pub is_castle: bool,
}

impl ChessMove {
    #[inline]
    pub const fn new(from: u8, to: u8) -> Self {
        Self {
            from,
            to,
            promotion: None,
            is_en_passant: false,
            is_castle: false,
        }
    }

    pub fn to_uci(self) -> String {
        let mut s = format!("{}{}", sq_name(self.from), sq_name(self.to));
        if let Some(p) = self.promotion {
            s.push(p.fen_char());
        }
        s
    }

    pub fn matches_uci(self, uci: &str) -> bool {
        self.to_uci() == uci.to_ascii_lowercase()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameStatus {
    Ongoing,
    Checkmate(Color),
    Stalemate,
    DrawFiftyMove,
    DrawInsufficientMaterial,
    DrawRepetition,
}

#[derive(Clone, Debug)]
pub struct Position {
    pub board: [Option<Piece>; 64],
    pub side_to_move: Color,
    pub castling: u8,
    pub en_passant: Option<u8>,
    pub halfmove_clock: u16,
    pub fullmove_number: u16,
    pub position_history: Vec<u64>,
}

impl Default for Position {
    fn default() -> Self {
        Self::starting()
    }
}

impl Position {
    pub fn starting() -> Self {
        Self::from_fen(STARTING_FEN).expect("starting FEN is valid")
    }

    pub fn from_fen(fen: &str) -> Result<Self, String> {
        let parts: Vec<&str> = fen.split_whitespace().collect();
        if parts.len() < 4 {
            return Err(format!("Invalid FEN (too few fields): {fen}"));
        }

        let mut board = [None; 64];
        let ranks: Vec<&str> = parts[0].split('/').collect();
        if ranks.len() != 8 {
            return Err(format!("Invalid FEN (expected 8 ranks): {fen}"));
        }

        for (i, rank_str) in ranks.iter().enumerate() {
            let rank = (7 - i) as u8;
            let mut file: u8 = 0;
            for ch in rank_str.chars() {
                if let Some(digit) = ch.to_digit(10) {
                    file += digit as u8;
                } else if let Some(piece) = Piece::from_fen_char(ch) {
                    if file >= 8 {
                        return Err(format!("FEN rank overflow: {rank_str}"));
                    }
                    board[sq_index(file, rank) as usize] = Some(piece);
                    file += 1;
                } else {
                    return Err(format!("Unknown FEN char '{ch}'"));
                }
            }
            if file != 8 {
                return Err(format!("FEN rank width != 8: {rank_str}"));
            }
        }

        let side_to_move = match parts[1] {
            "w" => Color::White,
            "b" => Color::Black,
            other => return Err(format!("Invalid side to move: {other}")),
        };

        let mut castling = 0u8;
        if parts[2] != "-" {
            for ch in parts[2].chars() {
                match ch {
                    'K' => castling |= CASTLE_WK,
                    'Q' => castling |= CASTLE_WQ,
                    'k' => castling |= CASTLE_BK,
                    'q' => castling |= CASTLE_BQ,
                    _ => return Err(format!("Invalid castling char '{ch}'")),
                }
            }
        }

        let en_passant = if parts[3] == "-" {
            None
        } else {
            Some(parse_sq(parts[3]).ok_or_else(|| format!("Invalid en passant square: {}", parts[3]))?)
        };

        let halfmove_clock = parts.get(4).and_then(|s| s.parse().ok()).unwrap_or(0);
        let fullmove_number = parts.get(5).and_then(|s| s.parse().ok()).unwrap_or(1);

        let mut pos = Self {
            board,
            side_to_move,
            castling,
            en_passant,
            halfmove_clock,
            fullmove_number,
            position_history: Vec::new(),
        };
        let hash = pos.position_hash();
        pos.position_history.push(hash);
        Ok(pos)
    }

    #[cfg(test)]
    pub fn to_fen(&self) -> String {
        let mut s = String::with_capacity(64);
        for rank in (0..8u8).rev() {
            let mut empty = 0;
            for file in 0..8u8 {
                match self.board[sq_index(file, rank) as usize] {
                    None => empty += 1,
                    Some(p) => {
                        if empty > 0 {
                            s.push((b'0' + empty) as char);
                            empty = 0;
                        }
                        s.push(p.to_fen_char());
                    }
                }
            }
            if empty > 0 {
                s.push((b'0' + empty) as char);
            }
            if rank > 0 {
                s.push('/');
            }
        }

        s.push(' ');
        s.push(match self.side_to_move {
            Color::White => 'w',
            Color::Black => 'b',
        });

        s.push(' ');
        if self.castling == 0 {
            s.push('-');
        } else {
            if self.castling & CASTLE_WK != 0 {
                s.push('K');
            }
            if self.castling & CASTLE_WQ != 0 {
                s.push('Q');
            }
            if self.castling & CASTLE_BK != 0 {
                s.push('k');
            }
            if self.castling & CASTLE_BQ != 0 {
                s.push('q');
            }
        }

        s.push(' ');
        match self.en_passant {
            Some(ep) => s.push_str(&sq_name(ep)),
            None => s.push('-'),
        }

        s.push(' ');
        s.push_str(&self.halfmove_clock.to_string());
        s.push(' ');
        s.push_str(&self.fullmove_number.to_string());
        s
    }

    /// Hash key used for threefold repetition detection.
    pub fn position_hash(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        self.board.hash(&mut hasher);
        self.side_to_move.hash(&mut hasher);
        self.castling.hash(&mut hasher);
        self.en_passant.filter(|_| self.can_take_in_passing()).hash(&mut hasher);
        hasher.finish()
    }

    /// Whether an en passant capture is legal. The square behind a pawn that has just advanced
    /// two is always noted, but it only makes the position different if someone can use it.
    fn can_take_in_passing(&self) -> bool {
        let Some(to) = self.en_passant else {
            return false;
        };
        let me = self.side_to_move;
        let rank = if me == Color::White { 4 } else { 3 };
        let file = sq_file(to);
        [file.checked_sub(1), Some(file + 1).filter(|f| *f < 8)].into_iter().flatten().any(|f| {
            let from = sq_index(f, rank);
            let capture =
                ChessMove { from, to, promotion: None, is_en_passant: true, is_castle: false };
            self.piece_at(from) == Some(Piece::new(me, PieceKind::Pawn))
                && !self.make_move_unchecked(capture).is_in_check(me)
        })
    }

    #[inline]
    pub fn piece_at(&self, sq: u8) -> Option<Piece> {
        self.board[sq as usize]
    }

    pub fn king_square(&self, color: Color) -> Option<u8> {
        for sq in 0..64u8 {
            if let Some(p) = self.board[sq as usize] {
                if p.color == color && p.kind == PieceKind::King {
                    return Some(sq);
                }
            }
        }
        None
    }

    pub fn square_attacked_by(&self, sq: u8, attacker: Color) -> bool {
        let f = sq_file(sq) as i8;
        let r = sq_rank(sq) as i8;

        // Pawn attacks.
        let pawn_rank = match attacker {
            Color::White => r - 1,
            Color::Black => r + 1,
        };
        if (0..8).contains(&pawn_rank) {
            for df in [-1i8, 1i8] {
                let pf = f + df;
                if (0..8).contains(&pf) {
                    if let Some(p) = self.board[sq_index(pf as u8, pawn_rank as u8) as usize] {
                        if p.color == attacker && p.kind == PieceKind::Pawn {
                            return true;
                        }
                    }
                }
            }
        }

        // Knight attacks.
        const KNIGHT_OFFSETS: [(i8, i8); 8] = [
            (-2, -1),
            (-2, 1),
            (-1, -2),
            (-1, 2),
            (1, -2),
            (1, 2),
            (2, -1),
            (2, 1),
        ];
        for (df, dr) in KNIGHT_OFFSETS {
            let nf = f + df;
            let nr = r + dr;
            if (0..8).contains(&nf) && (0..8).contains(&nr) {
                if let Some(p) = self.board[sq_index(nf as u8, nr as u8) as usize] {
                    if p.color == attacker && p.kind == PieceKind::Knight {
                        return true;
                    }
                }
            }
        }

        // King attacks.
        for df in -1i8..=1 {
            for dr in -1i8..=1 {
                if df == 0 && dr == 0 {
                    continue;
                }
                let kf = f + df;
                let kr = r + dr;
                if (0..8).contains(&kf) && (0..8).contains(&kr) {
                    if let Some(p) = self.board[sq_index(kf as u8, kr as u8) as usize] {
                        if p.color == attacker && p.kind == PieceKind::King {
                            return true;
                        }
                    }
                }
            }
        }

        // Sliding bishop/queen attacks (diagonals).
        const DIAG: [(i8, i8); 4] = [(-1, -1), (-1, 1), (1, -1), (1, 1)];
        for (df, dr) in DIAG {
            let mut cf = f + df;
            let mut cr = r + dr;
            while (0..8).contains(&cf) && (0..8).contains(&cr) {
                if let Some(p) = self.board[sq_index(cf as u8, cr as u8) as usize] {
                    if p.color == attacker
                        && (p.kind == PieceKind::Bishop || p.kind == PieceKind::Queen)
                    {
                        return true;
                    }
                    break;
                }
                cf += df;
                cr += dr;
            }
        }

        // Sliding rook/queen attacks (orthogonals).
        const ORTHO: [(i8, i8); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
        for (df, dr) in ORTHO {
            let mut cf = f + df;
            let mut cr = r + dr;
            while (0..8).contains(&cf) && (0..8).contains(&cr) {
                if let Some(p) = self.board[sq_index(cf as u8, cr as u8) as usize] {
                    if p.color == attacker
                        && (p.kind == PieceKind::Rook || p.kind == PieceKind::Queen)
                    {
                        return true;
                    }
                    break;
                }
                cf += df;
                cr += dr;
            }
        }

        false
    }

    pub fn is_in_check(&self, color: Color) -> bool {
        match self.king_square(color) {
            Some(ksq) => self.square_attacked_by(ksq, color.opposite()),
            None => false,
        }
    }

    pub fn generate_legal_moves(&self) -> Vec<ChessMove> {
        let pseudo = self.generate_pseudo_legal_moves();
        let mover = self.side_to_move;
        let mut legal = Vec::with_capacity(pseudo.len());
        for mv in pseudo {
            let next = self.make_move_unchecked(mv);
            if !next.is_in_check(mover) {
                legal.push(mv);
            }
        }
        legal
    }

    pub fn find_legal_move_uci(&self, uci: &str) -> Option<ChessMove> {
        self.generate_legal_moves()
            .into_iter()
            .find(|m| m.matches_uci(uci))
    }

    fn generate_pseudo_legal_moves(&self) -> Vec<ChessMove> {
        let mut moves = Vec::with_capacity(48);
        let us = self.side_to_move;
        let them = us.opposite();

        for sq in 0..64u8 {
            let Some(piece) = self.board[sq as usize] else {
                continue;
            };
            if piece.color != us {
                continue;
            }

            let f = sq_file(sq) as i8;
            let r = sq_rank(sq) as i8;

            match piece.kind {
                PieceKind::Pawn => {
                    let dir: i8 = match us {
                        Color::White => 1,
                        Color::Black => -1,
                    };
                    let start_rank: i8 = match us {
                        Color::White => 1,
                        Color::Black => 6,
                    };
                    let promo_rank: i8 = match us {
                        Color::White => 7,
                        Color::Black => 0,
                    };

                    let r1 = r + dir;
                    if (0..8).contains(&r1) {
                        let fwd = sq_index(f as u8, r1 as u8);
                        if self.board[fwd as usize].is_none() {
                            if r1 == promo_rank {
                                for pk in [
                                    PieceKind::Queen,
                                    PieceKind::Rook,
                                    PieceKind::Bishop,
                                    PieceKind::Knight,
                                ] {
                                    moves.push(ChessMove {
                                        from: sq,
                                        to: fwd,
                                        promotion: Some(pk),
                                        is_en_passant: false,
                                        is_castle: false,
                                    });
                                }
                            } else {
                                moves.push(ChessMove::new(sq, fwd));
                                // Double pawn push.
                                if r == start_rank {
                                    let r2 = r + dir * 2;
                                    let fwd2 = sq_index(f as u8, r2 as u8);
                                    if self.board[fwd2 as usize].is_none() {
                                        moves.push(ChessMove::new(sq, fwd2));
                                    }
                                }
                            }
                        }

                        // Diagonal captures and en passant.
                        for df in [-1i8, 1i8] {
                            let cf = f + df;
                            if !(0..8).contains(&cf) {
                                continue;
                            }
                            let cap_sq = sq_index(cf as u8, r1 as u8);
                            if let Some(target) = self.board[cap_sq as usize] {
                                if target.color == them {
                                    if r1 == promo_rank {
                                        for pk in [
                                            PieceKind::Queen,
                                            PieceKind::Rook,
                                            PieceKind::Bishop,
                                            PieceKind::Knight,
                                        ] {
                                            moves.push(ChessMove {
                                                from: sq,
                                                to: cap_sq,
                                                promotion: Some(pk),
                                                is_en_passant: false,
                                                is_castle: false,
                                            });
                                        }
                                    } else {
                                        moves.push(ChessMove::new(sq, cap_sq));
                                    }
                                }
                            } else if self.en_passant == Some(cap_sq) {
                                moves.push(ChessMove {
                                    from: sq,
                                    to: cap_sq,
                                    promotion: None,
                                    is_en_passant: true,
                                    is_castle: false,
                                });
                            }
                        }
                    }
                }
                PieceKind::Knight => {
                    const OFFSETS: [(i8, i8); 8] = [
                        (-2, -1),
                        (-2, 1),
                        (-1, -2),
                        (-1, 2),
                        (1, -2),
                        (1, 2),
                        (2, -1),
                        (2, 1),
                    ];
                    for (df, dr) in OFFSETS {
                        let cf = f + df;
                        let cr = r + dr;
                        if (0..8).contains(&cf) && (0..8).contains(&cr) {
                            let to = sq_index(cf as u8, cr as u8);
                            if self.board[to as usize].is_none_or(|p| p.color == them) {
                                moves.push(ChessMove::new(sq, to));
                            }
                        }
                    }
                }
                PieceKind::Bishop => {
                    self.push_sliding(sq, &[(-1, -1), (-1, 1), (1, -1), (1, 1)], them, &mut moves);
                }
                PieceKind::Rook => {
                    self.push_sliding(sq, &[(-1, 0), (1, 0), (0, -1), (0, 1)], them, &mut moves);
                }
                PieceKind::Queen => {
                    self.push_sliding(
                        sq,
                        &[
                            (-1, -1),
                            (-1, 1),
                            (1, -1),
                            (1, 1),
                            (-1, 0),
                            (1, 0),
                            (0, -1),
                            (0, 1),
                        ],
                        them,
                        &mut moves,
                    );
                }
                PieceKind::King => {
                    for df in -1i8..=1 {
                        for dr in -1i8..=1 {
                            if df == 0 && dr == 0 {
                                continue;
                            }
                            let cf = f + df;
                            let cr = r + dr;
                            if (0..8).contains(&cf) && (0..8).contains(&cr) {
                                let to = sq_index(cf as u8, cr as u8);
                                if self.board[to as usize].is_none_or(|p| p.color == them) {
                                    moves.push(ChessMove::new(sq, to));
                                }
                            }
                        }
                    }

                    // Castling (must not start in check, pass through check, or land in check).
                    match us {
                        Color::White if sq == sq_index(4, 0) => {
                            if !self.square_attacked_by(sq_index(4, 0), them) {
                                if self.castling & CASTLE_WK != 0
                                    && self.board[sq_index(5, 0) as usize].is_none()
                                    && self.board[sq_index(6, 0) as usize].is_none()
                                    && self.board[sq_index(7, 0) as usize]
                                        == Some(Piece::new(Color::White, PieceKind::Rook))
                                    && !self.square_attacked_by(sq_index(5, 0), them)
                                    && !self.square_attacked_by(sq_index(6, 0), them)
                                {
                                    moves.push(ChessMove {
                                        from: sq_index(4, 0),
                                        to: sq_index(6, 0),
                                        promotion: None,
                                        is_en_passant: false,
                                        is_castle: true,
                                    });
                                }
                                if self.castling & CASTLE_WQ != 0
                                    && self.board[sq_index(3, 0) as usize].is_none()
                                    && self.board[sq_index(2, 0) as usize].is_none()
                                    && self.board[sq_index(1, 0) as usize].is_none()
                                    && self.board[sq_index(0, 0) as usize]
                                        == Some(Piece::new(Color::White, PieceKind::Rook))
                                    && !self.square_attacked_by(sq_index(3, 0), them)
                                    && !self.square_attacked_by(sq_index(2, 0), them)
                                {
                                    moves.push(ChessMove {
                                        from: sq_index(4, 0),
                                        to: sq_index(2, 0),
                                        promotion: None,
                                        is_en_passant: false,
                                        is_castle: true,
                                    });
                                }
                            }
                        }
                        Color::Black if sq == sq_index(4, 7)
                            && !self.square_attacked_by(sq_index(4, 7), them) => {
                                if self.castling & CASTLE_BK != 0
                                    && self.board[sq_index(5, 7) as usize].is_none()
                                    && self.board[sq_index(6, 7) as usize].is_none()
                                    && self.board[sq_index(7, 7) as usize]
                                        == Some(Piece::new(Color::Black, PieceKind::Rook))
                                    && !self.square_attacked_by(sq_index(5, 7), them)
                                    && !self.square_attacked_by(sq_index(6, 7), them)
                                {
                                    moves.push(ChessMove {
                                        from: sq_index(4, 7),
                                        to: sq_index(6, 7),
                                        promotion: None,
                                        is_en_passant: false,
                                        is_castle: true,
                                    });
                                }
                                if self.castling & CASTLE_BQ != 0
                                    && self.board[sq_index(3, 7) as usize].is_none()
                                    && self.board[sq_index(2, 7) as usize].is_none()
                                    && self.board[sq_index(1, 7) as usize].is_none()
                                    && self.board[sq_index(0, 7) as usize]
                                        == Some(Piece::new(Color::Black, PieceKind::Rook))
                                    && !self.square_attacked_by(sq_index(3, 7), them)
                                    && !self.square_attacked_by(sq_index(2, 7), them)
                                {
                                    moves.push(ChessMove {
                                        from: sq_index(4, 7),
                                        to: sq_index(2, 7),
                                        promotion: None,
                                        is_en_passant: false,
                                        is_castle: true,
                                    });
                                }
                            }
                        _ => {}
                    }
                }
            }
        }
        moves
    }

    fn push_sliding(
        &self,
        sq: u8,
        dirs: &[(i8, i8)],
        them: Color,
        moves: &mut Vec<ChessMove>,
    ) {
        let f = sq_file(sq) as i8;
        let r = sq_rank(sq) as i8;
        for &(df, dr) in dirs {
            let mut cf = f + df;
            let mut cr = r + dr;
            while (0..8).contains(&cf) && (0..8).contains(&cr) {
                let to = sq_index(cf as u8, cr as u8);
                match self.board[to as usize] {
                    None => moves.push(ChessMove::new(sq, to)),
                    Some(p) => {
                        if p.color == them {
                            moves.push(ChessMove::new(sq, to));
                        }
                        break;
                    }
                }
                cf += df;
                cr += dr;
            }
        }
    }

    /// Applies a move without legality checking (fast path for search/filter).
    pub fn make_move_unchecked(&self, mv: ChessMove) -> Self {
        let mut next = self.clone();
        let moved = next.board[mv.from as usize].expect("moving piece must exist");
        let captured = next.board[mv.to as usize];

        next.board[mv.from as usize] = None;
        let final_piece = match mv.promotion {
            Some(pk) => Piece::new(moved.color, pk),
            None => moved,
        };
        next.board[mv.to as usize] = Some(final_piece);

        // En passant capture removes the passed pawn.
        if mv.is_en_passant {
            let cap_rank = sq_rank(mv.from);
            let cap_sq = sq_index(sq_file(mv.to), cap_rank);
            next.board[cap_sq as usize] = None;
        }

        // Castling moves the rook as well.
        if mv.is_castle {
            if mv.to == sq_index(6, 0) {
                next.board[sq_index(5, 0) as usize] = next.board[sq_index(7, 0) as usize].take();
            } else if mv.to == sq_index(2, 0) {
                next.board[sq_index(3, 0) as usize] = next.board[sq_index(0, 0) as usize].take();
            } else if mv.to == sq_index(6, 7) {
                next.board[sq_index(5, 7) as usize] = next.board[sq_index(7, 7) as usize].take();
            } else if mv.to == sq_index(2, 7) {
                next.board[sq_index(3, 7) as usize] = next.board[sq_index(0, 7) as usize].take();
            }
        }

        // Update castling rights when king moves, rook moves, or rook is captured.
        if moved.kind == PieceKind::King {
            match moved.color {
                Color::White => next.castling &= !(CASTLE_WK | CASTLE_WQ),
                Color::Black => next.castling &= !(CASTLE_BK | CASTLE_BQ),
            }
        }
        if mv.from == sq_index(0, 0) || mv.to == sq_index(0, 0) {
            next.castling &= !CASTLE_WQ;
        }
        if mv.from == sq_index(7, 0) || mv.to == sq_index(7, 0) {
            next.castling &= !CASTLE_WK;
        }
        if mv.from == sq_index(0, 7) || mv.to == sq_index(0, 7) {
            next.castling &= !CASTLE_BQ;
        }
        if mv.from == sq_index(7, 7) || mv.to == sq_index(7, 7) {
            next.castling &= !CASTLE_BK;
        }

        // Update en passant square on double pawn push.
        next.en_passant = None;
        if moved.kind == PieceKind::Pawn {
            let dr = (sq_rank(mv.to) as i8 - sq_rank(mv.from) as i8).abs();
            if dr == 2 {
                let ep_rank = (sq_rank(mv.from) + sq_rank(mv.to)) / 2;
                next.en_passant = Some(sq_index(sq_file(mv.from), ep_rank));
            }
        }

        // Update clocks.
        if moved.kind == PieceKind::Pawn || captured.is_some() || mv.is_en_passant {
            next.halfmove_clock = 0;
        } else {
            next.halfmove_clock += 1;
        }

        if self.side_to_move == Color::Black {
            next.fullmove_number += 1;
        }
        next.side_to_move = self.side_to_move.opposite();

        let hash = next.position_hash();
        next.position_history.push(hash);
        next
    }

    pub fn game_status(&self) -> GameStatus {
        let legal = self.generate_legal_moves();
        if legal.is_empty() {
            if self.is_in_check(self.side_to_move) {
                return GameStatus::Checkmate(self.side_to_move.opposite());
            } else {
                return GameStatus::Stalemate;
            }
        }
        if self.halfmove_clock >= 100 {
            return GameStatus::DrawFiftyMove;
        }
        if self.is_insufficient_material() {
            return GameStatus::DrawInsufficientMaterial;
        }
        if let Some(&last_hash) = self.position_history.last() {
            let count = self.position_history.iter().filter(|&&h| h == last_hash).count();
            if count >= 3 {
                return GameStatus::DrawRepetition;
            }
        }
        GameStatus::Ongoing
    }

    /// Whether the pieces left could not give mate even with the opponent's help: a lone minor
    /// piece, or any number of bishops that all stand on squares of the same color.
    pub fn is_insufficient_material(&self) -> bool {
        let mut knights = 0;
        let mut bishops = [0, 0]; // By the color of their square.
        for sq in 0..64u8 {
            match self.piece_at(sq).map(|p| p.kind) {
                None | Some(PieceKind::King) => {}
                Some(PieceKind::Knight) => knights += 1,
                Some(PieceKind::Bishop) => bishops[usize::from((sq_file(sq) + sq_rank(sq)) % 2)] += 1,
                Some(PieceKind::Pawn | PieceKind::Rook | PieceKind::Queen) => return false,
            }
        }
        let one_color_only = bishops.contains(&0);
        one_color_only && (knights == 0 || (knights == 1 && bishops == [0, 0]))
    }

    /// Formats a legal move in Standard Algebraic Notation (SAN), e.g., `Nf3`, `exd5`, `O-O`, `Qh7#`.
    pub fn move_to_san(&self, mv: ChessMove) -> String {
        let Some(piece) = self.piece_at(mv.from) else {
            return mv.to_uci();
        };

        let mut san = if mv.is_castle {
            if sq_file(mv.to) == 6 {
                "O-O".to_string()
            } else {
                "O-O-O".to_string()
            }
        } else {
            let is_capture = self.piece_at(mv.to).is_some() || mv.is_en_passant;
            let mut s = String::new();
            if piece.kind == PieceKind::Pawn {
                if is_capture {
                    s.push((b'a' + sq_file(mv.from)) as char);
                    s.push('x');
                }
                s.push_str(&sq_name(mv.to));
                if let Some(promo) = mv.promotion {
                    s.push('=');
                    s.push_str(promo.san_letter());
                }
            } else {
                s.push_str(piece.kind.san_letter());
                // Disambiguation.
                let legal = self.generate_legal_moves();
                let ambiguous: Vec<ChessMove> = legal
                    .into_iter()
                    .filter(|other| {
                        other.from != mv.from
                            && other.to == mv.to
                            && self.piece_at(other.from).map(|p| p.kind) == Some(piece.kind)
                    })
                    .collect();
                if !ambiguous.is_empty() {
                    let same_file = ambiguous.iter().any(|o| sq_file(o.from) == sq_file(mv.from));
                    let same_rank = ambiguous.iter().any(|o| sq_rank(o.from) == sq_rank(mv.from));
                    if !same_file {
                        s.push((b'a' + sq_file(mv.from)) as char);
                    } else if !same_rank {
                        s.push((b'1' + sq_rank(mv.from)) as char);
                    } else {
                        s.push_str(&sq_name(mv.from));
                    }
                }
                if is_capture {
                    s.push('x');
                }
                s.push_str(&sq_name(mv.to));
            }
            s
        };

        let next = self.make_move_unchecked(mv);
        if next.is_in_check(next.side_to_move) {
            if next.generate_legal_moves().is_empty() {
                san.push('#');
            } else {
                san.push('+');
            }
        }
        san
    }

    #[cfg(test)]
    pub fn perft(&self, depth: u8) -> u64 {
        if depth == 0 {
            return 1;
        }
        let moves = self.generate_legal_moves();
        if depth == 1 {
            return moves.len() as u64;
        }
        let mut nodes = 0u64;
        for mv in moves {
            let next = self.make_move_unchecked(mv);
            nodes += next.perft(depth - 1);
        }
        nodes
    }

    pub fn material_diff_white(&self) -> i32 {
        let mut score = 0;
        for p in self.board.iter().flatten() {
            let v = p.kind.material_points();
            if p.color == Color::White {
                score += v;
            } else {
                score -= v;
            }
        }
        score
    }
}

/// Rewrites the piece letters of a SAN move for the UI language. Moves are stored in English SAN;
/// Spanish uses R, D, T, A, C. Japanese and Chinese keep the international letters.
pub fn localize_san(san: &str, lang: Lang) -> String {
    if lang != Lang::Es {
        return san.to_string();
    }
    san.chars()
        .map(|c| match c {
            'K' => 'R',
            'Q' => 'D',
            'R' => 'T',
            'B' => 'A',
            'N' => 'C',
            other => other,
        })
        .collect()
}
