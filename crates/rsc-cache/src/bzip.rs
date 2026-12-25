//! Bzip2 decoder for Jagex's variant: no "BZh1" file header, always 100k blocks.

use crate::{CacheError, Result};

const BLOCK_SIZE: usize = 100_000;
const GROUP_SIZE: usize = 50;
const MAX_SELECTORS: usize = 18_002;
const MAX_CODE_LEN: usize = 20;
/// First byte of the end-of-stream marker. Blocks start with 0x31.
const END_OF_STREAM: u32 = 0x17;

struct Bits<'a> {
    input: &'a [u8],
    pos: usize,
    buf: u64,
    live: u32,
}

impl Bits<'_> {
    fn take(&mut self, n: u32) -> Result<u32> {
        while self.live < n {
            let byte = *self.input.get(self.pos).ok_or(CacheError::Truncated("bzip stream"))?;
            self.pos += 1;
            self.buf = self.buf << 8 | u64::from(byte);
            self.live += 8;
        }
        self.live -= n;
        Ok((self.buf >> self.live) as u32 & ((1u32 << n) - 1))
    }

    fn bit(&mut self) -> Result<bool> {
        Ok(self.take(1)? == 1)
    }
}

/// Canonical Huffman table for one coding group.
struct Table {
    min_len: usize,
    limit: [i32; MAX_CODE_LEN + 1],
    base: [i32; MAX_CODE_LEN + 1],
    symbols: Vec<u16>,
}

impl Table {
    fn new(lengths: &[u8]) -> Self {
        let mut symbols = Vec::with_capacity(lengths.len());
        let mut limit = [-1; MAX_CODE_LEN + 1];
        let mut base = [0; MAX_CODE_LEN + 1];
        let mut code = 0i32;
        for len in 1..=MAX_CODE_LEN {
            let first = symbols.len() as i32;
            symbols.extend((0..lengths.len()).filter(|&s| lengths[s] as usize == len).map(|s| s as u16));
            let count = symbols.len() as i32 - first;
            base[len] = code - first;
            limit[len] = code + count - 1;
            code = (code + count) << 1;
        }
        let min_len = lengths.iter().copied().min().unwrap_or(1) as usize;
        Self { min_len, limit, base, symbols }
    }

    fn read(&self, bits: &mut Bits) -> Result<usize> {
        let mut len = self.min_len;
        let mut code = bits.take(len as u32)? as i32;
        while code > self.limit[len] {
            len += 1;
            if len > MAX_CODE_LEN {
                return Err(CacheError::Corrupt("bzip code"));
            }
            code = code << 1 | bits.take(1)? as i32;
        }
        let symbol = self.symbols.get((code - self.base[len]) as usize);
        symbol.map(|&s| s as usize).ok_or(CacheError::Corrupt("bzip symbol"))
    }
}

/// Unpacks `input` into exactly `size` bytes.
pub fn decompress(input: &[u8], size: usize) -> Result<Vec<u8>> {
    let mut bits = Bits { input, pos: 0, buf: 0, live: 0 };
    let mut out = Vec::with_capacity(size);
    while out.len() < size {
        if bits.take(8)? == END_OF_STREAM {
            return Err(CacheError::Truncated("bzip output"));
        }
        read_block(&mut bits, &mut out, size)?;
    }
    Ok(out)
}

fn read_block(bits: &mut Bits, out: &mut Vec<u8>, size: usize) -> Result<()> {
    for _ in 0..9 {
        bits.take(8)?; // rest of the block marker, then a checksum the client ignores
    }
    if bits.bit()? {
        return Err(CacheError::Corrupt("randomised bzip block"));
    }
    let origin = bits.take(24)? as usize;

    let mut groups_used = [false; 16];
    for used in &mut groups_used {
        *used = bits.bit()?;
    }
    let mut recent = Vec::with_capacity(256); // move-to-front list
    for (group, _) in groups_used.iter().enumerate().filter(|(_, used)| **used) {
        for low in 0..16 {
            if bits.bit()? {
                recent.push((group * 16 + low) as u8);
            }
        }
    }
    if recent.is_empty() {
        return Err(CacheError::Corrupt("empty bzip alphabet"));
    }
    let alphabet = recent.len() + 2;
    let end_of_block = recent.len() + 1;

    let table_count = bits.take(3)? as usize;
    let selector_count = bits.take(15)? as usize;
    if !(1..=6).contains(&table_count) || !(1..=MAX_SELECTORS).contains(&selector_count) {
        return Err(CacheError::Corrupt("bzip table counts"));
    }
    let mut order: Vec<u8> = (0..table_count as u8).collect();
    let mut selectors = Vec::with_capacity(selector_count);
    for _ in 0..selector_count {
        let mut index = 0;
        while bits.bit()? {
            index += 1;
            if index >= table_count {
                return Err(CacheError::Corrupt("bzip selector"));
            }
        }
        order[..=index].rotate_right(1);
        selectors.push(order[0] as usize);
    }

    let mut tables = Vec::with_capacity(table_count);
    for _ in 0..table_count {
        let mut len = bits.take(5)? as usize;
        let mut lengths = vec![0u8; alphabet];
        for slot in &mut lengths {
            while bits.bit()? {
                len = if bits.bit()? { len.wrapping_sub(1) } else { len + 1 };
            }
            if !(1..=MAX_CODE_LEN).contains(&len) {
                return Err(CacheError::Corrupt("bzip code length"));
            }
            *slot = len as u8;
        }
        tables.push(Table::new(&lengths));
    }

    let mut block: Vec<u32> = Vec::with_capacity(BLOCK_SIZE);
    let mut counts = [0usize; 256];
    let mut read = 0;
    let mut next = |bits: &mut Bits| {
        let selector = *selectors.get(read / GROUP_SIZE).ok_or(CacheError::Corrupt("bzip selectors"))?;
        read += 1;
        tables[selector].read(bits)
    };
    let mut symbol = next(bits)?;
    while symbol != end_of_block {
        let (byte, repeat) = if symbol <= 1 {
            // Run length in bijective base 2, least significant digit first.
            let (mut run, mut weight) = (0usize, 1usize);
            while symbol <= 1 {
                run += weight << symbol;
                weight <<= 1;
                if run > BLOCK_SIZE {
                    return Err(CacheError::Corrupt("bzip run"));
                }
                symbol = next(bits)?;
            }
            (recent[0], run)
        } else {
            recent[..symbol].rotate_right(1);
            symbol = next(bits)?;
            (recent[0], 1)
        };
        if block.len() + repeat > BLOCK_SIZE {
            return Err(CacheError::Corrupt("oversized bzip block"));
        }
        counts[byte as usize] += repeat;
        block.resize(block.len() + repeat, u32::from(byte));
    }
    if origin >= block.len() {
        return Err(CacheError::Corrupt("bzip origin"));
    }

    // Undo the Burrows-Wheeler transform: each entry's high bits point at the next one.
    let mut start = 0;
    for count in &mut counts {
        start += std::mem::replace(count, start);
    }
    for i in 0..block.len() {
        let slot = &mut counts[(block[i] & 0xff) as usize];
        block[*slot] |= (i as u32) << 8;
        *slot += 1;
    }

    // Undo the first run-length pass: four equal bytes are followed by a repeat count.
    let mut cursor = block[origin] >> 8;
    let (mut last, mut run) = (None, 0);
    for _ in 0..block.len() {
        let entry = block[cursor as usize];
        cursor = entry >> 8;
        let byte = entry as u8;
        let repeat = match last {
            Some(value) if run == 4 => {
                run = 0;
                out.resize((out.len() + byte as usize).min(size), value);
                continue;
            }
            _ => 1,
        };
        run = if last == Some(byte) { run + 1 } else { 1 };
        last = Some(byte);
        out.resize((out.len() + repeat).min(size), byte);
    }
    Ok(())
}
