use crate::bitboard::Bitboard;

#[derive(Copy, Clone)]
pub(crate) struct PieceBoard {
    pub(crate) pawn_board: Bitboard,
    pub(crate) knight_board: Bitboard,
    pub(crate) king_board: Bitboard,
    pub(crate) rook_board: Bitboard,
    pub(crate) bishop_board: Bitboard,
    pub(crate) queen_board: Bitboard,
}

impl Default for PieceBoard {
    fn default() -> Self {
        PieceBoard {
            pawn_board: Bitboard::from(0),
            knight_board: Bitboard::from(0),
            rook_board: Bitboard::from(0),
            king_board: Bitboard::from(0),
            bishop_board: Bitboard::from(0),
            queen_board: Bitboard::from(0),
        }
    }
}

impl PieceBoard {
    pub(crate) fn combine_boards(&self) -> Bitboard {
        self.pawn_board
            | self.bishop_board
            | self.king_board
            | self.knight_board
            | self.queen_board
            | self.rook_board
    }
}
