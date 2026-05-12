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
    fn go_one_up(square : u16) -> u16;
    const PROMO_RANK_MASK : u64;
    const DOUBLE_PUSH_MASK : u64;

    const KS_CASTLING_FLAG : u32;
    const QS_CASTLING_FLAG : u32;
    const KS_CASTLING_OCCUPANCY_MASK : u64;
    const QS_CASTLING_OCCUPANCY_MASK : u64;
    const KS_CASTLE_MOVE : Move;
    const QS_CASTLE_MOVE : Move;
    const KS_CASTLE_PASS_SQUARES : [u16; 2];
    const QS_CASTLE_PASS_SQUARES : [u16; 2];
    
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
    fn generate_moves<S: Side> (&self, move_list : &mut[Move]) -> usize{
        let mut move_list_ind : usize = 0;
        let our_board = self.bitboards[S::US];
        let their_board = self.bitboards[S::THEM];
        let occupied = our_board | their_board;
        let empty : u64 = !occupied;
        let cur_hist = self.history[self.ply];

        //calculate all pawn moves
        let pawn_board = our_board & self.bitboards[PAWN];
        
        //en passants first
        let ep_sq = ((cur_hist & moves::EP_MASK) >> 8) as u16;
        let mut en_passants = pawn_board & tables::EP_LOOKUP_TABLE[ep_sq as usize];
        while en_passants != 0 {
            let source = BoardState::pop_lsb(&mut en_passants);
            let dest = S::go_one_up(ep_sq);
            move_list[move_list_ind] = (source << 10) | (dest << 4) | EN_PASSANT_FLAG;
            move_list_ind += 1;
        }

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
            move_list[move_list_ind] = (S::undo_two_up(dest) << 10) | (dest << 4) | DOUBLE_PUSH_FLAG;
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
            let targets = BoardState::get_bishop_attacks(source as usize, occupied);
            BoardState::add_quiet_moves(move_list, &mut move_list_ind, source, targets & empty);
            BoardState::add_capture_moves(move_list, &mut move_list_ind, source, targets & their_board);
        }

        //rook moves 
        let mut rook_board = our_board & (self.bitboards[ROOK] | self.bitboards[QUEEN]);
        while rook_board != 0 {
            let source = BoardState::pop_lsb(&mut rook_board);
            let targets = BoardState::get_rook_attacks(source as usize, occupied);
            BoardState::add_quiet_moves(move_list, &mut move_list_ind, source, targets & empty);
            BoardState::add_capture_moves(move_list, &mut move_list_ind, source, targets & their_board);
        }

        //Kings
        let king_pos = BoardState::pop_lsb(&mut(self.bitboards[KING] & our_board));
        let king_targets = tables::KING_LOOKUP_TABLE[king_pos as usize];
        BoardState::add_quiet_moves(move_list, &mut move_list_ind, king_pos, king_targets & empty);
        BoardState::add_capture_moves(move_list, &mut move_list_ind, king_pos, king_targets & their_board);

        //castling: We only check the current king location and pass through square
        //check for final king location is done in check_legal
        if S::KS_CASTLING_FLAG & cur_hist != 0 && S::KS_CASTLING_OCCUPANCY_MASK & occupied == 0 
            && (!self.sq_attacked(S::KS_CASTLE_PASS_SQUARES[0], S::THEM)) 
            && (!self.sq_attacked(S::KS_CASTLE_PASS_SQUARES[1], S::THEM)) {
            move_list[move_list_ind] = S::KS_CASTLE_MOVE;
            move_list_ind += 1;
        }
        if S::QS_CASTLING_FLAG & cur_hist != 0 && S::QS_CASTLING_OCCUPANCY_MASK & occupied == 0 
            && (!self.sq_attacked(S::QS_CASTLE_PASS_SQUARES[0], S::THEM)) 
            && (!self.sq_attacked(S::QS_CASTLE_PASS_SQUARES[1], S::THEM)) {
            move_list[move_list_ind] = S::QS_CASTLE_MOVE;
            move_list_ind += 1;
        }
    
        move_list_ind
    }

    pub fn gen_captures(&self, move_list : &mut[Move]) -> usize {
        if self.side_to_move {
            self.generate_captures::<black::Black>(move_list)
        }
        else{
            self.generate_captures::<white::White>(move_list)
        }
    }

    fn generate_captures<S: Side> (&self, move_list : &mut[Move]) -> usize{
        let mut move_list_ind : usize = 0;
        let our_board = self.bitboards[S::US];
        let their_board = self.bitboards[S::THEM];
        let occupied = our_board | their_board;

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

        //calculate knight moves
        let mut knight_board = our_board & self.bitboards[KNIGHT];
        while knight_board != 0 {
            let source = BoardState::pop_lsb(&mut knight_board);
            let targets = tables::KNIGHT_LOOKUP_TABLE[source as usize];
            BoardState::add_capture_moves(move_list, &mut move_list_ind, source, targets & their_board);
        }

        //bishop and queen diag moves
        let mut bishop_board = our_board & (self.bitboards[BISHOP] | self.bitboards[QUEEN]);
        while bishop_board != 0 {
            let source = BoardState::pop_lsb(&mut bishop_board);
            let targets = BoardState::get_bishop_attacks(source as usize, occupied);
            BoardState::add_capture_moves(move_list, &mut move_list_ind, source, targets & their_board);
        }

        //rook moves 
        let mut rook_board = our_board & (self.bitboards[ROOK] | self.bitboards[QUEEN]);
        while rook_board != 0 {
            let source = BoardState::pop_lsb(&mut rook_board);
            let targets = BoardState::get_rook_attacks(source as usize, occupied);
            BoardState::add_capture_moves(move_list, &mut move_list_ind, source, targets & their_board);
        }

        //Kings
        let king_pos = BoardState::pop_lsb(&mut(self.bitboards[KING] & our_board));
        let king_targets = tables::KING_LOOKUP_TABLE[king_pos as usize];
        BoardState::add_capture_moves(move_list, &mut move_list_ind, king_pos, king_targets & their_board);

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

    //returns if the square is attacked by side, for castles check before move is made -> opposite
    //for legality -> same side as current side to move
    #[inline]
    pub fn sq_attacked(&self, square : u16, side : usize) -> bool{
        let us = self.bitboards[side];
        let occupied = self.bitboards[WHITE] | self.bitboards[BLACK];

        let pawn_caps = tables::REVERSE_PAWN_CAPTURE_LOOKUP[side][square as usize];
        if pawn_caps & us & self.bitboards[PAWN] != 0 {
            //println!("ATACKED: {}", square);
            return true;
        }
        if tables::KNIGHT_LOOKUP_TABLE[square as usize] & us & self.bitboards[KNIGHT] != 0 {
            return true;
        }
        if tables::KING_LOOKUP_TABLE[square as usize] & us & self.bitboards[KING] != 0 {
            return true;
        }
        //everything orthogonal
        let ortho_targets = BoardState::get_rook_attacks(square as usize, occupied);
        if ortho_targets & us & (self.bitboards[ROOK] | self.bitboards[QUEEN]) != 0 {
            //println!("ATACKED ORTHO: {}", square);
            return true;
        }
        //diags
        let diag_targets = BoardState::get_bishop_attacks(square as usize, occupied);
        if diag_targets & us & (self.bitboards[BISHOP] | self.bitboards[QUEEN]) != 0 {
            return true;
        }
        return false;
    }
}

pub mod white;
pub mod black;
pub mod magics;
mod tables;