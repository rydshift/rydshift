use std::{env, fs, path::Path};
use walkdir::WalkDir;

fn main() {
    let out_dir = env::var("OUT_DIR").unwrap();
    let mut out = String::new();

    // find every *.rs outside adapters/src
    // Original code used "../src" which might be incorrect structure wise or intended for a specific setup
    // restoring exact content provided in context
    for entry in WalkDir::new("../src") 
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("rs"))
    {
        let p = entry.path();
        let id = p.file_stem().unwrap().to_string_lossy().replace('-', "_");
        out.push_str(&format!(
            "#[path = \"../{}\"] mod {};
             pub use {}::*;
",
            p.strip_prefix("../").unwrap().display(),
            id,
            id
        ));
        println!("cargo:rerun-if-changed={}", p.display());
    }

    fs::write(Path::new(&out_dir).join("all.rs"), out).unwrap();
}