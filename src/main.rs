mod move_gen;
use move_gen::BoardState;

fn main() {
    println!("Hello, world!");
    let mut bb : BoardState = BoardState::default();
    bb.parse_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR".to_string());
    println!("{}", bb.perft(6));
}
