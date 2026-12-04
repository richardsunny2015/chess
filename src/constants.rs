pub(crate) const RANK: u64 = 8;
#[derive(Clone, PartialEq, Copy)]
pub(crate) enum Pieces {
    Pawn,
    Knight,
    King,
    Rook,
    Bishop,
    Queen,
}