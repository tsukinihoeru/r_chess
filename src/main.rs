#![allow(dead_code)]
mod move_gen;
mod engine;
mod tests;
use move_gen::BoardState;


fn test_perft_simple(){
    let mut bb : BoardState = BoardState::default();
    bb.parse_fen("r1b1kb1N/p3n1pp/1p2p3/BP2P3/3q2P1/3P4/P3K2P/3R3R b - - 0 22".to_string());
    bb.print_board();
    use std::time::Instant;
    let now = Instant::now();
    println!("{}", bb.perft(3));
    let elapsed = now.elapsed();
    println!("Elapsed: {:.2?}", elapsed);
    bb.print_board();
}

fn main() {
    tests::test_position("5bk1/2p2p2/pp5p/3B1N2/P5pP/1Pq2p2/3Q1P1R/4K3 b - - 0 1".to_string(), 7);
    //tests::test_perft();
}
