//! Plays a script of oracle/server/scripts on the port, and writes down everything it sends, as ServerOracle does.
//!
//! serve <the original's server folder> <output folder> <script>

mod harness;

use harness::Play;
use rsc_content::prelude::*;
use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let name = Path::new(&args[3]).file_stem().unwrap().to_str().unwrap();
    let script = std::fs::read_to_string(&args[3]).unwrap();
    // The first line can ask for a world without the members' part.
    let mut play = Play::new(Path::new(&args[1]), !script.starts_with("# free"), i64::from(Str::from(name).hash_code()));
    for line in script.lines() {
        if !line.trim().is_empty() && !line.starts_with('#') {
            play.step(line);
        }
    }
    std::fs::write(Path::new(&args[2]).join(format!("{name}.rust.txt")), play.out).unwrap();
    for problem in problems() {
        eprintln!("{problem}");
    }
}
