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
    //tests::play_game("7K/8/k1P5/7p/8/8/8/8 w - -".to_string(), 20);
    //tests::test_position("8/k7/3p4/p2P1p2/P2P1P2/8/8/K7 w - -".to_string(), 25);
    //tests::test_perft();
    tests::test_against_human(true, "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1".to_string(), 10);
}
