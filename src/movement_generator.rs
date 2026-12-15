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
    let mut temp = board;
    while pawns.0 > 0 {
        let pawn = Bitboard::from(pawns.0.isolate_highest_one());
        pawns ^= pawn;
        let forward = if board.white_turn {
            pawn << RANK
        } else {
            pawn >> RANK
        };
        let forward_twice = if board.white_turn {forward << RANK } else { forward >> RANK};
        let left_diag = forward >> 1;
        let right_diag = forward << 1;
        let one_forward_move = Move {
            start_position: pawn,
            end_position: forward,
            move_coord: MoveCoord::generate_coord(pawn, forward)
        };
        let two_forward_move = Move {
            start_position: pawn,
            end_position: forward_twice,
            move_coord: MoveCoord::generate_coord(pawn, forward_twice)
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
        if temp.make_move(&one_forward_move.to_string()).is_ok() {
            moves.push(one_forward_move.to_string());
        }
        temp = board;

        if temp.make_move(&two_forward_move.to_string()).is_ok() {
            moves.push(two_forward_move.to_string());
        }
        temp = board;

        if temp.make_move(&left_diag_move.to_string()).is_ok() {
            moves.push(left_diag_move.to_string());
        }
        temp = board;
        if temp.make_move(&right_diag_move.to_string()).is_ok() {
            moves.push(right_diag_move.to_string());
        }
        temp = board;
    }
}

