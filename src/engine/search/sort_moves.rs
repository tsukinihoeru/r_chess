use crate::engine::*;
const MVV_LVA : [i32;64] = [
    0, 0, 0, 0, 0, 0, 0, 0, //Padding
    0, 0, 0, 0, 0, 0, 0, 0, //Padding
    0, 0, 15, 14, 13, 12, 11, 10, // Victim P, attacker NULL NULL P B N R Q K
    0, 0, 25, 24, 23, 22, 21, 20, // Victim N, attacker NULL NULL P B N R Q K
    0, 0, 35, 34, 33, 32, 31, 10, // Victim B, attacker NULL NULL P B N R Q K
    0, 0, 45, 44, 43, 42, 41, 40, // Victim R, attacker NULL NULL P B N R Q K
    0, 0, 55, 54, 53, 52, 51, 50, // Victim Q, attacker NULL NULL P B N R Q K
    0, 0, 0, 0, 0, 0, 0, 0
];

impl Engine {
    //Input: move_list is a slice of moves that still need to be sorted
    //If tt move is in the move_list, it gets sorted first, otherwise sort normally
    pub fn sort_moves(&self, move_list: &mut [u16], tt_move : u16) -> u16{
        let mut best_move_ind = 0usize;
        let mut best_move_score = self.get_move_score(move_list[0]);

        for i in 0..move_list.len(){
            if move_list[i] == tt_move{
                best_move_ind = i;
                break;
            }
            let move_score = self.get_move_score(move_list[i]);
            if move_score > best_move_score{
                best_move_ind = i;
                best_move_score = move_score;
            }

        }
        //swap the best move to the front and return it
        let best_move = move_list[best_move_ind];
        move_list[best_move_ind] = move_list[0];
        move_list[0] = best_move;
        return move_list[0];
    }

    #[inline]
    pub fn get_move_score(&self, m : u16) -> i32{
        let source = (m >> 10) & 0x3f;
        let dest = (m >> 4) & 0x3f;
        if m & 0x04 != 0{
            let lookup_index = ((self.board.mailbox[source as usize] >> 1) + 8 * (self.board.mailbox[dest as usize] >> 1)) as usize;
            return MVV_LVA[lookup_index];
        }return 0;
    }
}