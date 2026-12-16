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
    generate_king_moves(&mut moves, board);
    moves
}

fn attempt_move_generation(
    moves: &mut Vec<String>,
    start_position: Bitboard,
    end_position: Bitboard,
    board: Board,
) {
    let next_move = Move {
        start_position,
        end_position,
        move_coord: MoveCoord::generate_coord(start_position, end_position),
    };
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

        attempt_move_generation(moves, pawn, forward, board);
        attempt_move_generation(moves, pawn, forward_twice, board);
        attempt_move_generation(moves, pawn, left_diag, board);
        attempt_move_generation(moves, pawn, right_diag, board);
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

        attempt_move_generation(moves, knight, two_up_one_left, board);
        attempt_move_generation(moves, knight, two_up_one_right, board);
        attempt_move_generation(moves, knight, two_down_one_left, board);
        attempt_move_generation(moves, knight, two_down_one_right, board);
        attempt_move_generation(moves, knight, two_left_one_up, board);
        attempt_move_generation(moves, knight, two_left_one_down, board);
        attempt_move_generation(moves, knight, two_right_one_up, board);
        attempt_move_generation(moves, knight, two_right_one_down, board);
    }
}

fn generate_king_moves(moves: &mut Vec<String>, board: Board) {
    let king = if board.white_turn {
        board.white_pieces.king_board
    } else {
        board.black_pieces.king_board
    };
    let north = king << RANK;
    let north_east = (king << RANK) << 1;
    let east = king << 1;
    let south_east = (king >> RANK) << 1;
    let south = king >> RANK;
    let south_west = (king >> RANK) >> 1;
    let west = king >> 1;
    let north_west = (king << RANK) >> 1;

    attempt_move_generation(moves, king, north, board);
    attempt_move_generation(moves, king, north_east, board);
    attempt_move_generation(moves, king, east, board);
    attempt_move_generation(moves, king, south_east, board);
    attempt_move_generation(moves, king, south, board);
    attempt_move_generation(moves, king, south_west, board);
    attempt_move_generation(moves, king, west, board);
    attempt_move_generation(moves, king, north_west, board);
}
