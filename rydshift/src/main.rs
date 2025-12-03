mod codegen;
mod expand;
mod registry;
mod semantic;

use std::env;
use std::fs;
use std::io::Write;
use std::path::Path;
use swc_common::sync::Lrc;
use swc_common::SourceMap;
use swc_ecma_codegen::{text_writer::JsWriter, Config, Emitter};

use expand::{ExpansionConfig, ExpansionResult};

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

/// Parsed command-line arguments
struct Args {
    input_file: String,
    output_file: String,
    expand: Option<bool>, // None = auto, Some(true) = force, Some(false) = disable
    features: Vec<String>,
    manifest_path: Option<String>,
    use_registry: bool, // Whether to load type registry from rustdoc JSON
}

fn print_usage(program: &str) {
    eprintln!("Usage: {} [OPTIONS] <input.rs> <output.ts|output.js>", program);
    eprintln!();
    eprintln!("Options:");
    eprintln!("  --expand           Enable macro expansion via cargo expand");
    eprintln!("  --no-expand        Disable macro expansion, use raw source");
    eprintln!("  --features <F>     Features to pass to cargo expand (comma-separated)");
    eprintln!("  --manifest-path <P> Explicit path to Cargo.toml");
    eprintln!("  --registry         Load type registry from rustdoc JSON (for external types)");
    eprintln!("  -h, --help         Print help");
    eprintln!();
    eprintln!("Output format is determined by file extension:");
    eprintln!("  .ts  - Generate TypeScript with type annotations");
    eprintln!("  .js  - Generate JavaScript with JSDoc comments");
}

fn parse_args() -> Result<Args, String> {
    let args: Vec<String> = env::args().collect();
    let program = &args[0];

    let mut input_file = None;
    let mut output_file = None;
    let mut expand = None;
    let mut features = Vec::new();
    let mut manifest_path = None;
    let mut use_registry = false;

    let mut i = 1;
    while i < args.len() {
        let arg = &args[i];

        match arg.as_str() {
            "-h" | "--help" => {
                print_usage(program);
                std::process::exit(0);
            }
            "--expand" => {
                expand = Some(true);
            }
            "--no-expand" => {
                expand = Some(false);
            }
            "--registry" => {
                use_registry = true;
            }
            "--features" => {
                i += 1;
                if i >= args.len() {
                    return Err("--features requires a value".to_string());
                }
                features = args[i].split(',').map(|s| s.trim().to_string()).collect();
            }
            "--manifest-path" => {
                i += 1;
                if i >= args.len() {
                    return Err("--manifest-path requires a value".to_string());
                }
                manifest_path = Some(args[i].clone());
            }
            _ if arg.starts_with('-') => {
                return Err(format!("Unknown option: {}", arg));
            }
            _ => {
                // Positional argument
                if input_file.is_none() {
                    input_file = Some(arg.clone());
                } else if output_file.is_none() {
                    output_file = Some(arg.clone());
                } else {
                    return Err("Too many positional arguments".to_string());
                }
            }
        }
        i += 1;
    }

    let input_file = input_file.ok_or_else(|| "Missing input file".to_string())?;
    let output_file = output_file.ok_or_else(|| "Missing output file".to_string())?;

    Ok(Args {
        input_file,
        output_file,
        expand,
        features,
        manifest_path,
        use_registry,
    })
}

fn main() {
    let args = match parse_args() {
        Ok(args) => args,
        Err(e) => {
            eprintln!("Error: {}", e);
            eprintln!();
            print_usage(&env::args().next().unwrap_or_default());
            std::process::exit(1);
        }
    };

    let input_file = &args.input_file;
    let output_file = &args.output_file;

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

    // Configure macro expansion
    let expansion_config = ExpansionConfig {
        enabled: args.expand.unwrap_or(true), // Default to enabled
        manifest_path: args.manifest_path,
        features: args.features,
        ..Default::default()
    };

    // Get source code (expanded or raw)
    let input_path = Path::new(input_file);
    let rust_code = match expand::expand_source(&expansion_config, input_path) {
        ExpansionResult::Expanded(code) => {
            eprintln!("Macros expanded via cargo expand");
            code
        }
        ExpansionResult::Raw(code) => code,
        ExpansionResult::Error(e) => {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    };

    // Load type registry if requested
    let stdlib_registry = if args.use_registry {
        match registry::StdlibRegistry::load() {
            Ok(stdlib) => {
                eprintln!("Loaded type registry from rustdoc JSON");
                Some(stdlib)
            }
            Err(e) => {
                eprintln!("Warning: Could not load type registry: {}", e);
                eprintln!("Continuing without external type information...");
                None
            }
        }
    } else {
        None
    };

    // Pipeline: Parse -> Semantic -> Codegen -> Emit
    let output_code = match syn::parse_file(&rust_code) {
        Ok(syntax_tree) => {
            generativity::make_guard!(guard);
            let registry_ref = stdlib_registry.as_ref().map(|s| s.registry());
            match crate::semantic::analyze_file_with_registry(&syntax_tree, guard, registry_ref) {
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
