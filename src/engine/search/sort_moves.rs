use crate::engine::*;
const MVV_LVA : [i32;64] = [
    0, 0, 0, 0, 0, 0, 0, 0, //Padding
    0, 0, 0, 0, 0, 0, 0, 0, //Padding
    0, 0, 15, 14, 13, 12, 11, 10, // Victim P, attacker NULL NULL P B N R Q K
    0, 0, 25, 24, 23, 22, 21, 20, // Victim N, attacker NULL NULL P B N R Q K
    0, 0, 35, 34, 33, 32, 31, 30, // Victim B, attacker NULL NULL P B N R Q K
    0, 0, 45, 44, 43, 42, 41, 40, // Victim R, attacker NULL NULL P B N R Q K
    0, 0, 55, 54, 53, 52, 51, 50, // Victim Q, attacker NULL NULL P B N R Q K
    0, 0, 0, 0, 0, 0, 0, 0
];

const MAX_HISTORY : i32 = 16384;
const KILLER_SCORE : i32 = 500;

impl Engine {
    //Input: move_list is a slice of moves that still need to be sorted
    //If tt move is in the move_list, it gets sorted first, otherwise sort normally
    pub fn sort_moves(&self, move_list: &mut [u16], tt_move : u16, ply : usize){
        let mut best_move_ind = 0usize;
        let mut best_move_score = self.get_move_score(move_list[0], ply);

        for i in 0..move_list.len(){
            if move_list[i] == tt_move{
                best_move_ind = i;
                break;
            }
            let move_score = self.get_move_score(move_list[i], ply);
            if move_score > best_move_score{
                best_move_ind = i;
                best_move_score = move_score;
            }
        }
        //swap the best move to the front and return it
        let best_move = move_list[best_move_ind];
        move_list[best_move_ind] = move_list[0];
        move_list[0] = best_move;
    }

    #[inline]
    pub fn get_move_score(&self, m : u16, ply : usize) -> i32{
        let source = (m >> 10) & 0x3f;
        let dest = (m >> 4) & 0x3f;
        if m & 0b1000!= 0{
            let lookup_index = ((self.board.mailbox[source as usize] >> 1) + 8 * (self.board.mailbox[dest as usize] >> 1)) as usize;
            return MVV_LVA[lookup_index] + KILLER_SCORE + MAX_HISTORY;
        }
        if m == self.killer_moves[0][ply] || m == self.killer_moves[1][ply] {
            return KILLER_SCORE + MAX_HISTORY;
        }
        let piece = self.board.mailbox[source as usize] as usize;
        return self.history_heuristics[piece & 1][piece >> 1][dest as usize];
    }

    #[inline]
    pub fn add_killer_move(&mut self, killer_move : u16, ply : usize){
        if killer_move != self.killer_moves[0][ply]{
            self.killer_moves[1][ply] = self.killer_moves[0][ply];
            self.killer_moves[0][ply] = killer_move;
        }
    }

    #[inline]
    pub fn not_in_killers(&self, m : u16, ply : usize) -> bool{
        m != self.killer_moves[0][ply] && m != self.killer_moves[1][ply]
    }

    //wipe the killer table at the start of every search
    pub fn init_killers(&mut self){
        self.killer_moves = [[0;MAX_PLY]; 2];
    }

    pub fn age_heuristics(&mut self){
        for i in 0..2usize{
            for j in 0..6usize{
                for k in 0..64usize{
                    self.history_heuristics[i][j][k] >>= 2;
                }
            }
        }
    }

    #[inline]
    pub fn update_heuristic(&mut self, m : u16, bonus : i32){
        let source = (m >> 10) & 0x3f;
        let dest = (m >> 4) & 0x3f;
        let piece = self.board.mailbox[source as usize] as usize;
        let clamped_bonus = bonus.clamp(-MAX_HISTORY, MAX_HISTORY);
        let hist_entry = &mut self.history_heuristics[piece & 1][piece >> 1][dest as usize];

        *hist_entry += clamped_bonus - (*hist_entry * clamped_bonus.abs()) / MAX_HISTORY;
    }

}