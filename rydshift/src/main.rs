mod codegen;
mod semantic;

use std::env;
use std::fs;
use std::io::Write;
use std::path::Path;
use swc_common::sync::Lrc;
use swc_common::SourceMap;
use swc_ecma_codegen::{text_writer::JsWriter, Config, Emitter};

#[derive(Debug, Clone, Copy, PartialEq)]
enum OutputFormat {
    TypeScript,
    JavaScript,
}

impl OutputFormat {
    fn from_extension(path: &str) -> Option<Self> {
        let path = Path::new(path);
        match path.extension().and_then(|e| e.to_str()) {
            Some("ts") => Some(OutputFormat::TypeScript),
            Some("js") => Some(OutputFormat::JavaScript),
            _ => None,
        }
    }

    fn name(&self) -> &'static str {
        match self {
            OutputFormat::TypeScript => "TypeScript",
            OutputFormat::JavaScript => "JavaScript",
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        eprintln!("Usage: {} <input.rs> <output.ts|output.js>", args[0]);
        eprintln!();
        eprintln!("Output format is determined by file extension:");
        eprintln!("  .ts  - Generate TypeScript with type annotations");
        eprintln!("  .js  - Generate JavaScript with JSDoc comments");
        std::process::exit(1);
    }

    let input_file = &args[1];
    let output_file = &args[2];

    let output_format = match OutputFormat::from_extension(output_file) {
        Some(format) => format,
        None => {
            eprintln!(
                "Error: Output file must have .ts or .js extension, got: {}",
                output_file
            );
            std::process::exit(1);
        }
    };

    let rust_code = match fs::read_to_string(input_file) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("Error reading input file: {}", e);
            std::process::exit(1);
        }
    };

    // Pipeline: Parse -> Semantic -> Codegen -> Emit
    let output_code = match syn::parse_file(&rust_code) {
        Ok(syntax_tree) => {
            generativity::make_guard!(guard);
            match crate::semantic::analyze_file(&syntax_tree, guard) {
                Ok(module) => match output_format {
                    OutputFormat::TypeScript => {
                        let codegen = crate::codegen::TsCodegen::new(&module);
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
                    }
                    OutputFormat::JavaScript => {
                        let codegen = crate::codegen::JsCodegen::new(&module);
                        let (swc_module, comments) = codegen.generate_with_comments();

                        let cm: Lrc<SourceMap> = Default::default();
                        let mut buf = vec![];
                        {
                            let mut emitter = Emitter {
                                cfg: Config::default(),
                                cm: cm.clone(),
                                comments: Some(&comments),
                                wr: JsWriter::new(cm, "\n", &mut buf, None),
                            };

                            if let Err(e) = emitter.emit_module(&swc_module) {
                                eprintln!("Emission error: {}", e);
                                std::process::exit(1);
                            }
                        }
                        String::from_utf8(buf).expect("Invalid UTF-8")
                    }
                },
                Err(_) => {
                    eprintln!("Semantic analysis failed");
                    std::process::exit(1);
                }
            }
        }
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

    if let Err(e) = output.write_all(output_code.as_bytes()) {
        eprintln!("Error writing to output file: {}", e);
        std::process::exit(1);
    }

    println!(
        "Successfully compiled {} to {} ({})",
        input_file,
        output_file,
        output_format.name()
    );
}
