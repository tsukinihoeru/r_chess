use crate::engine::*;
use sort_util::*;

const INF : i32 = 9999999;
const CHECKMATE_SCORE : i32 = 99999;
const CONTEMPT : i32 = 0;
const HISTORY_SCALE : i32 = 4;

impl Engine{
    pub fn iterative_deepening(&mut self, depth : i32) -> u16{
        self.init_killers();
        self.age_heuristics();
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
        let mut legal_moves = 0;

        let mut best_move = move_list[0];
        let mut best_score = -INF;

        let mut tt_flag = transposition::ALPHA_FLAG;
        let mut tt_move = 0;
        self.transposition_table.probe(self.board.get_zobrist_hash(), depth as u8, alpha, beta, &mut tt_move);

        for i in 0..num_moves{
            self.sort_moves(&mut move_list[i..num_moves], tt_move, 0);
            self.board.make_move(move_list[i]);

            //illegal move -> ignore
            if self.board.check_invalid() {
                self.board.unmake_move(move_list[i]);
                continue;
            }

            legal_moves += 1;
            let mut move_score;

            //first move is the PV move
            if legal_moves == 1{
                move_score = -self.search::<true>(-beta, -alpha, depth - 1, 1)
            }
            else{
                //Late Move Reduction, search the later moves less, trusting our move sorting
                let mut reduction = 0;
                if depth > 3 && legal_moves > 3{
                    reduction = if move_list[i] & 0b1100 == 0 {
                        LMR_QUIET[depth as usize][legal_moves]
                    }else{
                        LMR_TACTICAL[depth as usize][legal_moves]
                    };
                }
                move_score = -self.search::<false>(-alpha - 1, -alpha, depth - 1 - reduction, 1);
                if move_score > alpha && reduction > 0 {
                    move_score = -self.search::<false>(-alpha - 1, -alpha, depth - 1, 1);
                }
                if move_score > alpha{
                   move_score = -self.search::<true>(-beta, -alpha, depth - 1, 1);
                }
            }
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

    fn search<const IS_PV: bool> (&mut self, mut alpha : i32, beta: i32, depth : i32, ply : usize) -> i32{
        if depth == 0{
            return self.quiesce(alpha, beta);
        }
        
        let mut move_list : [u16; 200] = [0; 200];
        let num_moves = self.board.gen_moves(&mut move_list);
        let mut legal_moves = 0;
        let mut best_score = -INF;
        let mut best_move = move_list[0];

        //track and penalize the unimpressive quiet moves for history heuristic
        let mut bad_quiet_move : [bool; 200] = [false; 200];

        let mut tt_flag = transposition::ALPHA_FLAG;
        let mut tt_move: u16 = 0;
        let tt_score = self.transposition_table.probe(self.board.get_zobrist_hash(), depth as u8, alpha, beta, &mut tt_move);
        match tt_score{
            Some(score) => return score,
            None => ()
        }
        
        /* 
        //Null Move Reduction, TODO: Implement material counter to disable during endgames
        if !IS_PV && depth > 3 && self.board.simple_eval() >= beta && !self.board.position_in_check(){
            let reduction = if depth > 6 {3} else{2};
            self.board.make_null_move();
            let r_score = -self.search::<false>(-beta, -alpha, depth - 1 - reduction, ply + 1);
            self.board.unmake_null_move();
            if r_score >= beta {
                return beta;
            }
        }*/
        
        for i in 0..num_moves{
            self.sort_moves(&mut move_list[i..num_moves], tt_move, ply);
            self.board.make_move(move_list[i]);

            //illegal move -> ignore
            if self.board.check_invalid() {
                self.board.unmake_move(move_list[i]);
                continue;
            }

            legal_moves += 1;
            let mut move_score;

            //PVS
            if legal_moves == 1{
                move_score = -self.search::<IS_PV>(-beta, -alpha, depth - 1, ply + 1);
            }
            else{
                //Late move reduction
                let mut reduction = 0;
                if !IS_PV && depth > 3 && legal_moves > 3 && self.not_in_killers(move_list[i], ply){
                    reduction = if move_list[i] & 0b1100 == 0 {
                        LMR_QUIET[depth as usize][legal_moves]
                    }else{
                        LMR_TACTICAL[depth as usize][legal_moves]
                    };
                }
                move_score = -self.search::<false>(-alpha - 1, -alpha, depth - 1 - reduction, ply + 1);
                if move_score > alpha && reduction > 0 {
                    move_score = -self.search::<false>(-alpha - 1, -alpha, depth - 1, ply + 1);
                }
                if move_score > alpha && IS_PV{
                   move_score = -self.search::<true>(-beta, -alpha, depth - 1, ply + 1);
                }
                if move_score <= alpha && move_list[i] & 0b1100 == 0{
                    bad_quiet_move[i] = true;
                }
            };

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
                //any quiet move causing a beta cutoff is a killer move
                //add a history bonus to this move, punish all previous bad quiet moves
                if move_list[i] & 0x04 == 0 {
                    self.add_killer_move(move_list[i], ply);
                    self.update_heuristic(move_list[i], depth * depth * HISTORY_SCALE);
                    let penalty = 50 - 100 * depth;
                    for j in 0..i {
                        if bad_quiet_move[j] {
                            self.update_heuristic(move_list[j], penalty);
                        }
                    }
                }
                self.transposition_table.save(self.board.get_zobrist_hash(), best_score, depth as u8, transposition::BETA_FLAG, move_list[i]);
                return best_score;
            }
        }
        if legal_moves == 0 {
            if self.board.position_in_check(){
                return -CHECKMATE_SCORE + ply as i32;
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
            self.sort_moves(&mut move_list[i..num_moves], 0, 0);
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
mod sort_util;