mod codegen;
mod config;
mod expand;
mod registry;
mod report;
mod semantic;

use std::env;
use std::fs;
use std::io::Write;
use std::path::Path;
use swc_core::common::SourceMap;
use swc_core::common::sync::Lrc;
use swc_core::ecma::codegen::{Config, Emitter, text_writer::JsWriter};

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
    use_registry: bool,          // Whether to load type registry from rustdoc JSON
    project_dir: Option<String>, // --project <dir> for multi-file mode
}

fn print_usage(program: &str) {
    eprintln!(
        "Usage: {} [OPTIONS] <input.rs> <output.ts|output.js>",
        program
    );
    eprintln!();
    eprintln!("Options:");
    eprintln!("  --expand           Enable macro expansion via cargo expand");
    eprintln!("  --no-expand        Disable macro expansion, use raw source");
    eprintln!("  --features <F>     Features to pass to cargo expand (comma-separated)");
    eprintln!("  --manifest-path <P> Explicit path to Cargo.toml");
    eprintln!("  --registry         Load type registry from rustdoc JSON (for external types)");
    eprintln!("  --project <DIR>    Compile entire project (multi-file mode)");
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
    let mut project_dir = None;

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
            "--project" => {
                i += 1;
                if i >= args.len() {
                    return Err("--project requires a directory path".to_string());
                }
                project_dir = Some(args[i].clone());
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
        project_dir,
    })
}

/// Discover and parse all modules in a project directory.
fn discover_modules(project_dir: &Path) -> Result<Vec<semantic::ParsedModule>, String> {
    let src_dir = project_dir.join("src");
    let mut modules = Vec::new();

    // Find lib.rs or main.rs as crate root
    let root_file = if src_dir.join("lib.rs").exists() {
        src_dir.join("lib.rs")
    } else if src_dir.join("main.rs").exists() {
        src_dir.join("main.rs")
    } else {
        return Err("No lib.rs or main.rs found in src/".to_string());
    };

    // Parse root and discover submodules recursively
    discover_modules_recursive(&root_file, vec!["crate".to_string()], &mut modules)?;
    Ok(modules)
}

/// Recursively discover and parse modules starting from a file.
fn discover_modules_recursive(
    file_path: &Path,
    module_path: Vec<String>,
    modules: &mut Vec<semantic::ParsedModule>,
) -> Result<(), String> {
    let source = fs::read_to_string(file_path)
        .map_err(|e| format!("Failed to read {}: {}", file_path.display(), e))?;
    let ast = syn::parse_file(&source)
        .map_err(|e| format!("Failed to parse {}: {}", file_path.display(), e))?;

    // Look for mod declarations to discover submodules
    let parent_dir = file_path.parent().unwrap_or(Path::new("."));
    let file_stem = file_path.file_stem().and_then(|s| s.to_str()).unwrap_or("");

    for item in &ast.items {
        if let syn::Item::Mod(item_mod) = item {
            // Only handle `mod foo;` declarations (no inline content)
            if item_mod.content.is_none() {
                let mod_name = item_mod.ident.to_string();
                let mut child_path = module_path.clone();
                child_path.push(mod_name.clone());

                // Try to find the module file
                // Convention: foo.rs or foo/mod.rs
                let mod_file = if file_stem == "mod" || file_stem == "lib" || file_stem == "main" {
                    // Same directory: look for foo.rs or foo/mod.rs
                    let direct = parent_dir.join(format!("{}.rs", mod_name));
                    let nested = parent_dir.join(&mod_name).join("mod.rs");
                    if direct.exists() {
                        Some(direct)
                    } else if nested.exists() {
                        Some(nested)
                    } else {
                        None
                    }
                } else {
                    // Sibling module: look in parent/foo.rs or parent/foo/mod.rs
                    let direct = parent_dir.join(format!("{}.rs", mod_name));
                    let nested = parent_dir.join(&mod_name).join("mod.rs");
                    if direct.exists() {
                        Some(direct)
                    } else if nested.exists() {
                        Some(nested)
                    } else {
                        None
                    }
                };

                if let Some(mod_file_path) = mod_file {
                    discover_modules_recursive(&mod_file_path, child_path, modules)?;
                }
            }
        }
    }

    modules.push(semantic::ParsedModule::new(
        file_path.to_path_buf(),
        ast,
        module_path,
    ));

    Ok(())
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
    // For project mode, we write files directly and return None.
    // For single-file mode, we return Some(output_code).
    let output_code: Option<String> = if let Some(ref project_dir) = args.project_dir {
        // Multi-module project analysis with multi-file output
        let project_path = Path::new(project_dir);
        let parsed_modules = match discover_modules(project_path) {
            Ok(modules) => modules,
            Err(e) => {
                eprintln!("Error discovering modules: {}", e);
                std::process::exit(1);
            }
        };

        eprintln!("Discovered {} module(s)", parsed_modules.len());

        generativity::make_guard!(guard);
        let registry = stdlib_registry.as_ref().map(|s| s.registry().clone());

        let analyzed = semantic::analyze_project(&parsed_modules, guard, registry);

        // Load config for diagnostic and report settings
        let file_config = config::RydshiftConfig::discover(project_path);
        let report_config = file_config
            .as_ref()
            .map(|c| c.report.clone())
            .unwrap_or_default();
        let diagnostic_config = file_config
            .as_ref()
            .map(|c| c.diagnostics.clone())
            .unwrap_or_default();

        // Report diagnostics to stderr
        if !analyzed.diagnostics.is_empty() {
            semantic::report_diagnostics(&analyzed.diagnostics);

            // Generate markdown report if enabled
            if report_config.enabled {
                let output_dir = Path::new(output_file);
                let generator = report::ReportGenerator::new(&analyzed.diagnostics, &report_config);
                match generator.generate(output_dir) {
                    Ok(report_path) => {
                        eprintln!("Diagnostics report: {}", report_path.display());
                    }
                    Err(e) => {
                        eprintln!("Warning: Failed to write diagnostics report: {}", e);
                    }
                }
            }

            // Check for errors and fail compilation if any
            let has_errors = semantic::has_errors(&analyzed.diagnostics);
            let has_warnings = semantic::has_warnings(&analyzed.diagnostics);

            if has_errors {
                eprintln!("Compilation failed due to errors");
                std::process::exit(1);
            }

            if diagnostic_config.warnings_as_errors && has_warnings {
                eprintln!("Compilation failed: warnings treated as errors (warnings_as_errors = true)");
                std::process::exit(1);
            }
        }

        // Use output_file as the output directory for multi-file output
        let output_dir = Path::new(output_file);

        // Generate code for each module and write to separate files
        let mut files_written = 0;
        for (_path, module) in analyzed.context.modules_in_order() {
            let (module_code, out_path) = match output_format {
                OutputFormat::TypeScript => {
                    let codegen = crate::codegen::TsCodegen::new(module);
                    let out_path = codegen.output_path(output_dir);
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
                            eprintln!("Emission error for {}: {}", out_path.display(), e);
                            std::process::exit(1);
                        }
                    }
                    (String::from_utf8(buf).expect("Invalid UTF-8"), out_path)
                }
                OutputFormat::JavaScript => {
                    let codegen = crate::codegen::JsCodegen::new(module);
                    let out_path = codegen.output_path(output_dir);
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
                            eprintln!("Emission error for {}: {}", out_path.display(), e);
                            std::process::exit(1);
                        }
                    }
                    (String::from_utf8(buf).expect("Invalid UTF-8"), out_path)
                }
            };

            // Create parent directories if needed
            if let Some(parent) = out_path.parent()
                && !parent.exists()
                && let Err(e) = fs::create_dir_all(parent)
            {
                eprintln!("Error creating directory {}: {}", parent.display(), e);
                std::process::exit(1);
            }

            // Write the module to its own file
            if let Err(e) = fs::write(&out_path, &module_code) {
                eprintln!("Error writing {}: {}", out_path.display(), e);
                std::process::exit(1);
            }

            eprintln!("  Wrote: {}", out_path.display());
            files_written += 1;
        }

        println!(
            "Successfully compiled {} to {} ({} files, {})",
            input_file,
            output_dir.display(),
            files_written,
            output_format.name()
        );

        // Return None since we've already written the files
        None
    } else {
        // Single-file mode (existing behavior)
        match syn::parse_file(&rust_code) {
            Ok(syntax_tree) => {
                generativity::make_guard!(guard);
                let registry = stdlib_registry.as_ref().map(|s| s.registry().clone());
                match crate::semantic::analyze_file_with_registry(&syntax_tree, guard, registry) {
                    Ok(module) => Some(match output_format {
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
                    }),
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
        }
    };

    // Only write to file for single-file mode (project mode writes files directly)
    if let Some(code) = output_code {
        let mut output = match fs::File::create(output_file) {
            Ok(file) => file,
            Err(e) => {
                eprintln!("Error creating output file: {}", e);
                std::process::exit(1);
            }
        };

        if let Err(e) = output.write_all(code.as_bytes()) {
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
}
