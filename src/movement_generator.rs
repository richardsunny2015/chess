use crate::{
    bitboard::Bitboard,
    board::Board,
    constants::RANK,
    r#move::{Move, MoveCoord},
};

pub fn generate_moves(board: Board) -> Vec<String> {
    let mut moves = Vec::new();
    generate_pawn_moves(&mut moves, board);
    generate_knight_moves(&mut moves, board);
    moves
}

fn attempt_move_generation(moves: &mut Vec<String>, next_move: Move, board: Board) {
    let mut temp = board;
    if next_move.end_position.0 > 0 && temp.make_move(&next_move.to_string()).is_ok() {
        moves.push(next_move.to_string());
    }
}

fn generate_pawn_moves(moves: &mut Vec<String>, board: Board) {
    let mut pawns = if board.white_turn {
        board.white_pieces.pawn_board
    } else {
        board.black_pieces.pawn_board
    };
    while pawns.0 > 0 {
        let pawn = Bitboard::from(pawns.0.isolate_highest_one());
        pawns ^= pawn;
        let forward = if board.white_turn {
            pawn << RANK
        } else {
            pawn >> RANK
        };
        let forward_twice = if board.white_turn {
            forward << RANK
        } else {
            forward >> RANK
        };
        let left_diag = forward >> 1;
        let right_diag = forward << 1;
        let one_forward_move = Move {
            start_position: pawn,
            end_position: forward,
            move_coord: MoveCoord::generate_coord(pawn, forward),
        };
        let two_forward_move = Move {
            start_position: pawn,
            end_position: forward_twice,
            move_coord: MoveCoord::generate_coord(pawn, forward_twice),
        };
        let left_diag_move = Move {
            start_position: pawn,
            end_position: left_diag,
            move_coord: MoveCoord::generate_coord(pawn, left_diag),
        };
        let right_diag_move = Move {
            start_position: pawn,
            end_position: right_diag,
            move_coord: MoveCoord::generate_coord(pawn, right_diag),
        };
        attempt_move_generation(moves, one_forward_move, board);
        attempt_move_generation(moves, two_forward_move, board);
        attempt_move_generation(moves, left_diag_move, board);
        attempt_move_generation(moves, right_diag_move, board);
    }
}

fn generate_knight_moves(moves: &mut Vec<String>, board: Board) {
    let mut knights = if board.white_turn {
        board.white_pieces.knight_board
    } else {
        board.black_pieces.knight_board
    };
    while knights.0 > 0 {
        let knight = Bitboard::from(knights.0.isolate_highest_one());
        knights ^= knight;
        let two_up_one_left = (knight << (RANK * 2)) >> 1;
        let two_up_one_right = (knight << (RANK * 2)) << 1;
        let two_down_one_left = (knight >> (RANK * 2)) >> 1;
        let two_down_one_right = (knight >> (RANK * 2)) << 1;
        let two_left_one_up = (knight << RANK) >> 2;
        let two_left_one_down = (knight >> RANK) >> 2;
        let two_right_one_up = (knight << RANK) << 2;
        let two_right_one_down = (knight >> RANK) << 2;
        let two_up_one_left_move = Move {
            start_position: knight,
            end_position: two_up_one_left,
            move_coord: MoveCoord::generate_coord(knight, two_up_one_left),
        };
        let two_up_one_right_move = Move {
            start_position: knight,
            end_position: two_up_one_right,
            move_coord: MoveCoord::generate_coord(knight, two_up_one_right),
        };
        let two_down_one_left_move = Move {
            start_position: knight,
            end_position: two_down_one_left,
            move_coord: MoveCoord::generate_coord(knight, two_down_one_left),
        };
        let two_down_one_right_move = Move {
            start_position: knight,
            end_position: two_down_one_right,
            move_coord: MoveCoord::generate_coord(knight, two_down_one_right),
        };
        let two_left_one_up_move = Move {
            start_position: knight,
            end_position: two_left_one_up,
            move_coord: MoveCoord::generate_coord(knight, two_left_one_up),
        };
        let two_left_one_down_move = Move {
            start_position: knight,
            end_position: two_left_one_down,
            move_coord: MoveCoord::generate_coord(knight, two_left_one_down),
        };
        let two_right_one_up_move = Move {
            start_position: knight,
            end_position: two_right_one_up,
            move_coord: MoveCoord::generate_coord(knight, two_right_one_up),
        };
        let two_right_one_down_move = Move {
            start_position: knight,
            end_position: two_right_one_down,
            move_coord: MoveCoord::generate_coord(knight, two_right_one_down),
        };

        attempt_move_generation(moves, two_up_one_left_move, board);
        attempt_move_generation(moves, two_up_one_right_move, board);
        attempt_move_generation(moves, two_down_one_left_move, board);
        attempt_move_generation(moves, two_down_one_right_move, board);
        attempt_move_generation(moves, two_left_one_up_move, board);
        attempt_move_generation(moves, two_left_one_down_move, board);
        attempt_move_generation(moves, two_right_one_up_move, board);
        attempt_move_generation(moves, two_right_one_down_move, board);
    }
}
