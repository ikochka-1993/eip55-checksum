const RATE: usize = 136;

const ROUND_CONSTANTS: [u64; 24] = [
    0x0000000000000001,
    0x0000000000008082,
    0x800000000000808a,
    0x8000000080008000,
    0x000000000000808b,
    0x0000000080000001,
    0x8000000080008081,
    0x8000000000008009,
    0x000000000000008a,
    0x0000000000000088,
    0x0000000080008009,
    0x000000008000000a,
    0x000000008000808b,
    0x800000000000008b,
    0x8000000000008089,
    0x8000000000008003,
    0x8000000000008002,
    0x8000000000000080,
    0x000000000000800a,
    0x800000008000000a,
    0x8000000080008081,
    0x8000000000008080,
    0x0000000080000001,
    0x8000000080008008,
];

const ROTATION: [u32; 25] = [
    0, 1, 62, 28, 27,
    36, 44, 6, 55, 20,
    3, 10, 43, 25, 39,
    41, 45, 15, 21, 8,
    18, 2, 61, 56, 14,
];

pub fn keccak256(input: &[u8]) -> [u8; 32] {
    let mut state = [0u64; 25];
    let mut offset = 0;

    while offset + RATE <= input.len() {
        absorb(&mut state, &input[offset..offset + RATE]);
        keccak_f(&mut state);
        offset += RATE;
    }

    let mut final_block = [0u8; RATE];
    let remainder = &input[offset..];
    final_block[..remainder.len()].copy_from_slice(remainder);
    final_block[remainder.len()] ^= 0x01;
    final_block[RATE - 1] ^= 0x80;

    absorb(&mut state, &final_block);
    keccak_f(&mut state);

    let mut output = [0u8; 32];
    for i in 0..4 {
        output[i * 8..i * 8 + 8].copy_from_slice(&state[i].to_le_bytes());
    }
    output
}

fn absorb(state: &mut [u64; 25], block: &[u8]) {
    for (i, lane) in block.chunks_exact(8).enumerate() {
        let mut bytes = [0u8; 8];
        bytes.copy_from_slice(lane);
        state[i] ^= u64::from_le_bytes(bytes);
    }
}

fn keccak_f(state: &mut [u64; 25]) {
    for &round_constant in ROUND_CONSTANTS.iter() {
        let mut c = [0u64; 5];
        for x in 0..5 {
            c[x] = state[x] ^ state[x + 5] ^ state[x + 10] ^ state[x + 15] ^ state[x + 20];
        }

        for x in 0..5 {
            let d = c[(x + 4) % 5] ^ c[(x + 1) % 5].rotate_left(1);
            for y in 0..5 {
                state[x + 5 * y] ^= d;
            }
        }

        let mut b = [0u64; 25];
        for x in 0..5 {
            for y in 0..5 {
                let source = x + 5 * y;
                let target = y + 5 * ((2 * x + 3 * y) % 5);
                b[target] = state[source].rotate_left(ROTATION[source]);
            }
        }

        for y in 0..5 {
            for x in 0..5 {
                let index = x + 5 * y;
                state[index] = b[index] ^ ((!b[(x + 1) % 5 + 5 * y]) & b[(x + 2) % 5 + 5 * y]);
            }
        }

        state[0] ^= round_constant;
    }
}
