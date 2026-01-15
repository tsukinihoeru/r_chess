use super::Side;

pub struct Black{}

impl Black{
    const ANTI_H_FILE_MASK : u64 = 0x7F7F7F7F7F7F7F7F;
    const ANTI_A_FILE_MASK : u64 = 0xFEFEFEFEFEFEFEFE;
    
}

impl Side for Black{
    const US : usize = 1;
    const THEM : usize = 0;
    const DOUBLE_PUSH_MASK : u64 = 0x000000ff00000000;
    
    #[inline]
    fn shift_right(pawn_board : u64) -> u64 {
        (pawn_board >> 9) & Black::ANTI_H_FILE_MASK
    }
    #[inline]
    fn shift_left(pawn_board : u64) -> u64 {
        (pawn_board >> 7) & Black::ANTI_A_FILE_MASK
    }
    #[inline]
    fn shift_up(pawn_board : u64) -> u64 {
        pawn_board >> 8
    }
    #[inline]
    fn undo_left_capture(square : u16) -> u16 {
        square + 7
    }
    #[inline]
    fn undo_right_capture(square : u16) -> u16 {
        square + 9
    }
    #[inline]
    fn undo_one_up(square : u16) -> u16 {
        square + 8
    }
    #[inline]
    fn undo_two_up(square : u16) -> u16 {
        square + 16
    }
    const PROMO_RANK_MASK : u64 = 0x00000000000000ff;
}