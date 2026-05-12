pub struct ZobristKeys {
    pub piece_hash: [[u64; 64]; 16],
    pub castling_hash: [u64; 16],
    pub color_hash: u64,
    pub en_passant_hash: [u64; 40],
}

struct Prng {
    s : u64
}

impl Prng {
    const fn new(seed: u64) -> Self {
        Self { s: seed }
    }

    const fn next_seed(&mut self) -> u64 {
        self.s ^= self.s >> 12;
        self.s ^= self.s << 25;
        self.s ^= self.s >> 27;
        self.s.wrapping_mul(2685821657736338717)
    }
}

const fn init_zobrist_keys() -> ZobristKeys{
    let mut piece_hash = [[0u64; 64]; 16];
    let mut castling_hash = [0u64; 16];
    let mut en_passant_hash = [0u64; 40];

    let mut s = Prng::new(1070372);

    let mut piece : usize = 4;
    while piece < 16{
        let mut square : usize = 0;
        while square < 64{
            piece_hash[piece][square] = s.next_seed();
            square += 1;
        }
        piece += 1;
    }

    let mut ind = 0;
    while ind < 16{
        castling_hash[ind] = s.next_seed();
        ind += 1;
    }

    let color_hash = s.next_seed();

    ind = 0;
    while ind < 40{
        en_passant_hash[ind] = s.next_seed();
        ind += 1;
    }
    ZobristKeys { piece_hash, castling_hash, color_hash, en_passant_hash }
}

pub const Z_HASH : ZobristKeys = init_zobrist_keys();