use crate::{
    bitboard::Bitboard,
    board::Board,
    constants::{Pieces, RANK},
    r#move::{Move, MoveCoord, generate_bishop_movement_board, generate_rook_movement_board},
    pieceboard::PieceBoard,
};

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
    let (current_pieces, opp_pieces) = if board.white_turn {
        (board.white_pieces, board.black_pieces)
    } else {
        (board.black_pieces, board.white_pieces)
    };

    pawn_checks_king(current_pieces, board.white_turn, opp_pieces)
        || rook_checks_king(current_pieces, opp_pieces)
        || bishop_checks_king(current_pieces, opp_pieces)
        || knight_checks_king(current_pieces, opp_pieces)
}

fn pawn_checks_king(current_pieces: PieceBoard, white_turn: bool, opp_pieces: PieceBoard) -> bool {
    let coord = Coord::from_bitboard(current_pieces.king_board);
    let Coord { rank, file } = coord;
    let king = current_pieces.king_board;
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

fn rook_checks_king(current_pieces: PieceBoard, opp_pieces: PieceBoard) -> bool {
    let mut rooks = opp_pieces.rook_board | opp_pieces.queen_board;
    let combined_boards = current_pieces.combine_boards() | opp_pieces.combine_boards();
    while rooks.0 > 0 {
        let rook = Bitboard::from(rooks.0.isolate_highest_one());
        rooks ^= rook;
        let rook_move = Move {
            is_take: true,
            start_position: rook,
            end_position: current_pieces.king_board,
            piece: Pieces::Rook,
            move_coord: MoveCoord::generate_coord(rook, current_pieces.king_board),
        };
        let move_coord = rook_move.move_coord;
        if move_coord.get_rank_diff() == 0 || move_coord.get_file_diff() == 0 {
            let movement_board = generate_rook_movement_board(rook_move);
            if movement_board & combined_boards == 0 {
                return true;
            }
        }
    }
    false
}

fn bishop_checks_king(current_pieces: PieceBoard, opp_pieces: PieceBoard) -> bool {
    let mut bishops = opp_pieces.bishop_board | opp_pieces.queen_board;
    let combined_boards = current_pieces.combine_boards() | opp_pieces.combine_boards();
    while bishops.0 > 0 {
        let bishop = Bitboard::from(bishops.0.isolate_highest_one());
        bishops ^= bishop;
        let bishop_move = Move {
            is_take: true,
            start_position: bishop,
            end_position: current_pieces.king_board,
            piece: Pieces::Bishop,
            move_coord: MoveCoord::generate_coord(bishop, current_pieces.king_board),
        };
        if bishop_move.move_coord.get_file_diff() == bishop_move.move_coord.get_rank_diff() {
            let movement_board = generate_bishop_movement_board(bishop_move);
            if movement_board & combined_boards == 0 {
                return true;
            }
        }
    }
    false
}

fn knight_checks_king(current_pieces: PieceBoard, opp_pieces: PieceBoard) -> bool {
    let king = current_pieces.king_board;
    let mut knights = opp_pieces.knight_board;
    while knights.0 > 0 {
        let knight = Bitboard::from(knights.0.isolate_highest_one());
        knights ^= knight;
        let knight_move = Move {
            is_take: true,
            start_position: knight,
            end_position: king,
            piece: Pieces::Knight,
            move_coord: MoveCoord::generate_coord(knight, king),
        };
        let move_coord = knight_move.move_coord;
        let file_diff = move_coord.get_file_diff();
        let rank_diff = move_coord.get_rank_diff();
        if (file_diff == 2 && rank_diff == 1) || file_diff == 1 && rank_diff == 2 {
            return true;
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
        let mut black_pieces = PieceBoard::default();
        let mut white_pieces = PieceBoard::default();
        white_pieces.king_board = white_king;
        black_pieces.pawn_board = black_pawn;
        assert!(pawn_checks_king(white_pieces, true, black_pieces));
    }
    #[test]
    fn pawn_checks_black_king() {
        let black_king = Bitboard::from(0b0010_0000 << (RANK * 4));
        let white_pawn = Bitboard::from(0b0100_0000 << (RANK * 3));
        let mut white_pieces = PieceBoard::default();
        white_pieces.pawn_board = white_pawn;
        let mut black_pieces = PieceBoard::default();
        black_pieces.king_board = black_king;
        assert!(pawn_checks_king(black_pieces, false, white_pieces,));
    }
    #[test]
    fn pawn_does_not_check_in_wrong_spot() {
        let white_king = Bitboard::from(0b0001_0000);
        let black_pawn = Bitboard::from(0b0001_0000 << RANK);
        let mut black_pieces = PieceBoard::default();
        black_pieces.pawn_board = black_pawn;
        let mut white_pieces = PieceBoard::default();
        white_pieces.king_board = white_king;
        assert!(!pawn_checks_king(white_pieces, true, black_pieces));
    }

    #[test]
    fn rook_checks_king_valid_spaces() {
        let white_king = Bitboard::from(0b0001_0000);
        let black_rook = Bitboard::from(0b0010_0000);
        let mut black_pieces = PieceBoard::default();
        black_pieces.rook_board = black_rook;
        let mut white_pieces = PieceBoard::default();
        white_pieces.king_board = white_king;
        assert!(rook_checks_king(white_pieces, black_pieces));

        // give empty spaces, should still check
        black_pieces.rook_board = black_rook << 2;
        assert!(rook_checks_king(white_pieces, black_pieces));

        // insert piece in between
        black_pieces.pawn_board = black_rook << 1;
        assert!(!rook_checks_king(white_pieces, black_pieces));
    }
    #[test]
    fn bishop_checks_king_valid_spaces() {
        let white_king = Bitboard::from(0b0001_0000);
        // 1 space diagonal
        let black_bishop = Bitboard::from(0b0010_0000 << RANK);
        let mut black_pieces = PieceBoard::default();
        black_pieces.bishop_board = black_bishop;
        let mut white_pieces = PieceBoard::default();
        white_pieces.king_board = white_king;

        assert!(bishop_checks_king(white_pieces, black_pieces));

        // give more space
        black_pieces.bishop_board <<= RANK + 1;
        assert!(bishop_checks_king(white_pieces, black_pieces));

        black_pieces.bishop_board >>= 1;
        assert!(!bishop_checks_king(white_pieces, black_pieces));
    }

    #[test]
    fn knights_checks_king_valid_spaces() {
        let white_king = Bitboard::from(0b0001_0000);
        // 2 space up, 1 right
        let black_knight = Bitboard::from(0b0010_0000 << (RANK * 2));
        let mut black_pieces = PieceBoard::default();
        black_pieces.knight_board = black_knight;
        let mut white_pieces = PieceBoard::default();
        white_pieces.king_board = white_king;
        assert!(knight_checks_king(white_pieces, black_pieces));

        black_pieces.knight_board >>= 2;

        assert!(knight_checks_king(white_pieces, black_pieces));

        black_pieces.knight_board >>= 1;
        assert!(!knight_checks_king(white_pieces, black_pieces));
    }
}
