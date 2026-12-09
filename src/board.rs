use crate::{
    bitboard::Bitboard, constants::{Pieces, RANK}, r#move::{Move, MoveCoord, generate_bishop_movement_board, generate_rook_movement_board}, pieceboard::PieceBoard,
};
use anyhow::{Result, bail, ensure};

#[derive(Copy, Clone)]
pub(crate) struct Board {
    pub(crate) white: Bitboard,
    pub(crate) black: Bitboard,
    pub(crate) white_pieces: PieceBoard,
    pub(crate) black_pieces: PieceBoard,

    pub(crate) white_turn: bool,
    pub(crate) last_move: Move,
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
    fn validate(&self, next_move: Move) -> Result<()> {
        let Move {
            is_take,
            start_position,
            end_position,
            piece,
            move_coord,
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
        let side_pieces = if self.white_turn {
            self.white_pieces
        } else {
            self.black_pieces
        };
        let piece_board = match piece {
            Pieces::Pawn => side_pieces.pawn_board,
            Pieces::Rook => side_pieces.rook_board,
            Pieces::Knight => side_pieces.knight_board,
            Pieces::Bishop => side_pieces.bishop_board,
            Pieces::Queen => side_pieces.queen_board,
            Pieces::King => side_pieces.king_board,
        };

        let combined_boards = self.white | self.black;

        ensure!(
            (piece_board & start_position).0 > 0,
            "you must move from a valid square"
        );

        ensure!(start_position != end_position, "you must move");
        ensure!(
            is_take || (end_position & (self.black | self.white)).0 == 0,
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
                ensure!(
                    // horizontal
                    (rank_diff == 0 && file_diff == 1)
                    // vertical
                    || (rank_diff == 1 && file_diff == 0)
                    // diagonal
                    || (rank_diff == file_diff && rank_diff == 1),
                    "you must make valid king move"
                );
            }
        }
        Ok(())
        // e3 to e3 is invalid
    }
    pub(crate) fn move_piece(&mut self, next_move: Move) -> Result<()> {
        let Move {
            is_take,
            start_position,
            end_position,
            piece,
            move_coord: _,
        } = next_move;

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

                let (side, opp) = if self.white_turn {
                    (&mut self.white_pieces.pawn_board, &mut self.black)
                } else {
                    (&mut self.black_pieces.pawn_board, &mut self.white)
                };

                if is_take {
                    if *side & start_position == 0 {
                        bail!("invalid start position");
                    }

                    let (forward, enp) = if self.white_turn {
                        (start_position << RANK, end_position >> RANK)
                    } else {
                        (start_position >> RANK, end_position << RANK)
                    };
                    let diag0 = forward << 1;
                    let diag1 = forward >> 1;

                    if end_position != diag0 && end_position != diag1 {
                        bail!("invalid taking move");
                    }

                    // check that the opponent is there to be taken
                    if *opp & end_position != 0 {
                        // normal take, fine
                        *side ^= start_position | end_position;
                        *opp ^= end_position;
                    } else if (*opp & enp & self.last_move.end_position != 0)
                        && self.last_move.piece == Pieces::Pawn
                    {
                        // en passant take, fine
                        *side ^= start_position | end_position;
                        *opp ^= self.last_move.end_position;
                    } else {
                        bail!("invalid take position");
                    }
                } else {
                    let mask = start_position | end_position;
                    *side ^= mask;
                }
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
    pub(crate) fn make_move(&mut self, chess_move: &str) -> Result<()> {
        let next_move = Move::try_from(chess_move)?;
        // validation
        self.validate(next_move)?;

        // move piece
        self.move_piece(next_move)?;

        self.update_board_states();
        self.white_turn = !self.white_turn;
        self.last_move = next_move;
        Ok(())
    }
}

impl Default for Board {
    fn default() -> Self {
        let white_pieces = PieceBoard {
            pawn_board: Bitboard::from(0b1111_1111) << RANK,
            knight_board: Bitboard::from(0b0100_0010),
            king_board: Bitboard::from(0b0001_0000),
            queen_board: Bitboard::from(0b0000_1000),
            bishop_board: Bitboard::from(0b0010_0100),
            rook_board: Bitboard::from(0b1000_0001),
        };
        let black_pieces = PieceBoard {
            pawn_board: Bitboard::from(0b1111_1111) << (RANK * 6),
            knight_board: Bitboard::from(0b0100_0010) << (RANK * 7),
            king_board: Bitboard::from(0b0001_0000) << (RANK * 7),
            queen_board: Bitboard::from(0b0000_1000) << (RANK * 7),
            bishop_board: Bitboard::from(0b0010_0100) << (RANK * 7),
            rook_board: Bitboard::from(0b1000_0001) << (RANK * 7),
        };
        let white = white_pieces.combine_boards();
        let black = black_pieces.combine_boards();
        Self {
            white,
            black,
            white_pieces,
            black_pieces,
            white_turn: true,
            last_move: Move::default(),
        }
    }
}
