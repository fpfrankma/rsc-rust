//! ISAAC, Bob Jenkins' random number generator. Its output hides the opcodes after login.

#[derive(Debug, Clone)]
pub struct Isaac {
    results: [u32; 256],
    memory: [u32; 256],
    unused: usize,
    a: u32,
    b: u32,
    c: u32,
}

fn mix(s: &mut [u32; 8]) {
    const SHIFTS: [i32; 8] = [11, -2, 8, -16, 10, -4, 8, -9];
    for (i, shift) in SHIFTS.into_iter().enumerate() {
        let next = s[(i + 1) % 8];
        s[i] ^= if shift > 0 { next << shift } else { next >> -shift };
        s[(i + 3) % 8] = s[(i + 3) % 8].wrapping_add(s[i]);
        s[(i + 1) % 8] = next.wrapping_add(s[(i + 2) % 8]);
    }
}

impl Isaac {
    pub fn new(seed: [i32; 4]) -> Self {
        let mut results = [0; 256];
        for (slot, key) in results.iter_mut().zip(seed) {
            *slot = key as u32;
        }
        let mut isaac = Self { results, memory: [0; 256], unused: 0, a: 0, b: 0, c: 0 };
        let mut state = [0x9e37_79b9; 8];
        (0..4).for_each(|_| mix(&mut state));
        for from_seed in [true, false] {
            for block in 0..32 {
                let at = block * 8..block * 8 + 8;
                let source = if from_seed { &isaac.results } else { &isaac.memory };
                for (value, add) in state.iter_mut().zip(&source[at.clone()]) {
                    *value = value.wrapping_add(*add);
                }
                mix(&mut state);
                isaac.memory[at].copy_from_slice(&state);
            }
        }
        isaac.refill();
        isaac
    }

    fn refill(&mut self) {
        self.c = self.c.wrapping_add(1);
        self.b = self.b.wrapping_add(self.c);
        for i in 0..256 {
            let x = self.memory[i];
            self.a ^= match i % 4 {
                0 => self.a << 13,
                1 => self.a >> 6,
                2 => self.a << 2,
                _ => self.a >> 16,
            };
            self.a = self.a.wrapping_add(self.memory[(i + 128) % 256]);
            let y = self.memory[(x >> 2) as usize % 256].wrapping_add(self.a).wrapping_add(self.b);
            self.memory[i] = y;
            self.b = self.memory[(y >> 10) as usize % 256].wrapping_add(x);
            self.results[i] = self.b;
        }
        self.unused = 256;
    }

    pub fn next_key(&mut self) -> u32 {
        if self.unused == 0 {
            self.refill();
        }
        self.unused -= 1;
        self.results[self.unused]
    }
}
