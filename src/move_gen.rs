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

const CAPTURE_FLAG : u16 = 0b1000;
const DOUBLE_PUSH_FLAG : u16 = 0b0001;
const KS_CASTLES_FLAG : u16 = 0b0010;
const QS_CASTLES_FLAG : u16 = 0b0011;
const EN_PASSANT_FLAG : u16 = 0b1001;
const PROMOTION_FLAG : u16 = 0b0100;
pub struct BoardState {
    bitboards : [u64; 8],
    pub mailbox : [Piece; 64],
    side_to_move : bool,
    history : [u32; 300],
    ply : usize,
    eval : i32,
    zobrist_hash : u64
    //history implemented as such:
    //last 4 bits: captured piece
    //next 4 bits: castling rights
}

impl BoardState {
    fn clear_board(&mut self){
        self.bitboards.fill(0);
        self.mailbox.fill(0);
        self.ply = 0;
        self.eval = 0;
    }

    #[inline]
    fn square_to_bb(square : Square) -> u64{
        1u64 << square
    }

    #[inline]
    pub fn simple_eval(&self) -> i32{
        if self.side_to_move {
            return -self.eval;
        }
        return self.eval;
    }
}

impl Default for BoardState{
    fn default() -> Self {
        BoardState::init_magics();
        Self {
            bitboards: [0; 8],
            mailbox: [0; 64],
            side_to_move: false,
            history : [0; 300],
            ply : 0,
            eval : 0,
            zobrist_hash: 0
        }
    }
}

pub mod util;
pub mod generation;
pub mod moves;