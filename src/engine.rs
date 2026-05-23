use crate::move_gen::BoardState;
use transposition::TranspositionTable;

const TRANSPOSITION_TABLE_SIZE : usize = 2;
const MAX_PLY : usize = 24;
pub struct Engine{
    pub board : BoardState, 
    transposition_table : TranspositionTable,
    killer_moves : [[u16; MAX_PLY]; 2],
    history_heuristics : [[[i32; 64]; 8]; 2] //indexed by [color][piece][to]
}

impl Engine{
    pub fn reset_board(&mut self){
        self.board.parse_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1".to_string());
        self.history_heuristics = [[[0; 64]; 8]; 2];
    }
}

impl Default for Engine{
    fn default() -> Self {
        Self { 
            board: BoardState::default(), 
            transposition_table: TranspositionTable::new(2), 
            killer_moves : [[0;MAX_PLY]; 2],
            history_heuristics : [[[0; 64]; 8]; 2]
        }
    }
}

pub mod search;
mod transposition;