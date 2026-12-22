pub(crate) const RANK: u64 = 8;
#[derive(Clone, PartialEq, Copy)]
pub enum Pieces {
    Pawn,
    Knight,
    King,
    Rook,
    Bishop,
    Queen,
}

pub enum BishopDir {
    Northeast,
    Northwest,
    Southeast,
    Southwest,
}

pub enum RookDir {
    North,
    East,
    South,
    West
}

pub const FILES: [&str; 8] = ["a", "b", "c", "d", "e", "f", "g", "h"];

pub const WHITE_KING_START: u64 = 0b0001_0000;
pub const BLACK_KING_START: u64 = WHITE_KING_START << (RANK * 7);

pub const WHITE_LEFT_ROOK_START: u64 = 0b0000_0001;
pub const WHITE_RIGHT_ROOK_START: u64 = 0b1000_0000;

pub const BLACK_LEFT_ROOK_START: u64 = WHITE_LEFT_ROOK_START << (RANK * 7);
pub const BLACK_RIGHT_ROOK_START: u64 = WHITE_RIGHT_ROOK_START << (RANK * 7);