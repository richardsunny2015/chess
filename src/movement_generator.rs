use crate::{
    bitboard::Bitboard,
    board::Board,
    constants::{ RANK},
    r#move::{Move, MoveCoord},
};


pub fn generate_moves(board: Board) -> Vec<String> {
    let mut moves = Vec::new();
    generate_pawn_moves(&mut moves, board);
    moves
}

fn generate_pawn_moves(moves: &mut Vec<String>, board: Board) {
    let mut pawns = if board.white_turn {
        board.white_pieces.pawn_board
    } else {
        board.black_pieces.pawn_board
    };
    let temp = board;
    while pawns.0 > 0 {
        let pawn = Bitboard::from(pawns.0.isolate_highest_one());
        pawns ^= pawn;
        let one_up = pawn << RANK;
        let left_diag = (pawn << RANK) >> 1;
        let right_diag = (pawn << RANK) << 1;
        let one_up_move = Move {
            start_position: pawn,
            end_position: one_up,
            move_coord: MoveCoord::generate_coord(pawn, one_up)
        };
        let left_diag_move = Move {
            start_position: pawn,
            end_position: left_diag,
            move_coord: MoveCoord::generate_coord(pawn, left_diag)
        };
        let right_diag_move = Move {
            start_position: pawn,
            end_position: right_diag,
            move_coord: MoveCoord::generate_coord(pawn, right_diag)
        };

        // if temp.make_move(one_up_move.to_string()).is_ok() {


        // }

    }
}

