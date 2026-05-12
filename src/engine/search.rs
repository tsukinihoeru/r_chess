use crate::engine::*;

const INF : i32 = 9999999;
const CHECKMATE_SCORE : i32 = 99999;
const CONTEMPT : i32 = 0;

impl Engine{
    pub fn iterative_deepening(&mut self, depth : i32) -> u16{
        for d in 1..depth{
            println!("\n\n++++++++++++++++++ SEARCHING AT DEPTH {} ++++++++++++++++++", d);
            self.root_search(-INF, INF, d);
        }
        println!("\n\n++++++++++++++++++ SEARCHING AT DEPTH {} ++++++++++++++++++", depth);
        return self.root_search(-INF, INF, depth);
    }

    fn root_search(&mut self, mut alpha : i32, beta : i32, depth : i32) -> u16 {
        let mut move_list : [u16; 200] = [0; 200];
        let num_moves = self.board.gen_moves(&mut move_list);

        let mut best_move = move_list[0];
        let mut best_score = -INF;

        let mut tt_flag = transposition::ALPHA_FLAG;
        let mut tt_move = 0;
        self.transposition_table.probe(self.board.get_zobrist_hash(), depth as u8, alpha, beta, &mut tt_move);

        for i in 0..num_moves{
            self.sort_moves(&mut move_list[i..num_moves], tt_move);
            self.board.make_move(move_list[i]);

            //illegal move -> ignore
            if self.board.check_invalid() {
                self.board.unmake_move(move_list[i]);
                continue;
            }

            let move_score = -self.search(-beta, -alpha, depth - 1, 0);
            self.board.unmake_move(move_list[i]);
            if move_score > best_score {
                best_score = move_score;
                best_move = move_list[i];
                if move_score > alpha{
                    alpha = move_score;
                    tt_flag = transposition::EXACT_FLAG;
                }
            }
            print!("move score: {}, move: ", move_score);
            BoardState::print_move(move_list[i]);
        }
        print!("best move score: {}, move: ", best_score);
        BoardState::print_move(best_move);
        self.transposition_table.save(self.board.get_zobrist_hash(), best_score, depth as u8, tt_flag, best_move);
        return best_move;
    }

    fn search(&mut self, mut alpha : i32, beta: i32, depth : i32, ply : i32) -> i32{
        if depth == 0{
            return self.quiesce(alpha, beta);
        }
        
        let mut move_list : [u16; 200] = [0; 200];
        let num_moves = self.board.gen_moves(&mut move_list);
        let mut legal_moves = 0;
        let mut best_score = -INF;
        let mut best_move = move_list[0];

        let mut tt_flag = transposition::ALPHA_FLAG;
        let mut tt_move: u16 = 0;
        let tt_score = self.transposition_table.probe(self.board.get_zobrist_hash(), depth as u8, alpha, beta, &mut tt_move);
        match tt_score{
            Some(score) => return score,
            None => ()
        }
        
        for i in 0..num_moves{
            self.sort_moves(&mut move_list[i..num_moves], tt_move);
            self.board.make_move(move_list[i]);

            //illegal move -> ignore
            if self.board.check_invalid() {
                self.board.unmake_move(move_list[i]);
                continue;
            }

            legal_moves += 1;
            let move_score = -self.search(-beta, -alpha, depth - 1, ply + 1);
            self.board.unmake_move(move_list[i]);

            if move_score > best_score {
                best_score = move_score;
                best_move = move_list[i];
                
                if move_score > alpha{
                    alpha = move_score;
                    tt_flag = transposition::EXACT_FLAG;
                }
            }
            if move_score >= beta {
                self.transposition_table.save(self.board.get_zobrist_hash(), best_score, depth as u8, transposition::BETA_FLAG, move_list[i]);
                return best_score;
            }
        }
        if legal_moves == 0 {
            if self.board.position_in_check(){
                return -CHECKMATE_SCORE + ply;
            }
            else{
                return CONTEMPT;
            }
        }

        self.transposition_table.save(self.board.get_zobrist_hash(), best_score, depth as u8, tt_flag, best_move);
        return best_score;
    }

    fn quiesce(&mut self, mut alpha : i32, beta : i32) -> i32{
        let mut best_score = self.board.simple_eval();
        if best_score >= beta {
            return best_score;
        }
        if best_score > alpha {
            alpha = best_score;
        }
        let mut move_list : [u16; 100] = [0; 100];
        let num_moves = self.board.gen_captures(&mut move_list);
        for i in 0..num_moves{
            self.sort_moves(&mut move_list[i..num_moves], 0);
            self.board.make_move(move_list[i]);

            //illegal move -> ignore
            if self.board.check_invalid() {
                self.board.unmake_move(move_list[i]);
                continue;
            }

            let move_score = -self.quiesce(-beta, -alpha);
            self.board.unmake_move(move_list[i]);
            if move_score >= beta {
                return move_score;
            }
            if move_score > best_score {
                best_score = move_score;
            }
            if move_score > alpha {
                alpha = move_score;
            }
        }
        return best_score;
    }
}

mod sort_moves;