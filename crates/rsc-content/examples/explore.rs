//! Plays lines from its input, and after each line "mark" says what ran for the first time: explore <the original's server
//! folder> <members> <seed>. For oracle/server/explore.py, which builds it with RUSTFLAGS="-C instrument-coverage --cfg explore".

#[cfg_attr(not(explore), allow(dead_code))]
mod harness;

#[cfg(not(explore))]
fn main() {
    eprintln!("Only oracle/server/explore.py can use this.");
}

#[cfg(explore)]
fn main() {
    use rsc_content::prelude::problems;
    use std::{io::Write, path::Path};

    unsafe extern "C" {
        safe fn __llvm_profile_begin_counters() -> *const u64;
        safe fn __llvm_profile_end_counters() -> *const u64;
    }
    let args: Vec<String> = std::env::args().collect();
    let mut play = harness::Play::new(Path::new(&args[1]), &args[2] == "true", args[3].parse().unwrap());
    play.thin_out();
    // On Windows a marker of one byte comes before the first counter.
    let begin = __llvm_profile_begin_counters() as usize;
    let begin = begin.next_multiple_of(8) as *const u64;
    let count = (__llvm_profile_end_counters() as usize - begin as usize) / 8;
    let mut seen = vec![false; count];
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lines().map_while(Result::ok) {
        if line != "mark" {
            play.step(&line);
            continue;
        }
        play.out.clear();
        for (i, seen) in seen.iter_mut().enumerate().filter(|(_, seen)| !**seen) {
            // SAFETY: `i` is less than the number of counters. Nothing else runs meanwhile.
            if unsafe { begin.add(i).read_volatile() } > 0 {
                *seen = true;
                write!(out, "{i} ").unwrap();
            }
        }
        write!(out, "|").unwrap();
        problems().iter().for_each(|problem| write!(out, "{}\t", problem.replace(['\n', '\t', '|'], " ")).unwrap());
        writeln!(out).unwrap();
        out.flush().unwrap();
    }
}
