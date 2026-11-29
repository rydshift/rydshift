//! The operating system's error codes as Rust reads them on the machine it runs on: for each code,
//! the `ErrorKind` `decode_error_kind` gives it and the text `strerror_r` gives it, which the
//! TypeScript runtime cannot ask the system for (`tooling/oracles/std_oracle/generate-errors.ts`).

use std::io::{self, BufWriter, Write};

/// The last code written, past the last any Unix target names; the generator reads how a code
/// none names is written from it.
const LAST: i32 = 255;

fn main() -> io::Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    for code in 0..=LAST {
        let error = io::Error::from_raw_os_error(code);
        let text = error.to_string();
        let suffix = format!(" (os error {code})");
        let message = text.strip_suffix(&suffix).unwrap_or(&text);
        writeln!(out, "{code}\t{:?}\t{message}", error.kind())?;
    }
    out.flush()
}
