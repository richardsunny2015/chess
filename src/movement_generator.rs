use std::cmp::min;

use crate::{
    bitboard::Bitboard,
    board::Board,
    constants::{
        BLACK_KING_START, BLACK_PAWN_END_RANK, BishopDir, Pieces, RANK, RookDir, WHITE_KING_START,
        WHITE_PAWN_END_RANK,
    },
    r#move::{Coord, Move, MoveCoord},
};

pub fn generate_moves(board: Board) -> Vec<String> {
    let mut moves = Vec::new();
    generate_pawn_moves(&mut moves, board);
    generate_knight_moves(&mut moves, board);
    generate_king_moves(&mut moves, board);
    generate_bishop_moves(&mut moves, board);
    generate_rook_moves(&mut moves, board);
    generate_queen_moves(&mut moves, board);
    moves
}

fn attempt_move_generation(
    moves: &mut Vec<String>,
    start_position: Bitboard,
    end_position: Bitboard,
    promotion: Option<Pieces>,
    board: Board,
) {
    let next_move = Move {
        start_position,
        end_position,
        move_coord: MoveCoord::generate_coord(start_position, end_position),
        promotion,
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
        let coord = Coord::from_bitboard(forward);
        let mut promotion = None;
        if (board.white_turn && WHITE_PAWN_END_RANK == coord.rank)
            || (!board.white_turn && BLACK_PAWN_END_RANK == coord.rank)
        {
            promotion = Some(Pieces::Queen);
        }

        attempt_move_generation(moves, pawn, forward, promotion, board);
        attempt_move_generation(moves, pawn, forward_twice, promotion, board);
        attempt_move_generation(moves, pawn, left_diag, promotion, board);
        attempt_move_generation(moves, pawn, right_diag, promotion, board);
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

        attempt_move_generation(moves, knight, two_up_one_left, None, board);
        attempt_move_generation(moves, knight, two_up_one_right, None, board);
        attempt_move_generation(moves, knight, two_down_one_left, None, board);
        attempt_move_generation(moves, knight, two_down_one_right, None, board);
        attempt_move_generation(moves, knight, two_left_one_up, None, board);
        attempt_move_generation(moves, knight, two_left_one_down, None, board);
        attempt_move_generation(moves, knight, two_right_one_up, None, board);
        attempt_move_generation(moves, knight, two_right_one_down, None, board);
    }
}

fn generate_king_moves(moves: &mut Vec<String>, board: Board) {
    let (king, king_start_position) = if board.white_turn {
        (
            board.white_pieces.king_board,
            Bitboard::from(WHITE_KING_START),
        )
    } else {
        (
            board.black_pieces.king_board,
            Bitboard::from(BLACK_KING_START),
        )
    };
    if king.0 & king_start_position.0 > 0 {
        let two_west = king >> 2;
        let two_east = king << 2;
        attempt_move_generation(moves, king, two_west, None, board);
        attempt_move_generation(moves, king, two_east, None, board);
    }
    let north = king << RANK;
    let north_east = (king << RANK) << 1;
    let east = king << 1;
    let south_east = (king >> RANK) << 1;
    let south = king >> RANK;
    let south_west = (king >> RANK) >> 1;
    let west = king >> 1;
    let north_west = (king << RANK) >> 1;

    attempt_move_generation(moves, king, north, None, board);
    attempt_move_generation(moves, king, north_east, None, board);
    attempt_move_generation(moves, king, east, None, board);
    attempt_move_generation(moves, king, south_east, None, board);
    attempt_move_generation(moves, king, south, None, board);
    attempt_move_generation(moves, king, south_west, None, board);
    attempt_move_generation(moves, king, west, None, board);
    attempt_move_generation(moves, king, north_west, None, board);
}

fn generate_bishop_moves(moves: &mut Vec<String>, board: Board) {
    let mut bishops = if board.white_turn {
        board.white_pieces.bishop_board
    } else {
        board.black_pieces.bishop_board
    };
    while bishops.0 > 0 {
        let bishop = Bitboard::from(bishops.0.isolate_highest_one());
        bishops ^= bishop;
        attempt_bishop_move_gen(moves, bishop, BishopDir::Northeast, board);
        attempt_bishop_move_gen(moves, bishop, BishopDir::Northwest, board);
        attempt_bishop_move_gen(moves, bishop, BishopDir::Southeast, board);
        attempt_bishop_move_gen(moves, bishop, BishopDir::Southwest, board);
    }
}

fn attempt_bishop_move_gen(
    moves: &mut Vec<String>,
    start_position: Bitboard,
    direction: BishopDir,
    board: Board,
) {
    let coord = Coord::from_bitboard(start_position);
    let edge_diff = find_bishop_edge(coord, &direction);
    for i in 1..edge_diff + 1 {
        let end_position = find_bishop_end_position(start_position, i, &direction);
        attempt_move_generation(moves, start_position, end_position, None, board);
    }
}

fn find_bishop_edge(coord: Coord, direction: &BishopDir) -> u32 {
    match direction {
        BishopDir::Northeast => min(7 - coord.rank, 7 - coord.file),
        BishopDir::Northwest => min(7 - coord.rank, coord.file),
        BishopDir::Southeast => min(coord.rank, 7 - coord.file),
        BishopDir::Southwest => min(coord.rank, coord.file),
    }
}

fn find_bishop_end_position(
    start_position: Bitboard,
    diff: u32,
    direction: &BishopDir,
) -> Bitboard {
    match direction {
        BishopDir::Northeast => (start_position << (RANK * diff as u64)) << diff as u64,
        BishopDir::Northwest => (start_position << (RANK * diff as u64)) >> diff as u64,
        BishopDir::Southeast => (start_position >> (RANK * diff as u64)) << diff as u64,
        BishopDir::Southwest => (start_position >> (RANK * diff as u64)) >> diff as u64,
    }
}

fn generate_rook_moves(moves: &mut Vec<String>, board: Board) {
    let mut rooks = if board.white_turn {
        board.white_pieces.rook_board
    } else {
        board.black_pieces.rook_board
    };
    while rooks.0 > 0 {
        let rook = Bitboard::from(rooks.0.isolate_highest_one());
        rooks ^= rook;
        attempt_rook_move_gen(moves, rook, RookDir::North, board);
        attempt_rook_move_gen(moves, rook, RookDir::East, board);
        attempt_rook_move_gen(moves, rook, RookDir::South, board);
        attempt_rook_move_gen(moves, rook, RookDir::West, board);
    }
}

fn attempt_rook_move_gen(
    moves: &mut Vec<String>,
    start_position: Bitboard,
    direction: RookDir,
    board: Board,
) {
    let coord = Coord::from_bitboard(start_position);
    let edge_diff = find_rook_edge(coord, &direction);
    for i in 1..edge_diff + 1 {
        let end_position = find_rook_end_position(start_position, i, &direction);
        attempt_move_generation(moves, start_position, end_position, None, board);
    }
}

fn find_rook_edge(coord: Coord, direction: &RookDir) -> u32 {
    match direction {
        RookDir::North => 7 - coord.rank,
        RookDir::East => 7 - coord.file,
        RookDir::South => coord.rank,
        RookDir::West => coord.file,
    }
}

fn find_rook_end_position(start_position: Bitboard, diff: u32, direction: &RookDir) -> Bitboard {
    match direction {
        RookDir::North => start_position << (RANK * diff as u64),
        RookDir::East => start_position << diff as u64,
        RookDir::South => start_position >> (RANK * diff as u64),
        RookDir::West => start_position >> diff as u64,
    }
}

fn generate_queen_moves(moves: &mut Vec<String>, board: Board) {
    let mut queens = if board.white_turn {
        board.white_pieces.queen_board
    } else {
        board.black_pieces.queen_board
    };
    while queens.0 > 0 {
        let queen = Bitboard::from(queens.0.isolate_highest_one());
        queens ^= queen;
        attempt_bishop_move_gen(moves, queen, BishopDir::Northeast, board);
        attempt_bishop_move_gen(moves, queen, BishopDir::Northwest, board);
        attempt_bishop_move_gen(moves, queen, BishopDir::Southeast, board);
        attempt_bishop_move_gen(moves, queen, BishopDir::Southwest, board);

        attempt_rook_move_gen(moves, queen, RookDir::North, board);
        attempt_rook_move_gen(moves, queen, RookDir::East, board);
        attempt_rook_move_gen(moves, queen, RookDir::South, board);
        attempt_rook_move_gen(moves, queen, RookDir::West, board);
    }
}
