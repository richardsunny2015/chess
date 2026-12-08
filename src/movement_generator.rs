use crate::{bitboard::Bitboard, board::Board, constants::RANK, pieceboard::PieceBoard};

struct Coord {
    rank: u32,
    file: u32
}

impl Coord {
    fn from_bitboard(bitboard: Bitboard) -> Self {
        Self {
            rank: bitboard.0.trailing_zeros() / 8,
            file: bitboard.0.trailing_zeros() % 8
        }
    }
}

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

// checks to see if king of current side is in check
fn king_checked(board: Board) -> bool {
    let (king, opp_pieces) = if board.white_turn {
        (board.white_pieces.king_board, board.black_pieces)
    } else {
        (board.black_pieces.king_board, board.white_pieces)
    };
    let coord = Coord::from_bitboard(king);

    pawn_checks_king(king, board.white_turn, opp_pieces, coord)
}

fn pawn_checks_king(king: Bitboard, white_turn: bool, opp_pieces: PieceBoard, coord: Coord) -> bool {
    let Coord { rank, file } = coord;
    if white_turn {
        // not on last rank
        if rank < 7 {
            if file > 0 {
                let left_diag = (king << RANK) >> 1;
                if left_diag.0 & opp_pieces.pawn_board.0 > 0 {
                    return true
                }
            } else if file < 7 {
                let right_diag = (king << RANK) << 1;
                if right_diag.0 & opp_pieces.pawn_board.0 > 0 {
                    return true
                }
            }
        }
    } else {
        // not first rank
        if rank > 0 {
            if file > 0 {
                let left_diag = (king >> RANK) >> 1;
                if left_diag.0 & opp_pieces.pawn_board.0 > 0 {
                    return true
                }
            } else if file < 7 {
                let right_diag = (king >> RANK) << 1;
                if right_diag.0 & opp_pieces.pawn_board.0 > 0 {
                    return true
                }
            }
        }
    }
    false
}

// fn rook_checks_king(king: Bitboard, white_turn: bool, opp_pieces: PieceBoard, coord: Coord) -> bool {

// }