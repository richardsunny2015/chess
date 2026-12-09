use crate::bitboard::Bitboard;

#[derive(Copy, Clone)]
pub struct PieceBoard {
    pub pawn_board: Bitboard,
    pub knight_board: Bitboard,
    pub king_board: Bitboard,
    pub rook_board: Bitboard,
    pub bishop_board: Bitboard,
    pub queen_board: Bitboard,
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
