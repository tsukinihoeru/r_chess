use crate::move_gen::BoardState;

use super::Side;

pub struct White{}

impl White{
    const ANTI_H_FILE_MASK : u64 = 0x7F7F7F7F7F7F7F7F;
    const ANTI_A_FILE_MASK : u64 = 0xFEFEFEFEFEFEFEFE;
    
}

impl Side for White{
    const US : usize = 0;
    const THEM : usize = 1;
    const DOUBLE_PUSH_MASK : u64 = 0x00000000ff000000;
    
    #[inline]
    fn shift_right(pawn_board : u64) -> u64 {
        (pawn_board << 9) & White::ANTI_A_FILE_MASK
    }
    #[inline]
    fn shift_left(pawn_board : u64) -> u64 {
        (pawn_board << 7) & White::ANTI_H_FILE_MASK
    }
    #[inline]
    fn shift_up(pawn_board : u64) -> u64 {
        pawn_board << 8
    }
    #[inline]
    fn undo_left_capture(square : u16) -> u16 {
        square - 7
    }
    #[inline]
    fn undo_right_capture(square : u16) -> u16 {
        square - 9
    }
    #[inline]
    fn undo_one_up(square : u16) -> u16 {
        square - 8
    }
    #[inline]
    fn undo_two_up(square : u16) -> u16 {
        square - 16
    }
    #[inline]
    fn go_one_up(square : u16) -> u16 {
        square + 8
    }
    const PROMO_RANK_MASK : u64 = 0xff00000000000000;
    const KS_CASTLING_FLAG : u32 = BoardState::WKS_CASTLING_RIGHTS;
    const QS_CASTLING_FLAG : u32 = BoardState::WQS_CASTLING_RIGHTS;
    const KS_CASTLING_OCCUPANCY_MASK : u64 = 0x60;
    const QS_CASTLING_OCCUPANCY_MASK : u64 = 0xe;
    const KS_CASTLE_MOVE : u16 = 4194;
    const QS_CASTLE_MOVE : u16 = 4131;
    const KS_CASTLE_PASS_SQUARES : [u16; 2] = [4, 5];
    const QS_CASTLE_PASS_SQUARES : [u16; 2] = [3, 4];
}