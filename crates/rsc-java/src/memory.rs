//! Memory for programs that make and drop small objects all the time, as translated Java does.
//!
//! The system's heap is slow at that. With `#[global_allocator] static MEMORY: Blocks = Blocks;` a thread can keep the
//! blocks that it is done with, by size, and use them again.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::ptr::null_mut;

/// Sizes go up in steps of this, which is also how blocks are aligned.
const STEP: usize = 16;
const SIZES: usize = 32;
/// How many unused blocks of each size a thread keeps. More than this only pile up if others make what it drops.
const MOST: usize = 4096;

struct Unused {
    /// The first unused block, which begins with the address of the next, and how many there are.
    first: Cell<*mut u8>,
    count: Cell<usize>,
}

thread_local! {
    static KEEPS: Cell<bool> = const { Cell::new(false) };
    static UNUSED: [Unused; SIZES] = const { [const { Unused { first: Cell::new(null_mut()), count: Cell::new(0) } }; SIZES] };
}

pub struct Blocks;

impl Blocks {
    /// This thread keeps its blocks from now on. They are never given back, so it is for one that lasts.
    pub fn keep() {
        KEEPS.set(true);
    }
}

/// Which size a block of this layout has, if it is a small one. What the system gives for those is always the whole size.
fn size(layout: Layout) -> Option<(usize, Layout)> {
    let size = layout.size().wrapping_sub(1) / STEP;
    let whole = Layout::from_size_align((size + 1) * STEP, STEP).ok()?;
    (size < SIZES && layout.align() <= STEP).then_some((size, whole))
}

// Sound: every small block comes from the system with the layout of its whole size, on any thread, so it can be used for
// anything of that size and can go back to the system from any thread. It is in use, or in the list of one thread.
unsafe impl GlobalAlloc for Blocks {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let Some((size, whole)) = size(layout) else { return unsafe { System.alloc(layout) } };
        UNUSED.with(|unused| {
            let block = unused[size].first.get();
            if block.is_null() {
                return unsafe { System.alloc(whole) };
            }
            unused[size].first.set(unsafe { block.cast::<*mut u8>().read() });
            unused[size].count.update(|n| n - 1);
            block
        })
    }
    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        let Some((size, whole)) = size(layout) else { return unsafe { System.dealloc(block, layout) } };
        UNUSED.with(|unused| {
            if !KEEPS.get() || unused[size].count.get() == MOST {
                return unsafe { System.dealloc(block, whole) };
            }
            unsafe { block.cast::<*mut u8>().write(unused[size].first.get()) };
            unused[size].first.set(block);
            unused[size].count.update(|n| n + 1);
        });
    }
    unsafe fn realloc(&self, block: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let new = unsafe { Layout::from_size_align_unchecked(new_size, layout.align()) };
        match (size(layout), size(new)) {
            (None, None) => unsafe { System.realloc(block, layout, new_size) },
            (Some(old), Some(new)) if old.0 == new.0 => block,
            _ => unsafe {
                let to = self.alloc(new);
                if !to.is_null() {
                    to.copy_from_nonoverlapping(block, layout.size().min(new_size));
                    self.dealloc(block, layout);
                }
                to
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_come_back() {
        let small = Layout::new::<[u8; 40]>();
        let get = |layout| unsafe { Blocks.alloc(layout) };
        let drop = |block, layout| unsafe { Blocks.dealloc(block, layout) };
        std::thread::spawn(move || {
            Blocks::keep();
            let (a, b) = (get(small), get(small));
            unsafe { a.write_bytes(1, 40) };
            drop(a, small);
            drop(b, small);
            // The last one first, also for another layout of the same size.
            assert_eq!(get(Layout::new::<[u64; 6]>()), b);
            assert_eq!(get(small), a);
            assert_ne!(get(small), a);
            unsafe { a.write_bytes(7, 40) };
            let same = unsafe { Blocks.realloc(a, small, 48) };
            let large = unsafe { Blocks.realloc(same, Layout::new::<[u8; 48]>(), 5000) };
            assert_eq!((same, unsafe { large.add(39).read() }), (a, 7));
            let blocks: Vec<_> = (0..MOST + 10).map(|_| get(small)).collect();
            blocks.into_iter().for_each(|b| drop(b, small));
            assert_eq!(UNUSED.with(|u| u[2].count.get()), MOST);
        })
        .join()
        .unwrap();
    }
}
