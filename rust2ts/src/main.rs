mod semantic;
mod codegen;
mod utils;

use std::env;
use std::fs;
use std::io::Write;
use swc_common::sync::Lrc;
use swc_common::SourceMap;
use swc_ecma_codegen::{text_writer::JsWriter, Emitter, Config};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        eprintln!("Usage: {} <input.rs> <output.ts>", args[0]);
        std::process::exit(1);
    }

    let input_file = &args[1];
    let output_file = &args[2];

    let rust_code = match fs::read_to_string(input_file) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("Error reading input file: {}", e);
            std::process::exit(1);
        }
    };

    // New Pipeline: Parse -> Semantic -> Codegen -> Emit
    let typescript_code = match syn::parse_file(&rust_code) {
        Ok(syntax_tree) => {
            generativity::make_guard!(guard);
            match crate::semantic::analyze_file(&syntax_tree, guard) {
                Ok(module) => {
                    let codegen = crate::codegen::Codegen::new(&module);
                    let swc_module = codegen.generate();
                    
                    let cm: Lrc<SourceMap> = Default::default();
                    let mut buf = vec![];
                    {
                        let mut emitter = Emitter {
                            cfg: Config::default(),
                            cm: cm.clone(),
                            comments: None,
                            wr: JsWriter::new(cm, "\n", &mut buf, None),
                        };

                        if let Err(e) = emitter.emit_module(&swc_module) {
                            eprintln!("Emission error: {}", e);
                            std::process::exit(1);
                        }
                    }
                    String::from_utf8(buf).expect("Invalid UTF-8")
                },
                Err(_) => {
                    eprintln!("Semantic analysis failed");
                    std::process::exit(1);
                }
            }
        },
        Err(e) => {
            eprintln!("Parse error: {}", e);
            std::process::exit(1);
        }
    };

    let mut output = match fs::File::create(output_file) {
        Ok(file) => file,
        Err(e) => {
            eprintln!("Error creating output file: {}", e);
            std::process::exit(1);
        }
    };

    if let Err(e) = output.write_all(typescript_code.as_bytes()) {
        eprintln!("Error writing to output file: {}", e);
        std::process::exit(1);
    }

    println!("Successfully compiled {} to {}", input_file, output_file);
}
