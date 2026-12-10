use crate::{
    bitboard::Bitboard,
    board::Board,
    constants::{Pieces, RANK},
    r#move::{Move, MoveCoord, generate_bishop_movement_board, generate_rook_movement_board},
    pieceboard::PieceBoard,
};


pub fn generate_moves(board: Board) -> Vec<String> {
    let mut moves = Vec::new();
    generate_pawn_moves(&mut moves, board);
    moves
}

fn generate_pawn_moves(moves: &mut Vec<String>, board: Board) {
    let (piece_board, opp_side) = if board.white_turn {
        (board.white_pieces.pawn_board, board.black)
    } else {
        (board.black_pieces.pawn_board, board.white)
    };
}

