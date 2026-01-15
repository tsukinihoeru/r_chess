type Piece = u8;
type Square = usize;
type Move = u16;

const WHITE : usize = 0;
const BLACK : usize = 1;
const PAWN : usize = 2;
const KNIGHT : usize = 3;
const BISHOP : usize = 4;
const ROOK : usize = 5;
const QUEEN : usize = 6;
const KING : usize = 7;

const CAPTURE_FLAG : u16 = 8;

pub struct BoardState {
    bitboards : [u64; 8],
    mailbox : [Piece; 64],
    side_to_move : bool,
    history : [u32; 300],
    ply : usize
    //history implemented as such:
    //last 8 bits: captured piece
}

impl BoardState {
    fn clear_board(&mut self){
        self.bitboards.fill(0);
        self.mailbox.fill(0);
    }

    #[inline]
    fn square_to_bb(square : Square) -> u64{
        1u64 << square
    }
}

impl Default for BoardState{
    fn default() -> Self {
        Self {
            bitboards: [0; 8],
            mailbox: [0; 64],
            side_to_move: false,
            history : [0; 300],
            ply : 0
        }
    }
}

pub mod util;
pub mod generation;
pub mod moves;