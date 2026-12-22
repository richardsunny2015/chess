pub(crate) mod board;
pub mod castle_state;
mod constants;
mod r#move;
pub mod movement_generator;
pub(crate) mod pieceboard;
use anyhow::{Result, anyhow};
use rand::seq::IteratorRandom;
use regex::Regex;

use crate::{
    board::Board,
    constants::Pieces,
    r#move::{Move, MoveCoord},
    movement_generator::generate_moves,
};

mod bitboard;

impl<'a> TryFrom<&'a str> for Move {
    type Error = anyhow::Error;

    fn try_from(value: &'a str) -> Result<Self> {
        // how do we parse into a move
        let mut parts = value.split("");
        parts.next();
        let start_file = parts.next().ok_or_else(|| anyhow!("expected start file"))?;
        let start_rank = parts.next().ok_or_else(|| anyhow!("expected start rank"))?;
        let end_file = parts.next().ok_or_else(|| anyhow!("expected end file"))?;
        let end_rank = parts.next().ok_or_else(|| anyhow!("expected end rank"))?;
        let promotion_part = parts.next().unwrap_or("");
        let promotion = match promotion_part {
            "q" => Some(Pieces::Queen),
            "n" => Some(Pieces::Knight),
            "b" => Some(Pieces::Bishop),
            "r" => Some(Pieces::Rook),
            _ => None,
        };

        let start_position = Move::to_position(&[start_file, start_rank].join(""));

        let end_position = Move::to_position(&[end_file, end_rank].join(""));
        let move_coord = MoveCoord::generate_coord(start_position, end_position);

        Ok(Move {
            start_position,
            end_position,
            move_coord,
            promotion,
        })
    }
}

use std::io::{self};

fn main() -> io::Result<()> {
    let mut board = Board::default();
    let mut game_started = false;
    let mut input = String::new();
    let re = Regex::new(r"[a-z][1-8][a-z][1-8]?").unwrap();

    board.print();

    loop {
        input.clear();

        if io::stdin().read_line(&mut input)? == 0 {
            break;
        }

        let mut parts = input.split_ascii_whitespace();
        let command = parts
            .next()
            .ok_or_else(|| anyhow!("failed to parse command"));

        match command.unwrap() {
            "uci" => {
                println!("id name RC_Chess");
                println!("id author RL");
                println!("uciok")
            }
            "ucinewgame" => {
                board = Board::default();
                game_started = false;
            }
            "exit" | "quit" => break,
            "isready" => println!("readyok"),
            "position" => {
                let moves: Vec<&str> = parts.filter(|s| re.is_match(s)).collect();

                if !moves.is_empty() {
                    if !game_started {
                        for next_move in moves {
                            let prev = board;
                            if let Err(msg) = board.make_move(next_move) {
                                println!("invalid move! {:?}", msg);
                                board = prev;
                            }
                        }
                    } else {
                        let next_move = moves.last().unwrap();
                        let prev = board;
                        if let Err(msg) = board.make_move(next_move) {
                            println!("invalid move! {:?}", msg);
                            board = prev;
                        }
                    }
                }
                game_started = true;
            }
            "go" => {
                let next_moves = generate_moves(board);

                let next_move = next_moves.iter().choose(&mut rand::rng()).unwrap();
                board.make_move(next_move).unwrap();
                println!("bestmove {}", next_move);
            }
            _ => continue,
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{
        bitboard::Bitboard, board::Board, castle_state::CastleState, constants::Pieces,
        r#move::LastMove, pieceboard::PieceBoard,
    };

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

        assert!(b.make_move("e5e6").is_err());
    }

    #[test]
    fn pawns_going_backwards_is_invalid() {
        let mut b = Board::default();

        assert!(b.make_move("e2e1").is_err());
        assert!(b.white_turn);

        // valid move
        b.make_move("e2e3").unwrap();
        assert!(b.make_move("e6e7").is_err());
        assert!(!b.white_turn);
    }

    #[test]
    fn pawn_edge_hop_is_invalid() {
        let mut b = Board::default();
        assert!(b.make_move("h2a4").is_err());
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
            last_move: LastMove::default(),
            castle_state: CastleState::default(),
        };
        assert!(board.make_move("e4e5").is_err());
        board.white_turn = false;
        assert!(board.make_move("e5e4").is_err());
    }

    #[test]
    fn from_parses_simple_move() {
        let m = Move::try_from("e2e4").unwrap();
        assert_eq!(Move::to_position("e2"), m.start_position);
        assert_eq!(m.end_position, Move::to_position("e4"));
    }

    #[test]
    fn from_parses_take_move() {
        let m = Move::try_from("e4d5").unwrap();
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
            last_move: LastMove::default(),
            castle_state: CastleState::default(),
        };

        board.make_move("d5e4").unwrap();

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
            last_move: LastMove::default(),
            castle_state: CastleState::default(),
        };

        assert!(board.make_move("d5d4").is_err());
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
            last_move: Move::try_from("d7d5").unwrap().to_last_move(Pieces::Pawn),
            castle_state: CastleState::default(),
        };

        board.make_move("e5d6").unwrap();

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
            last_move: LastMove::default(),
            castle_state: CastleState::default(),
        };
        board.make_move("b1c3").unwrap();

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

        assert!(board.make_move("c3d1").is_err());

        let _ = board.make_move("b7b5");

        board.make_move("c3b5").unwrap();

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
            last_move: LastMove::default(),
            castle_state: CastleState::default(),
        };
        board.make_move("a1a2").unwrap();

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

        board.make_move("f7f6").unwrap();
        // // diagonal
        assert!(board.make_move("a2b3").is_err());
        // // pawn in the way
        assert!(board.make_move("a2h2").is_err());

        board.make_move("a2f2").unwrap();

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

        board.make_move("f6f5").unwrap();

        board.make_move("f2f5").unwrap();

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
            last_move: LastMove::default(),
            castle_state: CastleState::default(),
        };
        // blocked
        assert!(board.make_move("c1a3").is_err());
        // not diagonal
        assert!(board.make_move("c1e4").is_err());
        board.make_move("c1e3").unwrap();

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
        assert!(board.make_move("f8h6").is_err());

        board.make_move("f8c5").unwrap();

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

        board.make_move("e3c5").unwrap();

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
            last_move: LastMove::default(),
            castle_state: CastleState::default(),
        };
        assert!(board.make_move("d1e3").is_err());
        assert!(board.make_move("d1h1").is_ok());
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
            last_move: LastMove::default(),
            castle_state: CastleState::default(),
        };
        // cannot slide
        assert!(board.make_move("e1e5").is_err());

        // horizontal
        assert!(board.make_move("e1d1").is_ok());
        // vertical
        assert!(board.make_move("e8e7").is_ok());
        // diagonal
        assert!(board.make_move("d1e2").is_ok());

        // takes
        assert!(board.make_move("d4d3").is_ok());
        assert!(board.make_move("e2d3").is_ok());
    }
}
