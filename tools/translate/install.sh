#!/bin/bash
# Translates the original and puts the result into the crates.
set -e
cd "$(dirname "$0")/../.."
[ "$1" = keep ] || bash tools/translate/live.sh rust | grep problems
from=target/translate/rust
rm -rf crates/rsc-server/src/port crates/rsc-content/src/port
cp -r $from/server crates/rsc-server/src/port
cp -r $from/content crates/rsc-content/src/port
# The picture of the word that players type to wake up.
(echo "//! Written by tools/translate."; echo "pub const ASLEEP: &[i8] = &["
 grep -m1 'return new byte\[\]{' reference/openrsc/server/src/com/openrsc/server/util/rsc/CaptchaGenerator.java | grep -ao '0x..' | sed 's/$/u8 as i8,/' | tr '\n' ' ' | fold -s -w 120
 echo "];") > crates/rsc-server/src/port/sleepword.rs
cat >> crates/rsc-server/src/port/mod.rs <<END
mod sleepword;
pub mod ids;
mod definitions;
mod server_configuration;
mod trigger_table;
pub use server_configuration::*;
pub use sleepword::*;
pub use trigger_table::*;
END
echo "pub mod scripts;" >> crates/rsc-content/src/port/mod.rs
