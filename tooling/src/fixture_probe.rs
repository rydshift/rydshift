include!(concat!(env!("OUT_DIR"), "/fixture_dispatch.rs"));

fn usage() {
    eprintln!("usage: fixture-probe --list | <module> <entry>");
}

fn main() {
    let mut arguments = std::env::args().skip(1);
    let Some(first) = arguments.next() else {
        usage();
        std::process::exit(2);
    };

    if first == "--list" {
        if arguments.next().is_some() {
            usage();
            std::process::exit(2);
        }
        for (module, entry, _) in ENTRIES {
            println!("{module} {entry}");
        }
        return;
    }

    let Some(entry_name) = arguments.next() else {
        usage();
        std::process::exit(2);
    };
    if arguments.next().is_some() {
        usage();
        std::process::exit(2);
    }

    let Some((_, _, fixture_entry)) = ENTRIES
        .iter()
        .find(|(module, entry, _)| *module == first && *entry == entry_name)
    else {
        eprintln!("unknown fixture entry `{first}::{entry_name}`");
        std::process::exit(2);
    };
    fixture_entry();
}
