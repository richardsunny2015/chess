use crate::{bitboard::Bitboard, board::Board, constants::RANK, pieceboard::PieceBoard};

#[derive(Clone, Copy, Debug)]
struct Coord {
    rank: u32,
    file: u32,
}

impl Coord {
    fn from_bitboard(bitboard: Bitboard) -> Self {
        Self {
            rank: bitboard.0.trailing_zeros() / 8,
            file: bitboard.0.trailing_zeros() % 8,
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
    let (king, opp_pieces, current_side) = if board.white_turn {
        (board.white_pieces.king_board, board.black_pieces, board.white)
    } else {
        (board.black_pieces.king_board, board.white_pieces, board.black)
    };
    let coord = Coord::from_bitboard(king);

    pawn_checks_king(king, board.white_turn, opp_pieces, coord)
        || rook_checks_king(current_side, opp_pieces, coord)
}

fn pawn_checks_king(
    king: Bitboard,
    white_turn: bool,
    opp_pieces: PieceBoard,
    coord: Coord,
) -> bool {
    let Coord { rank, file } = coord;
    if white_turn {
        // not on last rank
        if rank < 7 {
            if file > 0 {
                let left_diag = (king << RANK) >> 1;
                if left_diag.0 & opp_pieces.pawn_board.0 > 0 {
                    return true;
                }
            }
            if file < 7 {
                let right_diag = (king << RANK) << 1;
                if right_diag.0 & opp_pieces.pawn_board.0 > 0 {
                    return true;
                }
            }
        }
    } else {
        // not first rank
        if rank > 0 {
            if file > 0 {
                let left_diag = (king >> RANK) >> 1;
                if left_diag.0 & opp_pieces.pawn_board.0 > 0 {
                    return true;
                }
            }
            if file < 7 {
                let right_diag = (king >> RANK) << 1;
                if right_diag.0 & opp_pieces.pawn_board.0 > 0 {
                    return true;
                }
            }
        }
    }
    false
}

fn rook_checks_king(current_side: Bitboard, opp_pieces: PieceBoard, coord: Coord) -> bool {
    let mut rooks = opp_pieces.rook_board | opp_pieces.queen_board;
    let combined_boards = current_side | opp_pieces.combine_boards();
    while rooks.0 > 0 {
        let rook = Bitboard::from(rooks.0.isolate_highest_one());
        rooks ^= rook;
        let rook_coord = Coord::from_bitboard(rook);
        let mut movement_board = Bitboard::from(0);
        if coord.rank == rook_coord.rank {
            if rook_coord.file > coord.file {
                let diff = rook_coord.file - coord.file;
                for i in 1..diff {
                    movement_board |= rook >> i.into();
                }
            } else {
                let diff = coord.file - rook_coord.file;
                for i in 1..diff {
                    movement_board |= rook << i.into();
                }
            }
            if movement_board & combined_boards == 0 {
                return true;
            }
        } else if coord.file == rook_coord.file {
            if rook_coord.rank > coord.rank {
                let diff = rook_coord.rank - coord.rank;
                for i in 1..diff {
                    movement_board |= rook >> (RANK * i as u64);
                }
            } else {
                let diff = coord.rank - rook_coord.rank;
                for i in 1..diff {
                    movement_board |= rook << (RANK * i as u64);
                }
            }
            if movement_board & combined_boards == 0 {
                return true;
            }
        }
    }
    false
}

mod tests {
    use super::*;

    #[test]
    fn pawn_checks_white_king_checks_on_diag() {
        let white_king = Bitboard::from(0b0001_0000);
        let black_pawn = Bitboard::from(0b0010_0000 << RANK);
        let white_king_coord = Coord::from_bitboard(white_king);
        let mut black_pieces = PieceBoard::default();
        black_pieces.pawn_board = black_pawn;
        assert!(pawn_checks_king(
            white_king,
            true,
            black_pieces,
            white_king_coord
        ));
    }
    #[test]
    fn pawn_checks_black_king() {
        let black_king = Bitboard::from(0b0010_0000 << (RANK * 4));
        let white_pawn = Bitboard::from(0b0100_0000 << (RANK * 3));
        let white_king_coord = Coord::from_bitboard(black_king);
        let mut white_pieces = PieceBoard::default();
        white_pieces.pawn_board = white_pawn;
        assert!(pawn_checks_king(
            black_king,
            false,
            white_pieces,
            white_king_coord
        ));
    }
    #[test]
    fn pawn_does_not_check_in_wrong_spot() {
        let white_king = Bitboard::from(0b0001_0000);
        let black_pawn = Bitboard::from(0b0001_0000 << RANK);
        let white_king_coord = Coord::from_bitboard(white_king);
        let mut black_pieces = PieceBoard::default();
        black_pieces.pawn_board = black_pawn;
        assert!(!pawn_checks_king(
            white_king,
            true,
            black_pieces,
            white_king_coord
        ));
    }

    #[test]
    fn rook_checks_king_valid_spaces() {
        let white_king = Bitboard::from(0b0001_0000);
        let black_rook = Bitboard::from(0b0010_0000);
        let white_king_coord = Coord::from_bitboard(white_king);
        let mut black_pieces = PieceBoard::default();
        black_pieces.rook_board = black_rook;
        assert!(rook_checks_king(white_king, black_pieces, white_king_coord));

        // give empty spaces, should still check
        black_pieces.rook_board = black_rook << 2;
        assert!(rook_checks_king(white_king, black_pieces, white_king_coord));

        // insert piece in between
        black_pieces.pawn_board = black_rook << 1;
        assert!(!rook_checks_king(white_king, black_pieces, white_king_coord));

    }
}
