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

pub const FILES: [&str; 8] = ["a", "b", "c", "d", "e", "f", "g", "h"];