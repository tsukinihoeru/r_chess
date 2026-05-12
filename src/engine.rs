use crate::move_gen::BoardState;
use transposition::TranspositionTable;

const TRANSPOSITION_TABLE_SIZE : usize = 2;
pub struct Engine{
    pub board : BoardState, 
    pub transposition_table : TranspositionTable
}

impl Engine{
    pub fn reset_board(&mut self){
        self.board.parse_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1".to_string());
    }
}

impl Default for Engine{
    fn default() -> Self {
        Self { board: BoardState::default(), transposition_table: TranspositionTable::new(2)}
    }
}

pub mod search;
mod transposition;