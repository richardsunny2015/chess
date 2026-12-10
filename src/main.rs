pub(crate) mod board;
mod r#move;
mod constants;
pub(crate) mod pieceboard;
pub mod movement_generator;
use anyhow::{Result, anyhow};

use crate::{board::Board, constants::Pieces, r#move::{Move, MoveCoord}, movement_generator::generate_moves};

mod bitboard;

impl<'a> TryFrom<&'a str> for Move {
    type Error = anyhow::Error;

    fn try_from(value: &'a str) -> Result<Self> {
        // how do we parse into a move
        let mut parts = value.split_ascii_whitespace();
        let mut start = parts.next().ok_or_else(|| anyhow!("expected start"))?;
        let mut end = parts.next().ok_or_else(|| anyhow!("expected end"))?;
        let is_take = end == "take";
        let mut is_not_pawn = true;
        let piece = if start.starts_with("N") {
            Pieces::Knight
        } else if start.starts_with("R") {
            Pieces::Rook
        } else if start.starts_with("B") {
            Pieces::Bishop
        } else if start.starts_with("Q") {
            Pieces::Queen
        } else if start.starts_with("K") {
            Pieces::King
        } else {
            is_not_pawn = false;
            Pieces::Pawn
        };
        if is_not_pawn {
            (_, start) = start.split_at(1);
        }
        if is_take {
            end = parts.next().ok_or_else(|| anyhow!("expected end"))?;
        }

        let start_position = Move::to_position(start);
        let end_position = Move::to_position(end);
        let move_coord = MoveCoord::generate_coord(start_position, end_position);

        Ok(Move {
            is_take,
            start_position,
            end_position,
            piece,
            move_coord,
        })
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
                generate_moves(board);
                let prev = board;
                if let Err(msg) = board.make_move(cmd) {
                    println!("invalid move! {:?}", msg);
                    board = prev;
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
    use crate::{bitboard::Bitboard, board::Board, pieceboard::PieceBoard};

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
                rook_board: Bitboard::from(0),
                king_board: Bitboard::from(0),
                bishop_board: Bitboard::from(0),
                queen_board: Bitboard::from(0),
            },
            black_pieces: PieceBoard {
                pawn_board: black_move,
                knight_board: Bitboard::from(0),
                rook_board: Bitboard::from(0),
                king_board: Bitboard::from(0),
                bishop_board: Bitboard::from(0),
                queen_board: Bitboard::from(0),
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
                rook_board: Bitboard::from(0),
                king_board: Bitboard::from(0),
                bishop_board: Bitboard::from(0),
                queen_board: Bitboard::from(0),
            },
            black_pieces: PieceBoard {
                pawn_board: black_move,
                knight_board: Bitboard::from(0),
                rook_board: Bitboard::from(0),
                king_board: Bitboard::from(0),
                bishop_board: Bitboard::from(0),
                queen_board: Bitboard::from(0),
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
                rook_board: Bitboard::from(0),
                king_board: Bitboard::from(0),
                bishop_board: Bitboard::from(0),
                queen_board: Bitboard::from(0),
            },
            black_pieces: PieceBoard {
                pawn_board: black_move,
                knight_board: Bitboard::from(0),
                rook_board: Bitboard::from(0),
                king_board: Bitboard::from(0),
                bishop_board: Bitboard::from(0),
                queen_board: Bitboard::from(0),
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
                rook_board: Bitboard::from(0),
                king_board: Bitboard::from(0),
                bishop_board: Bitboard::from(0),
                queen_board: Bitboard::from(0),
            },
            black_pieces: PieceBoard {
                pawn_board: black_move,
                knight_board: Bitboard::from(0),
                rook_board: Bitboard::from(0),
                king_board: Bitboard::from(0),
                bishop_board: Bitboard::from(0),
                queen_board: Bitboard::from(0),
            },
            white_turn: true,
            last_move: Move::try_from("d7 d5").unwrap(),
        };

        board.make_move("e5 take d6").unwrap();

        assert_eq!(board.white, Move::to_position("d6"));
        assert_eq!(board.black, Bitboard::from(0));
        assert!(!board.white_turn);
    }
    #[test]
    fn white_knight_jumps_pieces_and_takes_pieces() {
        let white_knight_move = Move::to_position("b1");
        let white_pawns = Move::to_position("b2") | Move::to_position("d1");
        let black_move = Move::to_position("b7");
        let mut board = Board {
            white: white_knight_move | white_pawns,
            black: black_move,
            white_pieces: PieceBoard {
                pawn_board: white_pawns,
                knight_board: white_knight_move,
                rook_board: Bitboard::from(0),
                king_board: Bitboard::from(0),
                bishop_board: Bitboard::from(0),
                queen_board: Bitboard::from(0),
            },
            black_pieces: PieceBoard {
                pawn_board: black_move,
                knight_board: Bitboard::from(0),
                rook_board: Bitboard::from(0),
                king_board: Bitboard::from(0),
                bishop_board: Bitboard::from(0),
                queen_board: Bitboard::from(0),
            },
            white_turn: true,
            last_move: Move::default(),
        };
        board.make_move("Nb1 c3").unwrap();

        insta::assert_debug_snapshot!(board.white | board.black, @"

        0 0 0 0 0 0 0 0
        0 1 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 1 0 0 0 0 0
        0 1 0 0 0 0 0 0
        0 0 0 1 0 0 0 0
        ");

        assert!(board.make_move("Nc3 d1").is_err());

        let _ = board.make_move("b7 b5");

        board.make_move("Nc3 take b5").unwrap();

        insta::assert_debug_snapshot!(board.white | board.black, @"

        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 1 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 1 0 0 0 0 0 0
        0 0 0 1 0 0 0 0
        ");
    }
    #[test]
    fn white_rook_moves_and_takes_correctly() {
        let white_rook = Move::to_position("a1");
        let white_pawn = Move::to_position("g2");
        let white_king = Move::to_position("e1");
        let black_pawn = Move::to_position("f7");
        let black_king = Move::to_position("e8");
        let white_pieces = PieceBoard {
                pawn_board: white_pawn,
                knight_board: Bitboard::from(0),
                king_board: white_king,
                rook_board: white_rook,
                bishop_board: Bitboard::from(0),
                queen_board: Bitboard::from(0),
            };
        let black_pieces = PieceBoard {
                pawn_board: black_pawn,
                knight_board: Bitboard::from(0),
                rook_board: Bitboard::from(0),
                king_board: black_king,
                bishop_board: Bitboard::from(0),
                queen_board: Bitboard::from(0),
            };
        let mut board = Board {
            white: white_pieces.combine_boards(),
            black: black_pieces.combine_boards(),
            white_pieces,
            black_pieces,
            white_turn: true,
            last_move: Move::default(),
        };
        board.make_move("Ra1 a2").unwrap();

        insta::assert_debug_snapshot!(board.white | board.black, @"

        0 0 0 0 0 0 0 0
        0 0 0 0 0 1 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        1 0 0 0 0 0 1 0
        0 0 0 0 0 0 0 0
        ");

        board.make_move("f7 f6").unwrap();
        // // diagonal
        assert!(board.make_move("Ra2 b3").is_err());
        // // pawn in the way
        assert!(board.make_move("Ra2 h2").is_err());

        board.make_move("Ra2 f2").unwrap();

        insta::assert_debug_snapshot!(board.white | board.black, @"

        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 1 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 1 1 0
        0 0 0 0 0 0 0 0
        ");

        board.make_move("f6 f5").unwrap();

        board.make_move("Rf2 take f5").unwrap();

        insta::assert_debug_snapshot!(board.white | board.black, @"

        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 1 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 1 0
        0 0 0 0 0 0 0 0
        ");
    }
    #[test]
    fn bishops_move_correctly() {
        let white_bishop = Move::to_position("c1");
        let white_pawn = Move::to_position("b2");
        let black_pawn = Move::to_position("g7");
        let black_bishop = Move::to_position("f8");
        let mut board = Board {
            white: white_bishop | white_pawn,
            black: black_pawn | black_bishop,
            white_pieces: PieceBoard {
                pawn_board: white_pawn,
                knight_board: Bitboard::from(0),
                king_board: Bitboard::from(0),
                bishop_board: white_bishop,
                rook_board: Bitboard::from(0),
                queen_board: Bitboard::from(0),
            },
            black_pieces: PieceBoard {
                pawn_board: black_pawn,
                knight_board: Bitboard::from(0),
                rook_board: Bitboard::from(0),
                king_board: Bitboard::from(0),
                bishop_board: black_bishop,
                queen_board: Bitboard::from(0),
            },
            white_turn: true,
            last_move: Move::default(),
        };
        // blocked
        assert!(board.make_move("Bc1 a3").is_err());
        // not diagonal
        assert!(board.make_move("Bc1 e4").is_err());
        board.make_move("Bc1 e3").unwrap();

        insta::assert_debug_snapshot!(board.white | board.black, @"

        0 0 0 0 0 1 0 0
        0 0 0 0 0 0 1 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 1 0 0 0
        0 1 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        ");

        // blocked
        assert!(board.make_move("Bf8 h6").is_err());

        board.make_move("Bf8 c5").unwrap();

        insta::assert_debug_snapshot!(board.white | board.black, @"

        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 1 0
        0 0 0 0 0 0 0 0
        0 0 1 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 1 0 0 0
        0 1 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        ");

        board.make_move("Be3 take c5").unwrap();

        insta::assert_debug_snapshot!(board.white | board.black, @"

        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 1 0
        0 0 0 0 0 0 0 0
        0 0 1 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        0 1 0 0 0 0 0 0
        0 0 0 0 0 0 0 0
        ");
    }
    #[test]
    fn queen_cannot_move_like_knight() {
        let white_queen = Move::to_position("d1");
        let black_king = Move::to_position("e8");
        let mut board = Board {
            white: white_queen,
            black: black_king,
            white_pieces: PieceBoard {
                pawn_board: Bitboard::from(0),
                knight_board: Bitboard::from(0),
                king_board: Bitboard::from(0),
                rook_board: Bitboard::from(0),
                bishop_board: Bitboard::from(0),
                queen_board: white_queen,
            },
            black_pieces: PieceBoard {
                pawn_board: Bitboard::from(0),
                knight_board: Bitboard::from(0),
                king_board: black_king,
                rook_board: Bitboard::from(0),
                bishop_board: Bitboard::from(0),
                queen_board: Bitboard::from(0),
            },
            white_turn: true,
            last_move: Move::default(),
        };
        assert!(board.make_move("Qd1 e3").is_err());
        assert!(board.make_move("Qd1 h1").is_ok());
    }
    #[test]
    fn king_moves_correctly() {
        let white_king = Move::to_position("e1");
        let black_king = Move::to_position("e8");
        let black_pawn = Move::to_position("d4");
        let mut board = Board {
            white: white_king,
            black: black_king | black_pawn,
            white_pieces: PieceBoard {
                pawn_board: Bitboard::from(0),
                knight_board: Bitboard::from(0),
                king_board: white_king,
                rook_board: Bitboard::from(0),
                bishop_board: Bitboard::from(0),
                queen_board: Bitboard::from(0),
            },
            black_pieces: PieceBoard {
                pawn_board: black_pawn,
                knight_board: Bitboard::from(0),
                king_board: black_king,
                rook_board: Bitboard::from(0),
                bishop_board: Bitboard::from(0),
                queen_board: Bitboard::from(0),
            },
            white_turn: true,
            last_move: Move::default(),
        };
        // cannot slide
        assert!(board.make_move("Ke1 e5").is_err());

        // horizontal
        assert!(board.make_move("Ke1 d1").is_ok());
        // vertical
        assert!(board.make_move("Ke8 e7").is_ok());
        // diagonal
        assert!(board.make_move("Kd1 e2").is_ok());

        // takes
        assert!(board.make_move("d4 d3").is_ok());
        assert!(board.make_move("Ke2 take d3").is_ok());
    }
}
