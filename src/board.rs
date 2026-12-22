use crate::{
    bitboard::Bitboard,
    castle_state::{CastleState, is_castling_move},
    constants::{
        BLACK_KING_START, BLACK_LEFT_ROOK_START, BLACK_PAWN_END_RANK, BLACK_PAWN_START_RANK,
        BLACK_RIGHT_ROOK_START, Pieces, RANK, WHITE_KING_START, WHITE_LEFT_ROOK_START,
        WHITE_PAWN_END_RANK, WHITE_PAWN_START_RANK, WHITE_RIGHT_ROOK_START,
    },
    r#move::{
        Coord, LastMove, Move, MoveCoord, generate_bishop_movement_board,
        generate_rook_movement_board,
    },
    pieceboard::PieceBoard,
};
use anyhow::{Result, bail, ensure};

#[derive(Clone, Copy)]
pub struct Board {
    pub white: Bitboard,
    pub black: Bitboard,
    pub white_pieces: PieceBoard,
    pub black_pieces: PieceBoard,

    pub white_turn: bool,
    pub last_move: LastMove,
    pub castle_state: CastleState,
}

impl Board {
    pub(crate) fn print(&self) {
        println!("\n   a b c d e f g h\n");

        for rank in (0..8).rev() {
            print!("{}  ", rank + 1);

            for file in 0..8 {
                let mask = 1u64 << (rank * 8 + file);

                if self.white_pieces.pawn_board.0 & mask != 0 {
                    print!("\x1b[32mP\x1b[0m ");
                } else if self.white_pieces.knight_board.0 & mask != 0 {
                    print!("\x1b[32mN\x1b[0m ");
                } else if self.white_pieces.king_board.0 & mask != 0 {
                    print!("\x1b[32mK\x1b[0m ");
                } else if self.white_pieces.queen_board.0 & mask != 0 {
                    print!("\x1b[32mQ\x1b[0m ");
                } else if self.white_pieces.rook_board.0 & mask != 0 {
                    print!("\x1b[32mR\x1b[0m ");
                } else if self.white_pieces.bishop_board.0 & mask != 0 {
                    print!("\x1b[32mB\x1b[0m ");
                } else if self.black_pieces.pawn_board.0 & mask != 0 {
                    print!("\x1b[31mP\x1b[0m ");
                } else if self.black_pieces.knight_board.0 & mask != 0 {
                    print!("\x1b[31mN\x1b[0m ");
                } else if self.black_pieces.king_board.0 & mask != 0 {
                    print!("\x1b[31mK\x1b[0m ");
                } else if self.black_pieces.queen_board.0 & mask != 0 {
                    print!("\x1b[31mQ\x1b[0m ");
                } else if self.black_pieces.rook_board.0 & mask != 0 {
                    print!("\x1b[31mR\x1b[0m ");
                } else if self.black_pieces.bishop_board.0 & mask != 0 {
                    print!("\x1b[31mB\x1b[0m ");
                } else {
                    print!("0 ");
                }
            }

            print!(" {}", rank + 1);
            println!();
        }

        println!("\n   a b c d e f g h\n");
    }
}

impl Board {
    fn get_move_piece(&self, next_move: Move) -> Result<Pieces> {
        let side_pieces = if self.white_turn {
            self.white_pieces
        } else {
            self.black_pieces
        };
        let Move {
            start_position,
            end_position: _,
            move_coord: _,
            promotion: _,
        } = next_move;
        if start_position.0 & side_pieces.pawn_board.0 > 0 {
            Ok(Pieces::Pawn)
        } else if start_position.0 & side_pieces.rook_board.0 > 0 {
            Ok(Pieces::Rook)
        } else if start_position.0 & side_pieces.knight_board.0 > 0 {
            Ok(Pieces::Knight)
        } else if start_position.0 & side_pieces.bishop_board.0 > 0 {
            Ok(Pieces::Bishop)
        } else if start_position.0 & side_pieces.queen_board.0 > 0 {
            Ok(Pieces::Queen)
        } else if start_position.0 & side_pieces.king_board.0 > 0 {
            Ok(Pieces::King)
        } else {
            bail!("you must move from a valid square")
        }
    }
    fn validate(&self, next_move: Move) -> Result<()> {
        let Move {
            start_position,
            end_position,
            move_coord,
            promotion,
        }: Move = next_move;

        let MoveCoord {
            start_rank,
            start_file,
            end_rank,
            end_file,
        } = move_coord;

        let i_start_rank = start_rank as i32;
        let i_end_rank = end_rank as i32;
        let i_start_file = start_file as i32;
        let i_end_file = end_file as i32;
        let current_side = if self.white_turn {
            self.white
        } else {
            self.black
        };
        let piece = self.get_move_piece(next_move)?;

        let combined_boards = self.white | self.black;

        ensure!(start_position != end_position, "you must move");
        ensure!(
            end_position & current_side == 0,
            "can't go to an occupied position"
        );

        match piece {
            Pieces::Pawn => {
                // you can't go backwards

                if self.white_turn {
                    ensure!(start_rank < end_rank, "white can't go backwards");
                } else {
                    ensure!(start_rank > end_rank, "black can't go backwards");
                }
                let (pawn_start_rank, pawn_end_rank) = if self.white_turn {
                    (WHITE_PAWN_START_RANK, WHITE_PAWN_END_RANK)
                } else {
                    (BLACK_PAWN_START_RANK, BLACK_PAWN_END_RANK)
                };

                if move_coord.get_file_diff() == 0 {
                    ensure!(
                        end_position & combined_boards == 0,
                        "pawns cannot not push to occupied spaces"
                    );
                    ensure!(
                        move_coord.get_rank_diff() == 1
                            || (move_coord.get_rank_diff() == 2
                                && move_coord.start_rank == pawn_start_rank),
                        "pawns can only push 1 space up or 2 spaces from starting rank"
                    )
                }
                if move_coord.get_file_diff() > 0 {
                    ensure!(
                        move_coord.get_rank_diff() == 1 && move_coord.get_file_diff() == 1,
                        "pawns can only move diagonally 1 space"
                    )
                }
                if move_coord.end_rank == pawn_end_rank {
                    ensure!(
                        promotion.is_some(),
                        "pawns must be promoted when moving to last rank"
                    )
                }
            }
            Pieces::Knight => {
                ensure!(
                    // Two up 1 left
                    (i_end_rank - i_start_rank == 2 && i_start_file - i_end_file == 1)
                    // Two up 1 right
                    || (i_end_rank - i_start_rank == 2 && i_end_file - i_start_file == 1)
                    // Two left 1 up
                    || (i_end_rank - i_start_rank == 1 && i_start_file - i_end_file == 2)
                    // Two left 1 down
                    || (i_start_rank - i_end_rank == 1 && i_start_file - i_end_file == 2)
                    // Two down 1 left
                    || (i_start_rank - i_end_rank == 2 && i_start_file - i_end_file == 1)
                    // Two down 1 right
                    || (i_start_rank - i_end_rank == 2 && i_end_file - i_start_file == 1)
                    // Two right 1 up
                    || (i_end_rank - i_start_rank == 1 && i_end_file - i_start_file == 2)
                    // Two right 1 down
                    || (i_start_rank - i_end_rank == 1 && i_end_file - i_start_file == 2),
                    "you must make valid knight move"
                );
            }
            Pieces::Rook => {
                ensure!(
                    start_rank == end_rank || start_file == end_file,
                    "you must make valid rook move"
                );

                // check blockers
                let movement_board = generate_rook_movement_board(next_move);

                ensure!(
                    movement_board & combined_boards == 0,
                    "you cannot jump pieces as a rook"
                )
            }

            Pieces::Bishop => {
                ensure!(
                    move_coord.get_rank_diff() == move_coord.get_file_diff(),
                    "bishop must move on a diagonal"
                );

                let movement_board = generate_bishop_movement_board(next_move);

                ensure!(
                    movement_board & combined_boards == 0,
                    "you cannot jump pieces as a bishop"
                )
            }
            Pieces::Queen => {
                let is_bishop_like_move = move_coord.get_rank_diff() == move_coord.get_file_diff();
                let is_rook_like_move = start_rank == end_rank || start_file == end_file;

                ensure!(
                    is_bishop_like_move || is_rook_like_move,
                    "invalid queen move"
                );

                if is_bishop_like_move {
                    let movement_board = generate_bishop_movement_board(next_move);

                    ensure!(
                        movement_board & combined_boards == 0,
                        "you cannot jump pieces as a queen"
                    )
                    // is rook like move instead
                } else {
                    let movement_board = generate_rook_movement_board(next_move);

                    ensure!(
                        movement_board & combined_boards == 0,
                        "you cannot jump pieces as a queen"
                    )
                }
            }
            Pieces::King => {
                let rank_diff = move_coord.get_rank_diff();
                let file_diff = move_coord.get_file_diff();
                if !is_castling_move(next_move) {
                    ensure!(
                        // horizontal
                        (rank_diff == 0 && file_diff == 1)
                        // vertical
                        || (rank_diff == 1 && file_diff == 0)
                        // diagonal
                        || (rank_diff == file_diff && rank_diff == 1),
                        "you must make valid king move"
                    );
                } else {
                    ensure!(
                        self.valid_king_castle(next_move),
                        "you must castle correctly"
                    );
                }
            }
        }
        Ok(())
        // e3 to e3 is invalid
    }
    pub(crate) fn move_piece(&mut self, next_move: Move) -> Result<()> {
        let Move {
            start_position,
            end_position,
            move_coord,
            promotion,
        } = next_move;

        let piece = self.get_move_piece(next_move)?;

        let (side_pieces, opp) = if self.white_turn {
            (&mut self.white_pieces, &mut self.black)
        } else {
            (&mut self.black_pieces, &mut self.white)
        };

        let piece_board = match piece {
            Pieces::Pawn => &mut side_pieces.pawn_board,
            Pieces::Rook => &mut side_pieces.rook_board,
            Pieces::Knight => &mut side_pieces.knight_board,
            Pieces::Bishop => &mut side_pieces.bishop_board,
            Pieces::Queen => &mut side_pieces.queen_board,
            Pieces::King => &mut side_pieces.king_board,
        };
        let is_take = end_position.0 & opp.0 > 0;

        match piece {
            Pieces::Pawn => {
                // we have our white pieces (wp)
                // we work backwards
                // if it's going to e4, it must be either in e3 or e2
                //
                // 1. we check if wp bits are set at e3 or e2 (wp & (e3 or e2))
                // if false => illegal move
                //
                // 2. update the position
                // wp & ((at start_position = 0) | (at end_position = 1))
                let LastMove {
                    last_move,
                    piece: _,
                } = self.last_move;
                let (forward, enp) = if self.white_turn {
                    (start_position << RANK, end_position >> RANK)
                } else {
                    (start_position >> RANK, end_position << RANK)
                };
                let en_passant = (*opp & enp & last_move.end_position != 0)
                    && self.last_move.piece == Pieces::Pawn;
                let is_diagonal =
                    move_coord.get_file_diff() == 1 && move_coord.get_rank_diff() == 1;
                if is_diagonal {
                    let diag0 = forward << 1;
                    let diag1 = forward >> 1;

                    if end_position != diag0 && end_position != diag1 {
                        bail!("invalid taking move");
                    }

                    // check that the opponent is there to be taken
                    if is_diagonal && is_take {
                        // normal take, fine
                        *piece_board ^= start_position | end_position;
                        *opp ^= end_position;
                    } else if en_passant {
                        // en passant take, fine
                        *piece_board ^= start_position | end_position;
                        *opp ^= last_move.end_position;
                    } else {
                        bail!("invalid take position");
                    }
                } else {
                    let mask = start_position | end_position;
                    *piece_board ^= mask;
                }

                if promotion.is_some() {
                    // remove pawn
                    *piece_board ^= end_position;
                    // add promotion
                    match promotion.unwrap() {
                        Pieces::Bishop => side_pieces.bishop_board ^= end_position,
                        Pieces::Knight => side_pieces.knight_board ^= end_position,
                        Pieces::Queen => side_pieces.queen_board ^= end_position,
                        Pieces::Rook => side_pieces.rook_board ^= end_position,
                        _ => bail!("invalid promotional piece"),
                    }
                }
            }
            Pieces::Rook => {
                if is_take {
                    ensure!(*opp & end_position != 0, "invalid taking move");
                    *opp ^= end_position;
                }
                *piece_board ^= start_position | end_position;
                self.castle_state
                    .update_rook_state(self.white_turn, next_move);
            }
            Pieces::King => {
                if !is_castling_move(next_move) {
                    if is_take {
                        ensure!(*opp & end_position != 0, "invalid taking move");
                        *opp ^= end_position;
                    }
                    *piece_board ^= start_position | end_position;
                } else {
                    *piece_board ^= start_position | end_position;
                    let (rook_board, left_rook_start, right_rook_start) = if self.white_turn {
                        (
                            &mut self.white_pieces.rook_board,
                            Bitboard::from(WHITE_LEFT_ROOK_START),
                            Bitboard::from(WHITE_RIGHT_ROOK_START),
                        )
                    } else {
                        (
                            &mut self.black_pieces.rook_board,
                            Bitboard::from(BLACK_LEFT_ROOK_START),
                            Bitboard::from(BLACK_RIGHT_ROOK_START),
                        )
                    };
                    let left = start_position > end_position;
                    let (rook_start, rook_end) = if left {
                        (left_rook_start, end_position << 1)
                    } else {
                        (right_rook_start, end_position >> 1)
                    };

                    *rook_board ^= rook_start | rook_end;
                }
                self.castle_state
                    .update_king_state(self.white_turn, next_move);
            }
            _ => {
                if is_take {
                    ensure!(*opp & end_position != 0, "invalid taking move");
                    *opp ^= end_position;
                }
                *piece_board ^= start_position | end_position;
            }
        }
        Ok(())
    }

    pub(crate) fn update_board_states(&mut self) {
        // updates to current side are made to piece boards so
        // the side board needs to update from the piece boards for current

        // updates to opp side (as in takes done by the current side)
        // are made to the side board so the piece boards need to be updated for opp

        let (current_side, opp_side, current_pieces, opp_pieces) = if self.white_turn {
            (
                &mut self.white,
                &mut self.black,
                &mut self.white_pieces,
                &mut self.black_pieces,
            )
        } else {
            (
                &mut self.black,
                &mut self.white,
                &mut self.black_pieces,
                &mut self.white_pieces,
            )
        };

        *current_side = current_pieces.combine_boards();

        opp_pieces.pawn_board &= *opp_side;
        opp_pieces.knight_board &= *opp_side;
        opp_pieces.bishop_board &= *opp_side;
        opp_pieces.king_board &= *opp_side;
        opp_pieces.queen_board &= *opp_side;
        opp_pieces.rook_board &= *opp_side;
    }
    fn valid_king_castle(&self, next_move: Move) -> bool {
        let Move {
            start_position,
            end_position,
            move_coord: _,
            promotion: _,
        } = next_move;
        let (mut current_pieces, current_side, opp_pieces) = if self.white_turn {
            (self.white_pieces, self.white, self.black_pieces)
        } else {
            (self.black_pieces, self.black, self.white_pieces)
        };
        let left = start_position > end_position;
        let mut valid = true;

        if self.castle_state.can_castle(self.white_turn, next_move) && self.king_checked().is_ok() {
            for _space in 0..2 {
                if left {
                    current_pieces.king_board >>= 1;
                } else {
                    current_pieces.king_board <<= 1;
                }
                if current_pieces.king_board & current_side != 0
                    || ensure_check(current_pieces, self.white_turn, opp_pieces).is_err()
                {
                    valid = false
                }
            }
            valid
        } else {
            false
        }
    }
    // checks to see if king of current side is in check
    fn king_checked(self) -> Result<()> {
        let (current_pieces, opp_pieces) = if self.white_turn {
            (self.white_pieces, self.black_pieces)
        } else {
            (self.black_pieces, self.white_pieces)
        };

        ensure_check(current_pieces, self.white_turn, opp_pieces)
    }
    pub(crate) fn make_move(&mut self, chess_move: &str) -> Result<()> {
        let next_move = Move::try_from(chess_move)?;
        let piece = self.get_move_piece(next_move)?;
        let new_last_move = next_move.to_last_move(piece);
        // validation
        self.validate(next_move)?;

        // move piece
        self.move_piece(next_move)?;

        self.update_board_states();
        // must check that king is not checked before switching turns
        self.king_checked()?;
        self.white_turn = !self.white_turn;
        self.last_move = new_last_move;

        Ok(())
    }
}

impl Default for Board {
    fn default() -> Self {
        let white_pieces = PieceBoard {
            pawn_board: Bitboard::from(0b1111_1111) << RANK,
            knight_board: Bitboard::from(0b0100_0010),
            king_board: Bitboard::from(WHITE_KING_START),
            queen_board: Bitboard::from(0b0000_1000),
            bishop_board: Bitboard::from(0b0010_0100),
            rook_board: Bitboard::from(WHITE_LEFT_ROOK_START | WHITE_RIGHT_ROOK_START),
        };
        let black_pieces = PieceBoard {
            pawn_board: Bitboard::from(0b1111_1111) << (RANK * 6),
            knight_board: Bitboard::from(0b0100_0010) << (RANK * 7),
            king_board: Bitboard::from(BLACK_KING_START),
            queen_board: Bitboard::from(0b0000_1000) << (RANK * 7),
            bishop_board: Bitboard::from(0b0010_0100) << (RANK * 7),
            rook_board: Bitboard::from(BLACK_LEFT_ROOK_START | BLACK_RIGHT_ROOK_START),
        };
        let white = white_pieces.combine_boards();
        let black = black_pieces.combine_boards();
        Self {
            white,
            black,
            white_pieces,
            black_pieces,
            white_turn: true,
            last_move: Move::default().to_last_move(Pieces::Pawn),
            castle_state: CastleState::default(),
        }
    }
}

fn ensure_check(
    current_pieces: PieceBoard,
    white_turn: bool,
    opp_pieces: PieceBoard,
) -> Result<()> {
    ensure!(
        !(pawn_checks_king(current_pieces, white_turn, opp_pieces)
            || rook_checks_king(current_pieces, opp_pieces)
            || bishop_checks_king(current_pieces, opp_pieces)
            || knight_checks_king(current_pieces, opp_pieces)
            || king_checks_king(current_pieces, opp_pieces)),
        "King is checked!"
    );
    Ok(())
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
            start_position: rook,
            end_position: current_pieces.king_board,
            move_coord: MoveCoord::generate_coord(rook, current_pieces.king_board),
            promotion: None,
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
            start_position: bishop,
            end_position: current_pieces.king_board,
            move_coord: MoveCoord::generate_coord(bishop, current_pieces.king_board),
            promotion: None,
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
            start_position: knight,
            end_position: king,
            move_coord: MoveCoord::generate_coord(knight, king),
            promotion: None,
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

fn king_checks_king(current_pieces: PieceBoard, opp_pieces: PieceBoard) -> bool {
    let curr_king = current_pieces.king_board;
    let opp_king = opp_pieces.king_board;
    let king_move = Move {
        start_position: opp_king,
        end_position: curr_king,
        move_coord: MoveCoord::generate_coord(opp_king, curr_king),
        promotion: None,
    };
    let move_coord = king_move.move_coord;
    let (rank_diff, file_diff) = (move_coord.get_rank_diff(), move_coord.get_file_diff());
    (rank_diff == 1 && file_diff == 0)
        || (rank_diff == 0 && file_diff == 1)
        || (rank_diff == 1 && file_diff == 1)
}

#[cfg(test)]
mod tests {
    use crate::{
        bitboard::Bitboard,
        board::{
            Board, bishop_checks_king, king_checks_king, knight_checks_king, pawn_checks_king,
            rook_checks_king,
        },
        castle_state::{self, CastleState},
        constants::{BLACK_KING_START, RANK, WHITE_KING_START},
        r#move::{LastMove, Move},
        pieceboard::PieceBoard,
    };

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

    #[test]
    fn king_checks_king_valid_spaces() {
        let white_king = Bitboard::from(0b0001_0000);
        let black_king = Bitboard::from(0b0010_0000);
        let mut black_pieces = PieceBoard::default();
        black_pieces.king_board = black_king;
        let mut white_pieces = PieceBoard::default();
        white_pieces.king_board = white_king;

        assert!(king_checks_king(white_pieces, black_pieces));

        black_pieces.king_board <<= RANK;
        assert!(king_checks_king(white_pieces, black_pieces));

        black_pieces.king_board >>= 1;
        assert!(king_checks_king(white_pieces, black_pieces));

        black_pieces.king_board >>= 3;
        assert!(!king_checks_king(white_pieces, black_pieces));
    }
    #[test]
    fn promotions_are_allowed() {
        let white_king = Bitboard::from(WHITE_KING_START);
        let black_king = Bitboard::from(BLACK_KING_START);
        let white_pawn = Bitboard::from(0b0000_0001 << (RANK * 6)); // second to last rank
        let mut white_pieces = PieceBoard::default();
        let mut black_pieces = PieceBoard::default();

        white_pieces.king_board = white_king;
        white_pieces.pawn_board = white_pawn;
        black_pieces.king_board = black_king;

        let mut board = Board {
            white_pieces,
            black_pieces,
            white: white_pieces.combine_boards(),
            black: black_pieces.combine_boards(),
            white_turn: true,
            last_move: LastMove::default(),
            castle_state: CastleState::default(),
        };
        board.make_move("a7a8q").unwrap();

        assert_eq!(board.white_pieces.pawn_board, 0);
        assert!(board.white_pieces.queen_board & Move::to_position("a8") != 0);
        assert!(board.king_checked().is_err()); // black king is checked
    }
}
