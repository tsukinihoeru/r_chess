use crate::move_gen::CAPTURE_FLAG;

use super::BoardState;

//history struct: piece 4 bits
const PIECE_MASK : u32 = 0b1111;

impl BoardState{
    pub fn make_move(&mut self, m : u16){
        let source = (m >> 10) & 0x3f;
        let dest = (m >> 4) & 0x3f;
        let flag = m & 0b1111;

        //let old_history : u32 = self.history[self.ply];
        let mut new_history : u32 = 0;
        if flag & CAPTURE_FLAG != 0 {
            //logic needs to change for en passants
            new_history = self.mailbox[dest as usize] as u32;
            self.remove_piece(dest);
        }

        self.move_piece(source, dest);

        self.side_to_move = !self.side_to_move;
        self.ply += 1;
        self.history[self.ply] = new_history;
    }

    pub fn unmake_move(&mut self, m : u16){
        let source = (m >> 10) & 0x3f;
        let dest = (m >> 4) & 0x3f;
        let flag = m & 0b1111;
        let cur_hist = self.history[self.ply];

        self.move_piece(dest, source);

        if flag & CAPTURE_FLAG != 0 {
            self.add_piece((cur_hist & PIECE_MASK) as u8, dest as usize);
        }

        self.side_to_move = !self.side_to_move;
        self.ply -= 1;
    }



    //assumes that dest is empty
    #[inline]
    pub fn move_piece(&mut self, source : u16, dest : u16){
        let mask = BoardState::OCCUPY_SQUARE[source as usize] | BoardState::OCCUPY_SQUARE[dest as usize];
        let piece = self.mailbox[source as usize] as usize;
        self.bitboards[piece >> 1] ^= mask;
        self.bitboards[piece & 1] ^= mask;
        self.mailbox[dest as usize] = self.mailbox[source as usize];
        self.mailbox[source as usize] = 0;
    }

    #[inline]
    pub fn remove_piece(&mut self, square : u16){
        let piece = self.mailbox[square as usize] as usize;
        self.bitboards[piece >> 1] &= !BoardState::OCCUPY_SQUARE[square as usize];
        self.bitboards[piece & 1] &= !BoardState::OCCUPY_SQUARE[square as usize];
        self.mailbox[square as usize] = 0;
    }

    #[inline]
    pub fn add_piece(&mut self, piece : u8, square : usize) {
        self.mailbox[square] = piece;
        let bb = BoardState::square_to_bb(square);
        self.bitboards[(piece & 1) as usize] |= bb;
        self.bitboards[(piece >> 1) as usize] |= bb;
    }
}