use std::path::PathBuf;

/// One entry of a fixture module: `<package>::<module>::<name>`.
struct Entry {
    package: &'static str,
    module: &'static str,
    name: &'static str,
    run: fn(),
}

include!(concat!(env!("OUT_DIR"), "/fixture_dispatch.rs"));

fn usage() {
    eprintln!("usage: fixture-probe --list | <package> <module> <entry> [<panic-file>]");
}

/// Sends a panic's message to `path` in place of stderr, so whoever runs the probe reads the
/// message itself and not a rendering of it between the program's own output.
fn report_panics_to(path: PathBuf) {
    std::panic::set_hook(Box::new(move |info| {
        let message = info.payload_as_str().unwrap_or("Box<dyn Any>");
        if let Err(error) = std::fs::write(&path, message) {
            eprintln!("fixture-probe: cannot write {}: {error}", path.display());
        }
    }));
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let (package, module, name, panic_file) = match arguments.as_slice() {
        [list] if list == "--list" => {
            for entry in ENTRIES {
                println!("{} {} {}", entry.package, entry.module, entry.name);
            }
            return;
        }
        [package, module, name] => (package, module, name, None),
        [package, module, name, panic_file] => (package, module, name, Some(panic_file)),
        _ => {
            usage();
            std::process::exit(2);
        }
    };
    let Some(entry) = ENTRIES
        .iter()
        .find(|entry| entry.package == package && entry.module == module && entry.name == name)
    else {
        eprintln!("unknown fixture entry `{package}::{module}::{name}`");
        std::process::exit(2);
    };
    if let Some(panic_file) = panic_file {
        report_panics_to(PathBuf::from(panic_file));
    }
    (entry.run)();
}
