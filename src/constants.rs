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