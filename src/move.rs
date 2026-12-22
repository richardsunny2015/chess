use crate::{
    bitboard::Bitboard,
    constants::{FILES, Pieces, RANK},
};

#[derive(Clone, Copy)]
pub struct LastMove {
    pub last_move: Move,
    pub piece: Pieces,
}

impl Default for LastMove {
    fn default() -> Self {
        Move::default().to_last_move(Pieces::Pawn)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Coord {
    pub rank: u32,
    pub file: u32,
}

impl Coord {
    pub fn from_bitboard(bitboard: Bitboard) -> Self {
        Self {
            rank: bitboard.0.trailing_zeros() / 8,
            file: bitboard.0.trailing_zeros() % 8,
        }
    }
}

#[derive(Clone, PartialEq, Copy)]
pub struct MoveCoord {
    pub start_rank: u32,
    pub start_file: u32,
    pub end_rank: u32,
    pub end_file: u32,
}

impl MoveCoord {
    pub(crate) fn generate_coord(start_position: Bitboard, end_position: Bitboard) -> Self {
        let start_rank = start_position.0.trailing_zeros() / 8;
        let end_rank = end_position.0.trailing_zeros() / 8;
        let start_file = start_position.0.trailing_zeros() % 8;
        let end_file = end_position.0.trailing_zeros() % 8;
        Self {
            start_rank,
            end_rank,
            start_file,
            end_file,
        }
    }
    pub(crate) fn get_rank_diff(self) -> i32 {
        (self.start_rank as i32 - self.end_rank as i32).abs()
    }
    pub(crate) fn get_file_diff(self) -> i32 {
        (self.start_file as i32 - self.end_file as i32).abs()
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Move {
    pub start_position: Bitboard,
    pub end_position: Bitboard,
    pub move_coord: MoveCoord,
    pub promotion: Option<Pieces>,
}

impl Move {
    pub(crate) fn to_position(s: &str) -> Bitboard {
        let s_bytes = s.as_bytes();
        let col: u64 = (s_bytes[0] - b'a').into();
        let row: u64 = (s_bytes[1] - b'1').into();
        ((1 << col) << (row * RANK)).into()
    }
    pub(crate) fn to_string(&self) -> String {
        let MoveCoord {
            start_rank,
            start_file,
            end_rank,
            end_file,
        } = self.move_coord;
        let start_file_str = FILES[start_file as usize];
        let end_file_str = FILES[end_file as usize];
        let mut result = format!(
            "{}{}{}{}",
            start_file_str,
            start_rank + 1,
            end_file_str,
            end_rank + 1
        );
        if self.promotion.is_some() {
            result += match self.promotion.unwrap() {
                Pieces::Bishop => "b",
                Pieces::Knight => "n",
                Pieces::Queen => "q",
                Pieces::Rook => "r",
                _ => "",
            };
        }
        result
    }
    pub(crate) fn to_last_move(&self, piece: Pieces) -> LastMove {
        LastMove {
            last_move: *self,
            piece,
        }
    }
}

impl Default for Move {
    fn default() -> Self {
        Move {
            start_position: Bitboard::from(0),
            end_position: Bitboard::from(0),
            move_coord: MoveCoord {
                start_rank: 0,
                start_file: 0,
                end_rank: 0,
                end_file: 0,
            },
            promotion: None,
        }
    }
}

// generates bishop movement towards end position
// assumes bishop validation is done
pub(crate) fn generate_bishop_movement_board(next_move: Move) -> Bitboard {
    let Move {
        start_position,
        end_position: _,
        move_coord,
        promotion: _,
    } = next_move;
    let MoveCoord {
        start_rank,
        start_file,
        end_rank,
        end_file,
    } = move_coord;

    // check blockers
    let mut movement_board = Bitboard::from(0);
    let rank_diff = move_coord.get_rank_diff();
    // Northwest
    if start_rank < end_rank && start_file > end_file {
        for i in 1..rank_diff {
            let mut shifted_board = start_position << (RANK * i as u64);
            shifted_board >>= i as u64;
            movement_board |= shifted_board;
        }
        // Northeast
    } else if start_rank < end_rank && start_file < end_file {
        for i in 1..rank_diff {
            let mut shifted_board = start_position << (RANK * i as u64);
            shifted_board <<= i as u64;
            movement_board |= shifted_board;
        }
        // Southwest
    } else if start_rank > end_rank && start_file > end_file {
        for i in 1..rank_diff {
            let mut shifted_board = start_position >> (RANK * i as u64);
            shifted_board >>= i as u64;
            movement_board |= shifted_board;
        }
        // Southeast
    } else if start_rank > end_rank && start_file < end_file {
        for i in 1..rank_diff {
            let mut shifted_board = start_position >> (RANK * i as u64);
            shifted_board <<= i as u64;
            movement_board |= shifted_board;
        }
    }
    movement_board
}

// generates rook movement towards end position
// assumes rook validation is done
pub(crate) fn generate_rook_movement_board(next_move: Move) -> Bitboard {
    let Move {
        start_position,
        end_position: _,
        move_coord,
        promotion: _,
    } = next_move;
    let MoveCoord {
        start_rank,
        start_file,
        end_rank,
        end_file,
    } = move_coord;
    let mut movement_board = Bitboard::from(0);
    // check moves to the left
    if start_file > end_file {
        let diff = start_file - end_file;
        for i in 1..diff {
            movement_board |= start_position >> i.into();
        }
    // check moves to the right
    } else if start_file < end_file {
        let diff = end_file - start_file;
        for i in 1..diff {
            movement_board |= start_position << i.into();
        }
    // check moves above
    } else if start_rank < end_rank {
        let diff = end_rank - start_rank;
        for i in 1..diff {
            movement_board |= start_position << (RANK * i as u64);
        }
    // check moves below
    } else {
        let diff = start_rank - end_rank;
        for i in 1..diff {
            movement_board |= start_position >> (RANK * i as u64);
        }
    }
    movement_board
}

#[cfg(test)]
mod tests {
    use crate::Move;

    #[test]
    fn move_to_string_makes_valid_string() {
        let move_string = "c2c4";
        let new_move = Move::try_from(move_string).unwrap();
        assert_eq!(new_move.to_string(), move_string);

        let move_string_2 = "a2a3";
        let new_move_2 = Move::try_from(move_string_2).unwrap();
        assert_eq!(new_move_2.to_string(), move_string_2);
    }
}
