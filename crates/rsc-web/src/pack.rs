//! All the files that the client and the server read, in one. `examples/pack.rs` makes it from the originals'.

use std::{cell::RefCell, collections::HashMap, io::{self, ErrorKind}, ops::Range};

#[derive(Default)]
struct Pack {
    bytes: Vec<u8>,
    files: HashMap<String, Range<usize>>,
}

thread_local! {
    static PACK: RefCell<Pack> = RefCell::default();
}

/// Adds a file: the length of its name, the name, its own length, the file.
pub fn add(pack: &mut Vec<u8>, name: &str, file: &[u8]) {
    for part in [name.as_bytes(), file] {
        pack.extend((part.len() as u32).to_le_bytes());
        pack.extend(part);
    }
}

fn part(bytes: &[u8], at: &mut usize) -> Option<Range<usize>> {
    let len = u32::from_le_bytes(bytes.get(*at..*at + 4)?.try_into().ok()?) as usize;
    let range = *at + 4..(*at + 4).checked_add(len)?;
    *at = range.end;
    (range.end <= bytes.len()).then_some(range)
}

/// From now on, `read` finds the files of this pack.
pub fn open(bytes: Vec<u8>) -> Result<(), &'static str> {
    let (mut files, mut at) = (HashMap::new(), 0);
    while at < bytes.len() {
        let (Some(name), Some(file)) = (part(&bytes, &mut at), part(&bytes, &mut at)) else { return Err("the pack of files is cut off") };
        files.insert(String::from_utf8_lossy(&bytes[name]).into_owned(), file);
    }
    PACK.set(Pack { bytes, files });
    Ok(())
}

pub fn read(name: &str) -> io::Result<Vec<u8>> {
    PACK.with_borrow(|pack| {
        let range = pack.files.get(name).ok_or_else(|| io::Error::new(ErrorKind::NotFound, format!("{name} is not in the pack")))?;
        Ok(pack.bytes[range.clone()].to_vec())
    })
}

#[test]
fn files_come_back() {
    let mut pack = Vec::new();
    add(&mut pack, "a/b.json", b"{}");
    add(&mut pack, "empty", b"");
    assert!(open(pack[..pack.len() - 1].to_vec()).is_err());
    open(pack).unwrap();
    assert_eq!(read("a/b.json").unwrap(), b"{}");
    assert_eq!(read("empty").unwrap(), b"");
    assert_eq!(read("b.json").unwrap_err().kind(), ErrorKind::NotFound);
}
