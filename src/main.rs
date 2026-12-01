use anyhow::{Result, anyhow, bail, ensure};

use crate::bitboard::Bitboard;

mod bitboard;

const RANK: u64 = 8;
#[derive(Clone, PartialEq, Copy)]
enum Pieces {
    Pawn,
    Knight,
    King,
    Rook,
    Bishop,
    Queen
}

#[derive(Copy, Clone)]
struct PieceBoard {
    pawn_board: Bitboard,
    knight_board: Bitboard,
    king_board: Bitboard,
    rook_board: Bitboard,
    bishop_board: Bitboard,
    queen_board: Bitboard,
}

struct Board {
    white: Bitboard,
    black: Bitboard,
    white_pieces: PieceBoard,
    black_pieces: PieceBoard,

    white_turn: bool,
    last_move: Move,
}

impl Board {
    fn print(&self) {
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

#[derive(Clone, Copy, PartialEq)]
struct Move {
    is_take: bool,
    //          e  4 = 20
    start_position: Bitboard,
    end_position: Bitboard,
    piece: Pieces,
}

impl Move {
    fn to_position(s: &str) -> Bitboard {
        let s_bytes = s.as_bytes();
        let col: u64 = (s_bytes[0] - b'a').into();
        let row: u64 = (s_bytes[1] - b'1').into();
        ((1 << col) << (row * RANK)).into()
    }
}

impl Default for Move {
    fn default() -> Self {
        Move {
            is_take: false,
            start_position: Bitboard::from(0),
            end_position: Bitboard::from(0),
            piece: Pieces::Pawn, // may need to change this
        }
    }
}

impl<'a> TryFrom<&'a str> for Move {
    type Error = anyhow::Error;

    fn try_from(value: &'a str) -> Result<Self> {
        // how do we parse into a move
        let mut parts = value.split_ascii_whitespace();
        let mut start = parts.next().ok_or_else(|| anyhow!("expected start"))?;
        let mut end = parts.next().ok_or_else(|| anyhow!("expected end"))?;
        let is_take = end == "take";
        let piece = if start.starts_with("N") {
            (_, start) = start.split_at(1);
            Pieces::Knight
        } else {
            Pieces::Pawn
        };
        if is_take {
            end = parts.next().ok_or_else(|| anyhow!("expected end"))?;
        }

        Ok(Move {
            is_take,
            start_position: Move::to_position(start),
            end_position: Move::to_position(end),
            piece,
        })
    }
}

impl Board {
    fn validate(&self, next_move: Move) -> Result<()> {
        let Move {
            is_take,
            start_position,
            end_position,
            piece,
        } = next_move;
        let start_rank = start_position.0.trailing_zeros() / 8;
        let end_rank = end_position.0.trailing_zeros() / 8;

        match piece {
            Pieces::Pawn => {
                ensure!(start_position != end_position, "you must move");

                // you can't go backwards

                if self.white_turn {
                    ensure!(start_rank < end_rank, "white can't go backwards");
                } else {
                    ensure!(start_rank > end_rank, "black can't go backwards");
                }

                ensure!(
                    is_take || (end_position & (self.black | self.white)).0 == 0,
                    "can't go to an occupied position"
                );

                // you must be jumping from a valid square
                let side = if self.white_turn {
                    self.white_pieces.pawn_board
                } else {
                    self.black_pieces.pawn_board
                };

                ensure!(
                    (side & start_position).0 > 0,
                    "you must jump from a valid square"
                );
                Ok(())
            }
            Pieces::Knight => {
                todo!()
            }
            _ => todo!()
        }

        // e3 to e3 is invalid
    }
    fn move_piece(&mut self, next_move: Move) -> Result<()> {
        let Move {
            is_take,
            start_position,
            end_position,
            piece,
        } = next_move;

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
                    } else if *opp & enp & self.last_move.end_position != 0 {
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

                Ok(())
            }
            Pieces::Knight => todo!(),
            _  => todo!()
        }
    }
    fn update_board_states(&mut self) {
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

        *current_side = current_pieces.pawn_board | current_pieces.knight_board;

        opp_pieces.pawn_board &= *opp_side;
        opp_pieces.knight_board &= *opp_side;
    }
    fn make_move(&mut self, chess_move: &str) -> Result<()> {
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
            rook_board: Bitboard::from(0b1000_0001)
        };
        let black_pieces = PieceBoard {
            pawn_board: Bitboard::from(0b1111_1111) << (RANK * 6),
            knight_board: Bitboard::from(0b0100_0010) << (RANK * 7),
            king_board: Bitboard::from(0b0001_0000) << (RANK * 7),
            queen_board: Bitboard::from(0b0000_1000) << (RANK * 7),
            bishop_board: Bitboard::from(0b0010_0100) << (RANK * 7),
            rook_board: Bitboard::from(0b1000_0001) << (RANK * 7)
        };
        Self {
            white: white_pieces.pawn_board | white_pieces.knight_board,
            black: black_pieces.pawn_board | black_pieces.knight_board,
            white_pieces,
            black_pieces,
            white_turn: true,
            last_move: Move::default(),
        }
    }
}

use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut board = Board::default();
    let mut input = String::new();

    board.print();

    loop {
        print!("> ");
        io::stdout().flush()?;

        input.clear();

        if io::stdin().read_line(&mut input)? == 0 {
            break;
        }

        match input.trim() {
            "exit" | "quit" => break,
            "" => continue,
            cmd => {
                if let Err(msg) = board.make_move(cmd) {
                    println!("invalid move! {:?}", msg);
                }

                board.print();
            }
        }

        println!();
        println!();
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_position_a1_is_bottom_left() {
        insta::assert_debug_snapshot!(Move::to_position("a1"), @"

        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        1 0 0 0 0 0 0 0
        ");
    }

    #[test]
    fn to_position_a8_is_top_left() {
        insta::assert_debug_snapshot!(Move::to_position("a8"), @"

        1 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        ");
    }

    #[test]
    fn to_position_h8_is_top_right() {
        insta::assert_debug_snapshot!(Move::to_position("h8"), @"

        0 0 0 0 0 0 0 1
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        ");
    }

    #[test]
    fn e5_to_e7_is_invalid() {
        let mut b = Board::default();

        assert!(b.make_move("e5 e6").is_err());
    }

    #[test]
    fn pawns_going_backwards_is_invalid() {
        let mut b = Board::default();

        assert!(b.make_move("e2 e1").is_err());
        assert!(b.white_turn);

        // valid move
        b.make_move("e2 e3").unwrap();
        assert!(b.make_move("e6 e7").is_err());
        assert!(!b.white_turn);
    }

    #[test]
    fn pawn_cannot_move_with_opp_pawn_in_front() {
        let white_move = Move::to_position("e4");
        let black_move = Move::to_position("e5");
        let mut board = Board {
            white: white_move,
            black: black_move,
            white_pieces: PieceBoard {
                pawn_board: white_move,
                knight_board: Bitboard::from(0),
            },
            black_pieces: PieceBoard {
                pawn_board: black_move,
                knight_board: Bitboard::from(0),
            },
            white_turn: true,
            last_move: Move::default(),
        };
        assert!(board.make_move("e4 e5").is_err());
        board.white_turn = false;
        assert!(board.make_move("e5 e4").is_err());
    }

    #[test]
    fn from_parses_simple_move() {
        let m = Move::try_from("e2 e4").unwrap();
        assert!(!m.is_take);
        assert_eq!(Move::to_position("e2"), m.start_position);
        assert_eq!(m.end_position, Move::to_position("e4"));
    }

    #[test]
    fn from_parses_take_move() {
        let m = Move::try_from("e4 take d5").unwrap();
        assert!(m.is_take);
        assert_eq!(m.start_position, Move::to_position("e4"));
        assert_eq!(m.end_position, Move::to_position("d5"));
    }

    #[test]
    fn black_pawn_takes_from_d5_to_e4() {
        let white_move = Move::to_position("e4");
        let black_move = Move::to_position("d5");
        let mut board = Board {
            white: white_move,
            black: black_move,
            white_turn: false,
            white_pieces: PieceBoard {
                pawn_board: white_move,
                knight_board: Bitboard::from(0),
            },
            black_pieces: PieceBoard {
                pawn_board: black_move,
                knight_board: Bitboard::from(0),
            },
            last_move: Move::default(),
        };

        board.make_move("d5 take e4").unwrap();

        insta::assert_debug_snapshot!(board.black, @"

        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 1 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        ");

        insta::assert_debug_snapshot!(board.white, @"

        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        ");

        assert!(board.white_turn);
    }

    #[test]
    fn black_pawn_cannot_take_straight_forward() {
        let white_move = Move::to_position("d4");
        let black_move = Move::to_position("d5");
        let mut board = Board {
            white: white_move,
            black: black_move,
            white_pieces: PieceBoard {
                pawn_board: white_move,
                knight_board: Bitboard::from(0),
            },
            black_pieces: PieceBoard {
                pawn_board: black_move,
                knight_board: Bitboard::from(0),
            },
            white_turn: false,
            last_move: Move::default(),
        };

        assert!(board.make_move("d5 take d4").is_err());
        assert_eq!(board.black, Move::to_position("d5"));
        assert_eq!(board.white, Move::to_position("d4"));
        assert!(!board.white_turn);
    }

    #[test]
    fn white_pawn_takes_en_passant() {
        let white_move = Move::to_position("e5");
        let black_move = Move::to_position("d5");
        let mut board = Board {
            white: white_move,
            black: black_move,
            white_pieces: PieceBoard {
                pawn_board: white_move,
                knight_board: Bitboard::from(0),
            },
            black_pieces: PieceBoard {
                pawn_board: black_move,
                knight_board: Bitboard::from(0),
            },
            white_turn: true,
            last_move: Move::try_from("d7 d5").unwrap(),
        };

        board.make_move("e5 take d6").unwrap();

        assert_eq!(board.white, Move::to_position("d6"));
        assert_eq!(board.black, Bitboard::from(0));
        assert!(!board.white_turn);
    }
}
