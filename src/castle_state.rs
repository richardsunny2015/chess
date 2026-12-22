use crate::{
    bitboard::Bitboard,
    constants::{
        BLACK_KING_START, BLACK_LEFT_ROOK_START, BLACK_RIGHT_ROOK_START, WHITE_KING_START,
        WHITE_LEFT_ROOK_START, WHITE_RIGHT_ROOK_START,
    },
    r#move::Move,
};

#[derive(Clone, Copy)]
pub struct WhiteCastleState {
    pub king_has_moved: bool,
    pub left_rook_has_moved: bool,
    pub right_rook_has_moved: bool,
}

#[derive(Clone, Copy)]
pub struct BlackCastleState {
    pub king_has_moved: bool,
    pub left_rook_has_moved: bool,
    pub right_rook_has_moved: bool,
}

#[derive(Copy, Clone)]
pub struct CastleState {
    pub white_castle: WhiteCastleState,
    pub black_castle: BlackCastleState,
}

trait SideCastleState {
    fn update_rook_state(&mut self, next_move: Move);
    fn update_king_state(&mut self, next_move: Move);
    fn can_castle(&self, next_move: Move) -> bool;
}

impl SideCastleState for WhiteCastleState {
    fn can_castle(&self, next_move: Move) -> bool {
        let Move {
            start_position,
            end_position,
            move_coord: _,
            promotion: _,
        } = next_move;
        let left = start_position > end_position;
        if left {
            !self.king_has_moved && !self.left_rook_has_moved
        } else {
            !self.king_has_moved && !self.right_rook_has_moved
        }
    }
    fn update_rook_state(&mut self, next_move: Move) {
        let Move {
            start_position,
            end_position: _,
            move_coord: _,
            promotion: _,
        } = next_move;
        if start_position & Bitboard::from(WHITE_LEFT_ROOK_START) != 0 {
            self.left_rook_has_moved = true;
        } else if start_position & Bitboard::from(WHITE_RIGHT_ROOK_START) != 0 {
            self.right_rook_has_moved = true;
        }
    }
    fn update_king_state(&mut self, next_move: Move) {
        let Move {
            start_position,
            end_position: _,
            move_coord: _,
            promotion: _,
        } = next_move;
        if start_position & Bitboard::from(WHITE_KING_START) != 0 {
            self.king_has_moved = true;
        }
    }
}

impl SideCastleState for BlackCastleState {
    fn can_castle(&self, next_move: Move) -> bool {
        let Move {
            start_position,
            end_position,
            move_coord: _,
            promotion: _,
        } = next_move;
        let left = start_position > end_position;
        if left {
            !self.king_has_moved && !self.left_rook_has_moved
        } else {
            !self.king_has_moved && !self.right_rook_has_moved
        }
    }
    fn update_rook_state(&mut self, next_move: Move) {
        let Move {
            start_position,
            end_position: _,
            move_coord: _,
            promotion: _,
        } = next_move;
        if start_position & Bitboard::from(BLACK_LEFT_ROOK_START) != 0 {
            self.left_rook_has_moved = true;
        } else if start_position & Bitboard::from(BLACK_RIGHT_ROOK_START) != 0 {
            self.right_rook_has_moved = true;
        }
    }
    fn update_king_state(&mut self, next_move: Move) {
        let Move {
            start_position,
            end_position: _,
            move_coord: _,
            promotion: _,
        } = next_move;
        if start_position & Bitboard::from(BLACK_KING_START) != 0 {
            self.king_has_moved = true;
        }
    }
}

impl CastleState {
    pub fn can_castle(&self, white_turn: bool, next_move: Move) -> bool {
        if white_turn {
            self.white_castle.can_castle(next_move)
        } else {
            self.black_castle.can_castle(next_move)
        }
    }
    pub fn update_rook_state(&mut self, white_turn: bool, next_move: Move) {
        if white_turn {
            self.white_castle.update_rook_state(next_move);
        } else {
            self.black_castle.update_rook_state(next_move);
        }
    }
    pub fn update_king_state(&mut self, white_turn: bool, next_move: Move) {
        if white_turn {
            self.white_castle.update_king_state(next_move);
        } else {
            self.black_castle.update_king_state(next_move);
        }
    }
}

pub fn is_castling_move(next_move: Move) -> bool {
    next_move.move_coord.get_file_diff() == 2 && next_move.move_coord.get_rank_diff() == 0
}

impl Default for WhiteCastleState {
    fn default() -> Self {
        Self {
            king_has_moved: false,
            left_rook_has_moved: false,
            right_rook_has_moved: false,
        }
    }
}

impl Default for BlackCastleState {
    fn default() -> Self {
        Self {
            king_has_moved: false,
            left_rook_has_moved: false,
            right_rook_has_moved: false,
        }
    }
}
impl Default for CastleState {
    fn default() -> Self {
        Self {
            white_castle: WhiteCastleState::default(),
            black_castle: BlackCastleState::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        bitboard::Bitboard,
        castle_state::CastleState,
        constants::{BLACK_RIGHT_ROOK_START, RANK, WHITE_LEFT_ROOK_START},
        r#move::{Move, MoveCoord},
    };

    #[test]
    fn update_rook_state_sets_to_true_correctly() {
        let mut castle_state = CastleState::default();
        let mut white_turn = true;
        let white_left_rook_start = Bitboard::from(WHITE_LEFT_ROOK_START);
        let white_left_rook_end = white_left_rook_start << RANK;
        let white_next_move = Move {
            start_position: white_left_rook_start,
            end_position: white_left_rook_end,
            move_coord: MoveCoord::generate_coord(white_left_rook_start, white_left_rook_end),
            promotion: None,
        };

        let black_left_rook_start = Bitboard::from(BLACK_RIGHT_ROOK_START);
        let black_left_rook_end = black_left_rook_start << RANK;
        let black_next_move = Move {
            start_position: black_left_rook_start,
            end_position: black_left_rook_end,
            move_coord: MoveCoord::generate_coord(black_left_rook_start, black_left_rook_end),
            promotion: None,
        };

        // should set white left rook has moved
        castle_state.update_rook_state(white_turn, white_next_move);
        assert!(castle_state.white_castle.left_rook_has_moved);
        assert!(!castle_state.white_castle.right_rook_has_moved);

        // should set black right rook has moved
        white_turn = false;
        castle_state.update_rook_state(white_turn, black_next_move);
        assert!(castle_state.black_castle.right_rook_has_moved);
        assert!(!castle_state.black_castle.left_rook_has_moved);
    }
}
