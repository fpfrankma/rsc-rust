//! `.jag` and `.mem` archives: a small table of hashed names, then the packed files.

use crate::{CacheError, Result, bzip};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub hash: u32,
    pub size: usize,
    pub packed_size: usize,
    pub offset: usize,
}

#[derive(Debug, Clone)]
pub struct Archive {
    data: Vec<u8>,
    entries: Vec<Entry>,
}

fn u24(bytes: &[u8]) -> usize {
    usize::from(bytes[0]) << 16 | usize::from(bytes[1]) << 8 | usize::from(bytes[2])
}

/// Hash the client uses in place of file names. Case does not matter.
pub fn name_hash(name: &str) -> u32 {
    name.bytes().fold(0u32, |hash, byte| {
        hash.wrapping_mul(61).wrapping_add(u32::from(byte.to_ascii_uppercase())).wrapping_sub(32)
    })
}

impl Archive {
    /// Reads an archive file, whose 6-byte header says if the body is packed as a whole.
    pub fn from_file(file: &[u8]) -> Result<Self> {
        let header = file.get(..6).ok_or(CacheError::Truncated("archive header"))?;
        let (size, packed_size) = (u24(header), u24(&header[3..]));
        let body = file.get(6..6 + packed_size).ok_or(CacheError::Truncated("archive body"))?;
        Self::from_body(if size == packed_size { body.to_vec() } else { bzip::decompress(body, size)? })
    }

    pub fn from_body(data: Vec<u8>) -> Result<Self> {
        let count = data.get(..2).ok_or(CacheError::Truncated("archive table"))?;
        let count = usize::from(count[0]) << 8 | usize::from(count[1]);
        let mut offset = 2 + count * 10;
        let table = data.get(2..offset).ok_or(CacheError::Truncated("archive table"))?;
        let mut entries = Vec::with_capacity(count);
        for row in table.chunks_exact(10) {
            let hash = u32::from_be_bytes([row[0], row[1], row[2], row[3]]);
            let entry = Entry { hash, size: u24(&row[4..]), packed_size: u24(&row[7..]), offset };
            offset += entry.packed_size;
            entries.push(entry);
        }
        if offset > data.len() {
            return Err(CacheError::Truncated("archive files"));
        }
        Ok(Self { data, entries })
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn find(&self, name: &str) -> Option<&Entry> {
        let hash = name_hash(name);
        self.entries.iter().find(|entry| entry.hash == hash)
    }

    pub fn unpack(&self, entry: &Entry) -> Result<Vec<u8>> {
        let packed = &self.data[entry.offset..entry.offset + entry.packed_size];
        if entry.size == entry.packed_size { Ok(packed.to_vec()) } else { bzip::decompress(packed, entry.size) }
    }

    pub fn load(&self, name: &str) -> Result<Vec<u8>> {
        let entry = self.find(name).ok_or_else(|| CacheError::Missing(name.to_owned()))?;
        self.unpack(entry)
    }
}
