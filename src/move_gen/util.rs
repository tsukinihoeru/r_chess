use crate::move_gen::*;

const SQ_TO_STR : [&'static str; 64] = [
    "a1", "b1", "c1", "d1", "e1", "f1", "g1", "h1",
    "a2", "b2", "c2", "d2", "e2", "f2", "g2", "h2",
    "a3", "b3", "c3", "d3", "e3", "f3", "g3", "h3",
    "a4", "b4", "c4", "d4", "e4", "f4", "g4", "h4",
    "a5", "b5", "c5", "d5", "e5", "f5", "g5", "h5",
    "a6", "b6", "c6", "d6", "e6", "f6", "g6", "h6",
    "a7", "b7", "c7", "d7", "e7", "f7", "g7", "h7",
    "a8", "b8", "c8", "d8", "e8", "f8", "g8", "h8",
];

impl BoardState{
    #[allow(dead_code)]
    pub fn perft(&mut self, depth : i32) -> u64{
        if depth == 0 {
            return 1;
        }
        let mut nodes : u64 = 0;
        let mut move_list : [u16; 200] = [0; 200];
        let num_moves = self.gen_moves(&mut move_list);
        for i in 0..num_moves {
            self.make_move(move_list[i]);
            if !self.check_invalid() {
                //BoardState::print_move(move_list[i]);
                //self.print_board();
                nodes += self.perft(depth - 1);
            }
            self.unmake_move(move_list[i]);
        }
        nodes
    }

    #[inline]
    pub fn pop_lsb(board : &mut u64) -> u16{
        let index = board.trailing_zeros() as u16;
        *board &= *board - 1;
        return index;
    }
    #[inline]
    pub fn hyp_quint(source : u16, mask : u64, occupied : u64) -> u64{
        let r : u64 = BoardState::OCCUPY_SQUARE[source as usize];
        let o = mask & occupied;
        ((o - r * 2) ^ ((o.reverse_bits() - r.reverse_bits() * 2).reverse_bits())) & mask
    }
    pub const OCCUPY_SQUARE: [u64; 64] = [
        0x1, 0x2, 0x4, 0x8,
        0x10, 0x20, 0x40, 0x80,
        0x100, 0x200, 0x400, 0x800,
        0x1000, 0x2000, 0x4000, 0x8000,
        0x10000, 0x20000, 0x40000, 0x80000,
        0x100000, 0x200000, 0x400000, 0x800000,
        0x1000000, 0x2000000, 0x4000000, 0x8000000,
        0x10000000, 0x20000000, 0x40000000, 0x80000000,
        0x100000000, 0x200000000, 0x400000000, 0x800000000,
        0x1000000000, 0x2000000000, 0x4000000000, 0x8000000000,
        0x10000000000, 0x20000000000, 0x40000000000, 0x80000000000,
        0x100000000000, 0x200000000000, 0x400000000000, 0x800000000000,
        0x1000000000000, 0x2000000000000, 0x4000000000000, 0x8000000000000,
        0x10000000000000, 0x20000000000000, 0x40000000000000, 0x80000000000000,
        0x100000000000000, 0x200000000000000, 0x400000000000000, 0x800000000000000,
        0x1000000000000000, 0x2000000000000000, 0x4000000000000000, 0x8000000000000000
    ];

    pub const WKS_CASTLING_RIGHTS : u32 = 0b10000000;
    pub const WQS_CASTLING_RIGHTS : u32 = 0b1000000;
    pub const BKS_CASTLING_RIGHTS : u32 = 0b100000; 
    pub const BQS_CASTLING_RIGHTS : u32 = 0b10000;

    pub fn parse_fen(&mut self, fen: String){
        self.clear_board();
        let parts: Vec<&str> = fen.split_whitespace().collect();
        let mut rank : Square = 7;
        let mut file : Square = 0;
        for ch in parts[0].chars(){
            match ch {
                '/' => {
                    rank -= 1;
                    file = 0;
                }
                ch if ch.is_ascii_digit() =>
                    file += ch.to_digit(10).unwrap() as Square,
                'p' => {
                    self.add_piece(PAWN as Piece * 2 + BLACK as Piece, rank * 8 + file);
                    file += 1;
                }
                'n' => {
                    self.add_piece(KNIGHT as Piece * 2 + BLACK as Piece, rank * 8 + file);
                    file += 1;
                }
                'b' => {
                    self.add_piece(BISHOP as Piece * 2 + BLACK as Piece, rank * 8 + file);
                    file += 1;
                }
                'r' => {
                    self.add_piece(ROOK as Piece * 2 + BLACK as Piece, rank * 8 + file);
                    file += 1;
                }
                'q' => {
                    self.add_piece(QUEEN as Piece * 2 + BLACK as Piece, rank * 8 + file);
                    file += 1;
                }
                'k' => {
                    self.add_piece(KING as Piece * 2 + BLACK as Piece, rank * 8 + file);
                    file += 1;
                }
                'P' => {
                    self.add_piece(PAWN as Piece * 2 + WHITE as Piece, rank * 8 + file);
                    file += 1;
                }
                'N' => {
                    self.add_piece(KNIGHT as Piece * 2 + WHITE as Piece, rank * 8 + file);
                    file += 1;
                }
                'B' => {
                    self.add_piece(BISHOP as Piece * 2 + WHITE as Piece, rank * 8 + file);
                    file += 1;
                }
                'R' => {
                    self.add_piece(ROOK as Piece * 2 + WHITE as Piece, rank * 8 + file);
                    file += 1;
                }
                'Q' => {
                    self.add_piece(QUEEN as Piece * 2 + WHITE as Piece, rank * 8 + file);
                    file += 1;
                }
                'K' => {
                    self.add_piece(KING as Piece * 2 + WHITE as Piece, rank * 8 + file);
                    file += 1;
                }
                _ => {}
            }
        }
        match parts[1].chars().next().unwrap() {
            'w' => self.side_to_move = false,
            'b' => self.side_to_move = true,
            _ => {}
        }
        let mut castling_rights = 0u32;
        for ch in parts[2].chars(){
            match ch {
                'K' => castling_rights |= BoardState::WKS_CASTLING_RIGHTS,
                'Q' => castling_rights |= BoardState::WQS_CASTLING_RIGHTS,
                'k' => castling_rights |= BoardState::BKS_CASTLING_RIGHTS,
                'q' => castling_rights |= BoardState::BQS_CASTLING_RIGHTS,
                _ => {}
            }
        }
        self.history[self.ply] = castling_rights;
    }
    #[allow(dead_code)]
    pub fn get_zobrist_hash(&self) -> u64{
        self.zobrist_hash
    }
    #[allow(dead_code)]
    fn print_u64(board : u64){
        for rank in (0u64..8).rev() {
            for file in 0..8 {
                let square = rank * 8 + file;
                // Shift the bit to the LSB and mask it
                let bit = (board >> square) & 1;
                print!("{} ", bit);
            }
            println!();
        }
    }

    #[allow(dead_code)]
    fn get_piece_ascii(piece : Piece) -> String{
        match piece {
            4 => "♙".to_string(),
            5 => "♟".to_string(),
            6 => "♘".to_string(),
            7 => "♞".to_string(),
            8 => "♗".to_string(),
            9 => "♝".to_string(),
            10 => "♖".to_string(),
            11 => "♜".to_string(),
            12 => "♕".to_string(),
            13 => "♛".to_string(),
            14 => "♔".to_string(),
            15 => "♚".to_string(),
            _ => piece.to_string()
        }
    }

    #[allow(dead_code)]
    pub fn print_board(&self){
        /* 
        for board in self.bitboards {
            BoardState::print_u64(board);
            println!();
        }*/
        for _i in 0..8{
            for _j in 0..8{
                print!("{} ", BoardState::get_piece_ascii(self.mailbox[(7 - _i) * 8 + _j]));
            }println!();
        }println!("Eval: {}", self.eval);
    }
    pub fn print_move(mov : u16){
        let source = mov >> 10;
        let dest = (mov >> 4) & 0b111111;
        let flag = mov & 0b1111;
        print!("{}{}{}\n", SQ_TO_STR[source as usize], SQ_TO_STR[dest as usize], flag);
    }

    #[allow(dead_code)]
    pub fn is_checkmate(&mut self) -> bool{
        let mut move_list : [u16; 200] = [0; 200];
        let num_moves = self.gen_moves(&mut move_list);
        for i in 0..num_moves{
            self.make_move(move_list[i]);
            if !self.check_invalid(){
                self.unmake_move(move_list[i]);
                return false;
            }self.unmake_move(move_list[i]);
        }return true;
}
    
}