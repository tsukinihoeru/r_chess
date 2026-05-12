pub const EXACT_FLAG : u8 = 1;
pub const ALPHA_FLAG : u8 = 2;
pub const BETA_FLAG : u8 = 3;

/*
 Entry of the transposition table. Stores relevant search information.
 Undecided on what replacement strategy to use.
 */
#[derive(Clone, Copy)]
struct TableEntry {
    zobrist_hash : u64,
    evaluation : i32,
    depth : u8,
    flag : u8,
    best_move : u16
}

impl TableEntry{
    fn new(zobrist_hash : u64, evaluation : i32, depth : u8, flag : u8, best_move : u16) -> Self{
        Self { zobrist_hash, evaluation, depth, flag, best_move }
    }
    fn empty() -> Self{
        Self { zobrist_hash: 0, evaluation: 0, depth: 0, flag: 0, best_move: 0 }
    }
}

pub struct TranspositionTable {
    table : Vec<TableEntry>,
    mask : usize
}

impl TranspositionTable{
    pub fn new(size_in_mb : usize) -> Self{
        let entry_size = std::mem::size_of::<TableEntry>();
        let total_bytes = size_in_mb * 1024 * 1024;
        let max_entries = total_bytes / entry_size;
        assert!(max_entries.is_power_of_two());

        Self { table: vec![TableEntry::empty(); max_entries], mask: max_entries - 1 }
    }

    //returns evaluation if valid, stores tt move even if evaluation is invalid
    pub fn probe(&self, z_hash : u64, depth : u8, alpha : i32, beta : i32, tt_move : &mut u16) -> Option<i32> {
        let index = z_hash as usize & self.mask;
        let entry = self.table[index];
        if entry.zobrist_hash == z_hash {
            *tt_move = entry.best_move;
            if depth > entry.depth{
                None
            }
            else if entry.flag == EXACT_FLAG{
                Some(entry.evaluation)
            }else if entry.flag == ALPHA_FLAG && entry.evaluation <= alpha {
                Some(entry.evaluation)
            }else if entry.flag == BETA_FLAG && entry.evaluation >= beta {
                Some(entry.evaluation)
            }else{
                None
            }
        }else{
            None
        }
    }

    //store search info into tt, prioritizing recent entries
    pub fn save(&mut self, z_hash : u64, eval : i32, depth : u8, flag : u8, best_move : u16){
        self.table[z_hash as usize & self.mask] = TableEntry::new(z_hash, eval, depth, flag, best_move);
    }
}

