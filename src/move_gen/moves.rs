use crate::move_gen::{PAWN, CAPTURE_FLAG, DOUBLE_PUSH_FLAG, EN_PASSANT_FLAG, KING, KS_CASTLES_FLAG, QS_CASTLES_FLAG, PROMOTION_FLAG};

use super::BoardState;
use zobrist::Z_HASH;

//history struct: piece 4 bits, castling rights next 4, EP square next 6
const PIECE_MASK : u32 = 0b1111;
const CASTLE_MASK : u32 = 0b11110000;
pub const EP_MASK : u32 = 0b11111100000000;

const PROMOTION_MASK : u16 = 0b011;

const CASTLING_SHENANIGANS : [u32; 64] = [
    4294967231, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 4294967103, 0xFFFFFFFF, 0xFFFFFFFF, 4294967167,
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
    4294967279, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 4294967247, 0xFFFFFFFF, 0xFFFFFFFF, 4294967263,
];

// PSTs indexed by [piece_type][square]
pub const PST: [[i32; 64]; 16] = {
    let mut tables = [[0; 64]; 16];
    let p_raw = [
         0,  0,  0,  0,  0,  0,  0,  0,
        78, 83, 86, 73,102, 82, 85, 90,
         7, 29, 21, 44, 40, 31, 44,  7,
       -17, 16, -2, 15, 14,  0, 15,-13,
       -26,  3, 10,  9,  6,  1,  0,-23,
       -22,  9,  5,-11,-10, -2,  3,-19,
       -31,  8, -7,-37,-36,-14,  3,-31,
         0,  0,  0,  0,  0,  0,  0,  0
    ];
    // KNIGHT
    let n_raw = [
       -66,-53,-75,-75,-10,-55,-58,-70,
        -3, -6,100,-36,  4, 62, -4,-14,
        10, 67,  1, 74, 73, 27, 62, -2,
        24, 24, 45, 37, 33, 41, 25, 17,
        -1,  5, 31, 21, 22, 35,  2,  0,
       -18, 10, 13, 22, 18, 15, 11,-14,
       -23,-15,  2,  0,  2,  0,-23,-20,
       -74,-23,-26,-24,-19,-35,-22,-69
    ];
    // BISHOP
    let b_raw = [
       -59,-78,-82,-76,-23,-107,-37,-50,
       -11, 20, 35,-42,-39, 31,  2,-22,
        -9, 39,-32, 41, 52,-10, 28,-14,
        25, 17, 20, 34, 26, 25, 15, 10,
        13, 10, 17, 23, 17, 16,  0,  7,
        14, 25, 24, 15,  8, 25, 20, 15,
        19, 20, 11,  6,  7,  6, 20, 16,
        -7,  2,-15,-12,-14,-15,-10,-10
    ];
    // ROOK
    let r_raw = [
        35, 29, 33,  4, 37, 33, 56, 50,
        55, 29, 56, 67, 55, 62, 34, 60,
        19, 35, 28, 33, 45, 27, 25, 15,
         0,  5, 16, 13, 18, -4, -9, -6,
       -28,-35,-16,-21,-13,-29,-46,-30,
       -42,-28,-42,-25,-25,-35,-26,-46,
       -53,-38,-31,-26,-29,-43,-44,-53,
       -30,-24,-18,  5, -2,-18,-31,-32
    ];
    // QUEEN
    let q_raw = [
         6,  1, -8,-104, 69, 24, 88, 26,
        14, 32, 60,-10, 20, 76, 57, 24,
        -2, 43, 32, 60, 72, 63, 43,  2,
         1,-16, 22, 17, 25, 20,-13, -6,
       -14,-15, -2, -5, -1,-10,-20,-22,
       -30, -6,-13,-11,-16,-11,-16,-27,
       -36,-18,  0,-19,-15,-15,-21,-38,
       -39,-30,-31,-13,-31,-36,-34,-42
    ];
    // KING
    let k_raw = [
         4, 54, 47,-99,-99, 60, 83,-62,
       -32, 10, 55, 56, 56, 55, 10,  3,
       -62, 12,-57, 44,-67, 28, 37,-31,
       -55, 50, 11, -4,-19, 13,  0,-49,
       -55,-43,-52,-28,-51,-47, -8,-50,
       -47,-42,-43,-79,-64,-32,-29,-32,
        -4,  3,-14,-50,-57,-18, 13,  4,
        17, 30, -3,-14,  6, -1, 40, 18
    ];
    let values = [100, 280, 320, 479, 929, 60000];
    let types = [p_raw, n_raw, b_raw, r_raw, q_raw, k_raw];
    let mut i = 0usize;
    while i < 6{
        let p_idx = (i + 2) << 1;
        let val = values[i];
        let raw = types[i];
        
        let mut sq = 0;
        while sq < 64 {
            // White: Normal score
            tables[p_idx][sq] = val + raw[sq ^ 56];
            // Black: Flipped index (^56) and negated score
            tables[p_idx + 1][sq] = -(val + raw[sq]);
            sq += 1;
        }
        i += 1;
    }
    tables
};

impl BoardState{
    pub fn make_move(&mut self, m : u16){
        let source = (m >> 10) & 0x3f;
        let dest = (m >> 4) & 0x3f;
        let flag = m & 0b1111;

        self.zobrist_hash ^= Z_HASH.castling_hash[((self.history[self.ply] & CASTLE_MASK) >> 4) as usize];
        self.zobrist_hash ^= Z_HASH.en_passant_hash[((self.history[self.ply] & EP_MASK) >> 8) as usize];
        //let old_history : u32 = self.history[self.ply];
        let mut new_history : u32 = self.history[self.ply] & CASTLE_MASK;
        new_history &= CASTLING_SHENANIGANS[source as usize];
        new_history &= CASTLING_SHENANIGANS[dest as usize];

        let ep_square = ((flag == DOUBLE_PUSH_FLAG) as u16) * dest;
        new_history += (ep_square as u32) << 8;
        if flag & CAPTURE_FLAG != 0 {
            let mut capture_loc = dest;
            if flag == EN_PASSANT_FLAG {
                capture_loc = ((self.history[self.ply] & EP_MASK) >> 8) as u16;
            }
            new_history += self.mailbox[capture_loc as usize] as u32;
            self.remove_piece(capture_loc);
        }else if flag == KS_CASTLES_FLAG {
            self.move_piece(source + 3, source + 1);
        }else if flag == QS_CASTLES_FLAG{
            self.move_piece(source - 4, source - 1);
        }
        self.move_piece(source, dest);
        if flag & PROMOTION_FLAG != 0 {
            self.remove_piece(dest);
            let piece = (flag & PROMOTION_MASK) + 3;
            let full_piece = (piece << 1) as u8 + self.side_to_move as u8;
            self.add_piece(full_piece, dest as usize);
        }

        self.side_to_move = !self.side_to_move;
        self.ply += 1;
        self.history[self.ply] = new_history;
        self.zobrist_hash ^= Z_HASH.castling_hash[((new_history & CASTLE_MASK) >> 4) as usize];
        self.zobrist_hash ^= Z_HASH.en_passant_hash[((new_history & EP_MASK) >> 8) as usize];
        self.zobrist_hash ^= Z_HASH.color_hash;
    }

    pub fn unmake_move(&mut self, m : u16){
        let source = (m >> 10) & 0x3f;
        let dest = (m >> 4) & 0x3f;
        let flag = m & 0b1111;
        let cur_hist = self.history[self.ply];

        self.zobrist_hash ^= Z_HASH.castling_hash[((cur_hist & CASTLE_MASK) >> 4) as usize];
        self.zobrist_hash ^= Z_HASH.en_passant_hash[((cur_hist & EP_MASK) >> 8) as usize];

        self.move_piece(dest, source);

        if flag & CAPTURE_FLAG != 0 {
            let mut capture_loc = dest;
            if flag == EN_PASSANT_FLAG {
                capture_loc = ((self.history[self.ply - 1] & EP_MASK) >> 8) as u16;
            }
            self.add_piece((cur_hist & PIECE_MASK) as u8, capture_loc as usize);
        }else if flag == KS_CASTLES_FLAG{
            self.move_piece(source + 1, source + 3);
        }else if flag == QS_CASTLES_FLAG{
            self.move_piece(source - 1, source - 4);
        }

        if flag & PROMOTION_FLAG != 0 {
            self.remove_piece(source);
            self.add_piece((PAWN << 1) as u8 + (!self.side_to_move) as u8, source as usize);
        }

        self.side_to_move = !self.side_to_move;
        self.ply -= 1;
        self.zobrist_hash ^= Z_HASH.castling_hash[((self.history[self.ply] & CASTLE_MASK) >> 4) as usize];
        self.zobrist_hash ^= Z_HASH.en_passant_hash[((self.history[self.ply] & EP_MASK) >> 8) as usize];
        self.zobrist_hash ^= Z_HASH.color_hash;
    }

    pub fn make_null_move(&mut self){
        let cur_hist = self.history[self.ply];
        self.zobrist_hash ^= Z_HASH.en_passant_hash[((cur_hist & EP_MASK) >> 8) as usize];

        let new_history = cur_hist & CASTLE_MASK;
        self.side_to_move = !self.side_to_move;
        self.ply += 1;
        self.history[self.ply] = new_history;
        self.zobrist_hash ^= Z_HASH.en_passant_hash[0];
        self.zobrist_hash ^= Z_HASH.color_hash;
    }

    pub fn unmake_null_move(&mut self){
        self.zobrist_hash ^= Z_HASH.en_passant_hash[0];
        self.side_to_move = !self.side_to_move;
        self.ply -= 1;
        self.zobrist_hash ^= Z_HASH.en_passant_hash[((self.history[self.ply] & EP_MASK) >> 8) as usize];
        self.zobrist_hash ^= Z_HASH.color_hash;
    }

    //check if the move just played is legal, i.e. if the king can be taken
    #[inline]
    pub fn check_invalid(&self) -> bool{ 
        let mut king_board = self.bitboards[KING] & self.bitboards[(!self.side_to_move) as usize];
        return self.sq_attacked(BoardState::pop_lsb(&mut king_board), self.side_to_move as usize);
    }

    //check if king is in check in current position
    #[inline]
    pub fn position_in_check(&self) -> bool{ 
        let mut king_board = self.bitboards[KING] & self.bitboards[(self.side_to_move) as usize];
        return self.sq_attacked(BoardState::pop_lsb(&mut king_board), !self.side_to_move as usize);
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

        self.eval -= PST[piece][source as usize];
        self.eval += PST[piece][dest as usize];

        self.zobrist_hash ^= Z_HASH.piece_hash[piece][source as usize] ^ Z_HASH.piece_hash[piece][dest as usize];
    }

    #[inline]
    pub fn remove_piece(&mut self, square : u16){
        let piece = self.mailbox[square as usize] as usize;
        self.bitboards[piece >> 1] &= !BoardState::OCCUPY_SQUARE[square as usize];
        self.bitboards[piece & 1] &= !BoardState::OCCUPY_SQUARE[square as usize];
        self.mailbox[square as usize] = 0;
        self.eval -= PST[piece][square as usize];
        self.zobrist_hash ^= Z_HASH.piece_hash[piece][square as usize];
    }

    #[inline]
    pub fn add_piece(&mut self, piece : u8, square : usize) {
        self.mailbox[square] = piece;
        let bb = BoardState::square_to_bb(square);
        self.bitboards[(piece & 1) as usize] |= bb;
        self.bitboards[(piece >> 1) as usize] |= bb;
        self.eval += PST[piece as usize][square as usize];
        self.zobrist_hash ^= Z_HASH.piece_hash[piece as usize][square];
    }
}

mod zobrist;