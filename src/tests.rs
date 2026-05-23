#![allow(dead_code)]
use crate::{engine::Engine, move_gen::BoardState};
use std::fs::File;
use std::io::{self, BufRead, Write};
use std::time::{Duration, Instant};

pub fn play_game(fen : String, depth : i32){
    let mut eng = Engine::default();
    eng.board.parse_fen(fen);
    for i in 0..10{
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

fn encode_move(s: &str) -> Option<u16> {
    let bytes = s.as_bytes();
    
    // A valid move string must be at least 5 characters (e.g., "e8g82") 
    // and at most 6 characters (e.g., "e8g815" if the flag is > 9).
    if bytes.len() < 5 || bytes.len() > 6 {
        return None;
    }

    // Helper function to convert ascii characters like 'e' and '8' into a 0-63 index
    let parse_square = |file: u8, rank: u8| -> Option<u16> {
        if (b'a'..=b'h').contains(&file) && (b'1'..=b'8').contains(&rank) {
            let f = (file - b'a') as u16;
            let r = (rank - b'1') as u16;
            Some(r * 8 + f)
        } else {
            None
        }
    };

    // Extract source and destination indices
    let source = parse_square(bytes[0], bytes[1])?;
    let dest = parse_square(bytes[2], bytes[3])?;
    
    // Parse the rest of the string into a number for the flag
    let flag = s[4..].parse::<u16>().ok()?;
    
    // Ensure the flag doesn't overflow its 4-bit allocation
    if flag > 15 {
        return None;
    }

    // Pack the bits back together using bitwise OR
    let mov = (source << 10) | (dest << 4) | flag;
    
    Some(mov)
}

pub fn test_against_human(human_first_to_play: bool, position_fen: String, depth: i32) {
    let mut eng = Engine::default();
    eng.board.parse_fen(position_fen);
    
    // Track whose turn it is
    let mut human_turn = human_first_to_play;

    // Loop until checkmate
    while !eng.board.is_checkmate() {
        eng.board.print_board();
        
        if human_turn {
            // --- HUMAN TURN ---
            print!("Enter your move (e.g., e8g82): ");
            io::stdout().flush().unwrap();

            let mut m = String::new();
            io::stdin().read_line(&mut m).expect("Failed to read line");
            
            // Trim the newline character(s) from the end of the input
            let input_str = m.trim();
            
            // Parse the string into your u16 representation
            match encode_move(input_str) {
                Some(human_move) => {
                    // TODO: You may want to add a check here to ensure 'human_move' 
                    // is actually present in eng.board.generate_legal_moves()
                    eng.board.make_move(human_move);
                },
                None => {
                    println!("Invalid move format! Please try again.");
                    continue; // Skip turn toggling so the human gets another try
                }
            }
        } else {
            // --- ENGINE TURN ---
            println!("Engine is thinking...");
            let best_move = eng.iterative_deepening(depth);
            
            print!("Engine plays: ");
            BoardState::print_move(best_move); // Or whatever struct owns print_move
            
            eng.board.make_move(best_move);
        }
        
        // Toggle the turn for the next iteration
        human_turn = !human_turn;
    }
    
    // Game over state
    eng.board.print_board();
    println!("Checkmate! Game over.");
}