use crate::move_gen::*;

pub trait Side {
    const US : usize;
    const THEM : usize;
    
    //following functions define left right pawn captures and pawn pushes
    // shift left and right should already precompute the a and h file masks
    fn shift_right(pawn_board : u64) -> u64;
    fn shift_left(pawn_board : u64) -> u64;
    fn shift_up(pawn_board : u64) -> u64;

    fn undo_left_capture(square : u16) -> u16;
    fn undo_right_capture(square : u16) -> u16;
    fn undo_one_up(square : u16) -> u16;
    fn undo_two_up(square : u16) -> u16;
    const PROMO_RANK_MASK : u64;
    const DOUBLE_PUSH_MASK : u64;
}

impl BoardState{
    pub fn gen_moves(&self, move_list : &mut[Move]) -> usize {
        if self.side_to_move {
            self.generate_moves::<black::Black>(move_list)
        }
        else{
            self.generate_moves::<white::White>(move_list)
        }
    }
    pub fn generate_moves<S: Side> (&self, move_list : &mut[Move]) -> usize{
        let mut move_list_ind : usize = 0;
        let our_board = self.bitboards[S::US];
        let their_board = self.bitboards[S::THEM];
        let occupied = our_board | their_board;
        let empty : u64 = !occupied;

        //calculate all pawn moves
        let pawn_board = our_board & self.bitboards[PAWN];
        
        let left_captures = S::shift_left(pawn_board) & their_board;
        let mut left_promo_caps: u64 = left_captures & S::PROMO_RANK_MASK;
        let mut left_captures = left_captures ^ left_promo_caps;
        while left_captures != 0 {
            let dest = BoardState::pop_lsb(&mut left_captures);
            move_list[move_list_ind] = (S::undo_left_capture(dest) << 10) | (dest << 4) | CAPTURE_FLAG;
            move_list_ind += 1;
        }
        while left_promo_caps != 0 {
            let dest: u16 = BoardState::pop_lsb(&mut left_promo_caps);
            BoardState::add_promo_captures(move_list, & mut move_list_ind, S::undo_left_capture(dest), dest);
        }
        
        let right_captures = S::shift_right(pawn_board) & their_board;
        let mut right_promo_caps = right_captures & S::PROMO_RANK_MASK;
        let mut right_captures = right_captures ^ right_promo_caps;
        while right_captures != 0 {
            let dest = BoardState::pop_lsb(&mut right_captures);
            move_list[move_list_ind] = (S::undo_right_capture(dest) << 10) | (dest << 4) | CAPTURE_FLAG;
            move_list_ind += 1;
        }
        while right_promo_caps != 0 {
            let dest = BoardState::pop_lsb(&mut right_promo_caps);
            BoardState::add_promo_captures(move_list, &mut move_list_ind, S::undo_right_capture(dest), dest);
        }

        let one_up = S::shift_up(pawn_board) & empty;
        let mut two_up: u64 = S::shift_up(one_up) & empty & S::DOUBLE_PUSH_MASK;
        let mut normal_promos = one_up & S::PROMO_RANK_MASK;
        let mut one_up = one_up ^ normal_promos;
        while one_up != 0 {
            let dest = BoardState::pop_lsb(&mut one_up);
            move_list[move_list_ind] = (S::undo_one_up(dest) << 10) | (dest << 4);
            move_list_ind += 1;
        }
        while normal_promos != 0 {
            let dest = BoardState::pop_lsb(&mut normal_promos);
            for flag in 4..=7u16 {
                move_list[move_list_ind] = (S::undo_one_up(dest) << 10) | (dest << 4) | flag;
                move_list_ind += 1; 
            }
        }
        
        while two_up != 0{
            let dest = BoardState::pop_lsb(&mut two_up);
            move_list[move_list_ind] = (S::undo_two_up(dest) << 10) | (dest << 4);
            move_list_ind += 1;
        }

        //calculate knight moves
        let mut knight_board = our_board & self.bitboards[KNIGHT];
        while knight_board != 0 {
            let source = BoardState::pop_lsb(&mut knight_board);
            let targets = tables::KNIGHT_LOOKUP_TABLE[source as usize];
            BoardState::add_quiet_moves(move_list, &mut move_list_ind, source, targets & empty);
            BoardState::add_capture_moves(move_list, &mut move_list_ind, source, targets & their_board);
        }

        //bishop and queen diag moves
        let mut bishop_board = our_board & (self.bitboards[BISHOP] | self.bitboards[QUEEN]);
        while bishop_board != 0 {
            let source = BoardState::pop_lsb(&mut bishop_board);
            let targets = BoardState::hyp_quint(source, 
                    tables::DIAGONAL_MASKS[(7 - (source % 8) + source/8) as usize], occupied) 
                | BoardState::hyp_quint(source, 
                    tables::ANTIDIAGONAL_MASKS[((source % 8) + source/8) as usize], occupied);
            BoardState::add_quiet_moves(move_list, &mut move_list_ind, source, targets & empty);
            BoardState::add_capture_moves(move_list, &mut move_list_ind, source, targets & their_board);
        }

        //rook moves
        let mut rook_board = our_board & (self.bitboards[ROOK] | self.bitboards[QUEEN]);
        while rook_board != 0 {
            let source = BoardState::pop_lsb(&mut rook_board);
            let targets = BoardState::hyp_quint(source, tables::FILE_MASKS[(source % 8) as usize], occupied)
            | BoardState::hyp_quint(source, tables::RANK_MASKS[(source / 8) as usize], occupied);
            BoardState::add_quiet_moves(move_list, &mut move_list_ind, source, targets & empty);
            BoardState::add_capture_moves(move_list, &mut move_list_ind, source, targets & their_board);
        }

        //king moves, not accounting for illegal and castling
        //only one king exists, remove the if statement after we check legal moves
        if self.bitboards[KING] & our_board != 0{
            let king_pos = BoardState::pop_lsb(&mut(self.bitboards[KING] & our_board));
            let king_targets = tables::KING_LOOKUP_TABLE[king_pos as usize];
            BoardState::add_quiet_moves(move_list, &mut move_list_ind, king_pos, king_targets & empty);
            BoardState::add_capture_moves(move_list, &mut move_list_ind, king_pos, king_targets & their_board);
        }
        move_list_ind
    }
    #[inline]
    fn add_promo_captures(move_list : &mut[Move], move_ind : &mut usize, source : u16, dest : u16){
        for flag in 12..=15u16 {
            move_list[*move_ind] = (source << 10) | (dest << 4) | flag;
            *move_ind += 1; 
        }
    }

    //adds all quiet moves from source to bb of destinations
    #[inline]
    fn add_quiet_moves(move_list : &mut[Move], move_ind : &mut usize, source : u16, mut dests_bb : u64){
        while dests_bb != 0 {
            let dest = BoardState::pop_lsb(&mut dests_bb);
            move_list[*move_ind] = (source << 10) | (dest << 4);
            *move_ind += 1; 
        }
    }

    #[inline]
    fn add_capture_moves(move_list : &mut[Move], move_ind : &mut usize, source : u16, mut dests_bb : u64){
        while dests_bb != 0 {
            let dest = BoardState::pop_lsb(&mut dests_bb);
            move_list[*move_ind] = (source << 10) | (dest << 4) | CAPTURE_FLAG;
            *move_ind += 1; 
        }
    }
}

pub mod white;
pub mod black;
mod tables;