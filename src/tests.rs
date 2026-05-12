#![allow(dead_code)]
use crate::{engine::Engine, move_gen::BoardState};
use std::fs::File;
use std::io::{self, BufRead};
use std::time::{Duration, Instant};

pub fn play_game(depth : i32){
    let mut eng = Engine::default();
    eng.reset_board();
    while !eng.board.is_checkmate() {
        let best_move = eng.iterative_deepening(depth);
        BoardState::print_move(best_move);
        eng.board.make_move(best_move);
        eng.board.print_board();
    }
}

pub fn test_position(fen : String, depth : i32){
    let mut eng = Engine::default();
    eng.board.parse_fen(fen);
    let best_move = eng.iterative_deepening(depth);
    
    println!("\n\nbest move: ");
    BoardState::print_move(best_move);
}

pub fn test_perft() {
    let file = File::open("perft_tests.txt").expect("Failed to open input.txt");
    let reader = io::BufReader::new(file);
    let mut board = BoardState::default();

    let mut total_nodes: u64 = 0;
    let mut total_time = Duration::ZERO;

    for l in reader.lines(){
        let line = l.unwrap();
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        // Split the FEN from the depth data
        let parts: Vec<&str> = line.split(';').collect();
        let fen = parts[0].trim();
        
        // Initialize board and parse FEN
        board.parse_fen(fen.to_string());
        let zhash = board.get_zobrist_hash();
        println!("Testing FEN: {}", fen);
        println!("Zobrist {}", zhash);
        // Iterate through each depth test: "D1 20", "D2 400", etc.
        for i in 1..parts.len() {
            let test_data = parts[i].trim(); // e.g., "D1 20"
            let sub_parts: Vec<&str> = test_data.split_whitespace().collect();
            
            if sub_parts.len() != 2 { continue; }

            // Extract depth (remove the 'D') and the expected node count
            let depth: i32 = sub_parts[0][1..].parse().expect("Invalid depth format");
            let expected_nodes: u64 = sub_parts[1].parse().expect("Invalid node count");
            // Execute Perft
            let start_eval = board.simple_eval();
            let start = Instant::now();
            let actual_nodes = board.perft(depth);
            let elapsed = start.elapsed();
            let end_eval = board.simple_eval();
            let end_zhash = board.get_zobrist_hash();
            total_time += elapsed;
            total_nodes += actual_nodes;
            
            assert_eq!(
                actual_nodes, 
                expected_nodes, 
                "\nFailed at line {}\nDepth: {}\nExpected: {}\nActual: {}\n", 
                fen, depth, expected_nodes, actual_nodes
            );

            assert_eq!(
                start_eval, 
                end_eval, 
                "\nFailed at line {}\nDepth: {}\nExpected: {}\nActual: {}\n", 
                fen, depth, start_eval, end_eval
            );

            assert_eq!(
                zhash, 
                end_zhash, 
                "\nFailed at line {}\nDepth: {}\nExpected: {}\nActual: {}\n", 
                fen, depth, zhash, end_zhash
            );
            println!("  - Depth {}... passed", depth);
        }
    }
    let seconds = total_time.as_secs_f64();
    let nps = total_nodes as f64 / seconds;

    println!();
    println!("=== Perft performance summary ===");
    println!("Total nodes: {}", total_nodes);
    println!("Total time: {:.3} s", seconds);
    println!("Average NPS: {:.0}", nps);

}