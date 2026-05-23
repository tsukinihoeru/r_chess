use std::sync::LazyLock;

const MAX_DEPTH: usize = 32;
const MAX_MOVES: usize = 200;

pub static LMR_QUIET: LazyLock<[[i32; MAX_MOVES]; MAX_DEPTH]> = LazyLock::new(|| {
    let mut table = [[0; MAX_MOVES]; MAX_DEPTH];
    for d in 2.. MAX_DEPTH{
        for m in 2 .. MAX_MOVES{
            let r = 1.0 + (d as f64).ln() * (m as f64).ln() / 3.0;
            table[d][m] = r.round() as i32;
        }
    }
    table
});

pub static LMR_TACTICAL: LazyLock<[[i32; MAX_MOVES]; MAX_DEPTH]> = LazyLock::new(|| {
    let mut table = [[0; MAX_MOVES]; MAX_DEPTH];
    for d in 2.. MAX_DEPTH{
        for m in 2 .. MAX_MOVES{
            let r =(d as f64).ln() * (m as f64).ln() / 3.0;
            table[d][m] = r.round() as i32;
        }
    }
    table
});