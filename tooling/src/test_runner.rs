use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use walkdir::WalkDir;

// ============================================================================
// Inline expand module for the test-runner binary
// (The expand module is part of main.rs, not accessible from this binary)
// ============================================================================

/// Find Cargo.toml by walking up from the given file path
fn find_cargo_manifest(file_path: &Path) -> Option<PathBuf> {
    let file_path = file_path.canonicalize().ok()?;
    file_path
        .ancestors()
        .skip(1)
        .map(|dir| dir.join("Cargo.toml"))
        .find(|manifest| manifest.exists())
}

/// Get the library root path from Cargo.toml
fn get_lib_root(manifest_path: &Path) -> Option<PathBuf> {
    let content = fs::read_to_string(manifest_path).ok()?;
    let manifest_dir = manifest_path.parent()?;

    let mut in_lib = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_lib = trimmed == "[lib]";
            continue;
        }
        if in_lib
            && trimmed.starts_with("path")
            && let Some(eq_pos) = trimmed.find('=')
        {
            let value = trimmed[eq_pos + 1..].trim();
            let path_str = value
                .trim_start_matches('"')
                .trim_start_matches('\'')
                .trim_end_matches('"')
                .trim_end_matches('\'');
            let lib_path = manifest_dir.join(path_str);
            return lib_path.parent().map(|p| p.to_path_buf());
        }
    }

    let default_lib = manifest_dir.join("src/lib.rs");
    if default_lib.exists() {
        return Some(manifest_dir.join("src"));
    }
    None
}

/// Compute the module path for a given file relative to a Cargo manifest
fn compute_module_path(file_path: &Path, manifest_path: &Path) -> Option<String> {
    let file_path = file_path.canonicalize().ok()?;
    let manifest_dir = manifest_path.parent()?;

    let lib_root = get_lib_root(manifest_path).unwrap_or_else(|| manifest_dir.join("src"));
    let relative = file_path.strip_prefix(&lib_root).ok()?;

    let file_name = relative.file_name()?.to_str()?;
    if relative.parent().is_none_or(|p| p.as_os_str().is_empty())
        && (file_name == "lib.rs" || file_name == "main.rs" || file_name == "mod.rs")
    {
        return None;
    }

    let mut parts = Vec::new();
    for component in relative.iter() {
        let s = component.to_str()?;
        if s.ends_with(".rs") {
            let module_name = s.strip_suffix(".rs")?;
            if module_name != "mod" {
                parts.push(module_name.to_string());
            }
        } else {
            parts.push(s.to_string());
        }
    }

    if parts.is_empty() {
        None
    } else {
        Some(parts.join("::"))
    }
}

/// Expand macros in a Rust source file using cargo expand
fn expand_source(input_path: &Path) -> Result<String, String> {
    let manifest_path =
        find_cargo_manifest(input_path).ok_or_else(|| "No Cargo.toml found".to_string())?;

    let module_path = compute_module_path(input_path, &manifest_path);

    let mut cmd = Command::new("cargo");
    cmd.arg("expand");
    cmd.arg("--manifest-path").arg(&manifest_path);
    cmd.arg("--lib");

    // --ugly only works when expanding the entire crate
    if module_path.is_none() {
        cmd.arg("--ugly");
    }

    if let Some(ref module) = module_path {
        cmd.arg(module);
    }

    if let Some(manifest_dir) = manifest_path.parent() {
        cmd.current_dir(manifest_dir);
    }

    let output = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("Failed to run cargo expand: {}", e))?;

    if output.status.success() {
        String::from_utf8(output.stdout)
            .map_err(|e| format!("Invalid UTF-8 in expanded output: {}", e))
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(format!("cargo expand failed: {}", stderr))
    }
}

// ============================================================================
// Test Runner Implementation
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq)]
enum OutputFormat {
    TypeScript,
    JavaScript,
}

impl OutputFormat {
    fn extension(&self) -> &'static str {
        match self {
            OutputFormat::TypeScript => "ts",
            OutputFormat::JavaScript => "js",
        }
    }

    fn name(&self) -> &'static str {
        match self {
            OutputFormat::TypeScript => "TypeScript",
            OutputFormat::JavaScript => "JavaScript",
        }
    }
}

#[derive(Debug)]
struct TestRunnerConfig {
    lib_dir: PathBuf,
    outputs_dir: PathBuf,
    rydshift_binary: PathBuf,
    ts_runner_dir: PathBuf,
    verbose: bool,
    skip_typescript: bool,
    skip_lint: bool,
    run_behavioral_tests: bool,
    specific_files: Option<Vec<String>>,
    output_format: OutputFormat,
    /// None = default (expansion enabled), Some(true) = force expand, Some(false) = no expand
    expand: Option<bool>,
    /// Debug mode: outputs each file to a directory with both generated code and expanded source
    debug_mode: bool,
}

impl TestRunnerConfig {
    fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let args: Vec<String> = env::args().collect();
        let mut verbose = false;
        let mut skip_typescript = false;
        let mut skip_lint = false;
        let mut run_behavioral_tests = true;
        let mut specific_files = None;
        let mut output_format = OutputFormat::TypeScript; // Default to TypeScript
        let mut expand = None;
        let mut debug_mode = true; // Default to debug mode

        // Parse command line arguments
        for arg in &args[1..] {
            match arg.as_str() {
                "--verbose" | "-v" => verbose = true,
                "--skip-ts" | "--no-typescript" => skip_typescript = true,
                "--skip-lint" | "--no-lint" => skip_lint = true,
                "--no-behavioral" | "--skip-behavioral" => run_behavioral_tests = false,
                "--js" | "--javascript" => output_format = OutputFormat::JavaScript,
                "--ts" | "--typescript" => output_format = OutputFormat::TypeScript,
                "--expand" => expand = Some(true),
                "--no-expand" => expand = Some(false),
                "--debug" => debug_mode = true,
                "--no-debug" => debug_mode = false,
                "--help" | "-h" => {
                    println!("Usage: test-runner [OPTIONS] [FILES...]");
                    println!();
                    println!("Options:");
                    println!("  --verbose, -v           Enable verbose output");
                    println!(
                        "  --js, --javascript      Output JavaScript with JSDoc (default: TypeScript)"
                    );
                    println!(
                        "  --ts, --typescript      Output TypeScript with type annotations (default)"
                    );
                    println!(
                        "  --expand                Enable macro expansion via cargo expand (default)"
                    );
                    println!("  --no-expand             Disable macro expansion");
                    println!(
                        "  --debug                 Debug mode: output to dir with generated code + expanded source (default)"
                    );
                    println!("  --no-debug              Flat mode: output single file per input");
                    println!("  --skip-ts, --no-typescript  Skip TypeScript type checking");
                    println!("  --skip-lint, --no-lint  Skip Biome lint checking");
                    println!(
                        "  --no-behavioral, --skip-behavioral  Skip behavioral tests (on by default)"
                    );
                    println!("  --help, -h              Show this help message");
                    println!();
                    println!("Arguments:");
                    println!(
                        "  FILES...                Specific .rs files to process (default: all)"
                    );
                    println!();
                    println!("Output Structure (debug mode - default):");
                    println!("  outputs/<format>/<file_name>/");
                    println!("    ├── output.<ts|js>       Generated TypeScript/JavaScript");
                    println!("    └── source.expanded.rs   Macro-expanded Rust source");
                    println!();
                    println!("Examples:");
                    println!("  test-runner                    # Process all files (debug mode)");
                    println!(
                        "  test-runner --no-debug         # Flat output (single file per input)"
                    );
                    println!("  test-runner --js               # Process all files to JavaScript");
                    println!("  test-runner if_let_patterns.rs # Process specific file");
                    println!("  test-runner -v --skip-ts       # Verbose without TS checking");
                    println!("  test-runner --no-behavioral    # Skip behavioral tests");
                    std::process::exit(0);
                }
                _ => {
                    if !arg.starts_with('-') {
                        // This is a file argument
                        if specific_files.is_none() {
                            specific_files = Some(Vec::new());
                        }
                        specific_files.as_mut().unwrap().push(arg.clone());
                    } else {
                        eprintln!("Unknown option: {}", arg);
                        eprintln!("Use --help for usage information");
                        std::process::exit(1);
                    }
                }
            }
        }

        // Determine base directory - try multiple approaches
        let base_dir = Self::find_base_directory()?;

        if verbose {
            println!("Base directory: {}", base_dir.display());
        }

        let lib_dir = base_dir.join("rydshift").join("src").join("lib");
        let outputs_dir = match output_format {
            OutputFormat::TypeScript => {
                base_dir.join("rydshift").join("outputs").join("typescript")
            }
            OutputFormat::JavaScript => {
                base_dir.join("rydshift").join("outputs").join("javascript")
            }
        };
        let ts_runner_dir = base_dir
            .join("tooling")
            .join("test-harness")
            .join("ts-runner");

        // Try multiple possible locations for the rydshift binary
        let rydshift_binary = Self::find_rydshift_binary(&base_dir)?;

        if verbose {
            println!("Lib directory: {}", lib_dir.display());
            println!("Outputs directory: {}", outputs_dir.display());
            println!("Rydshift binary: {}", rydshift_binary.display());
            println!("TS runner directory: {}", ts_runner_dir.display());
            println!("Output format: {}", output_format.name());
            println!("Debug mode: {}", debug_mode);
            println!("Run behavioral tests: {}", run_behavioral_tests);
        }

        Ok(TestRunnerConfig {
            lib_dir,
            outputs_dir,
            rydshift_binary,
            ts_runner_dir,
            verbose,
            skip_typescript,
            skip_lint,
            run_behavioral_tests,
            specific_files,
            output_format,
            expand,
            debug_mode,
        })
    }

    fn find_base_directory() -> Result<PathBuf, Box<dyn std::error::Error>> {
        // Try multiple approaches to find the workspace root
        let current_dir = env::current_dir()?;

        // Approach 1: Look for rydshift directory in current directory
        if current_dir.join("rydshift").exists() {
            return Ok(current_dir);
        }

        // Approach 2: Look for rydshift directory in parent directories
        let mut dir = current_dir.clone();
        while let Some(parent) = dir.parent() {
            if parent.join("rydshift").exists() {
                return Ok(parent.to_path_buf());
            }
            dir = parent.to_path_buf();
        }

        // Approach 3: Try relative to the binary location
        if let Ok(exe_path) = env::current_exe()
            && let Some(exe_dir) = exe_path.parent()
        {
            // Go up to target/debug and then to workspace root
            if let Some(target_dir) = exe_dir.parent()
                && let Some(workspace_root) = target_dir.parent()
                && workspace_root.join("rydshift").exists()
            {
                return Ok(workspace_root.to_path_buf());
            }
        }

        Err("Could not find workspace root directory containing rydshift/".into())
    }

    fn find_rydshift_binary(base_dir: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
        let possible_paths = vec![
            base_dir.join("target").join("debug").join("rydshift"),
            base_dir
                .join("rydshift")
                .join("target")
                .join("debug")
                .join("rydshift"),
            base_dir.join("target").join("release").join("rydshift"),
            base_dir
                .join("rydshift")
                .join("target")
                .join("release")
                .join("rydshift"),
        ];

        for path in possible_paths {
            if path.exists() {
                return Ok(path);
            }
        }

        Err("Could not find rydshift binary. Try running 'cargo build' first.".into())
    }

    fn validate_directories(&self) -> Result<(), Box<dyn std::error::Error>> {
        if !self.lib_dir.exists() {
            return Err(format!("Lib directory does not exist: {}", self.lib_dir.display()).into());
        }

        if !self.rydshift_binary.exists() {
            return Err(format!(
                "Rydshift binary does not exist: {}",
                self.rydshift_binary.display()
            )
            .into());
        }

        // Create outputs directory if it doesn't exist
        fs::create_dir_all(&self.outputs_dir)?;

        Ok(())
    }

    fn get_files_to_process(&self) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
        let mut files = Vec::new();

        if let Some(specific_files) = &self.specific_files {
            // Process specific files
            for file_name in specific_files {
                let file_path = if file_name.ends_with(".rs") {
                    self.lib_dir.join(file_name)
                } else {
                    self.lib_dir.join(format!("{}.rs", file_name))
                };

                if file_path.exists() {
                    files.push(file_path);
                } else {
                    eprintln!("Warning: File not found: {}", file_path.display());
                }
            }
        } else {
            // Process all .rs files in lib directory
            for entry in WalkDir::new(&self.lib_dir)
                .into_iter()
                .filter_map(|e| e.ok())
            {
                let path = entry.path();
                if path.is_file()
                    && path.extension().is_some_and(|ext| ext == "rs")
                    && path.file_name().is_some_and(|name| name != "mod.rs")
                {
                    files.push(path.to_path_buf());
                }
            }
        }

        if files.is_empty() {
            return Err("No .rs files found to process".into());
        }

        Ok(files)
    }
}

#[derive(Debug)]
struct CompilationResult {
    input_path: PathBuf,
    output_path: PathBuf,
    /// Path to the expanded source file (only in debug mode)
    #[allow(dead_code)]
    expanded_source_path: Option<PathBuf>,
    success: bool,
    error_message: Option<String>,
    typescript_errors: Vec<String>,
    biome_errors: Vec<String>,
}

#[derive(Debug)]
struct BehavioralTestResult {
    name: String,
    passed: bool,
    #[allow(dead_code)]
    rust_result: String,
    #[allow(dead_code)]
    ts_result: String,
    error: Option<String>,
}

#[derive(Debug)]
struct BehavioralTestSuite {
    total: usize,
    passed: usize,
    failed: usize,
    results: Vec<BehavioralTestResult>,
}

impl CompilationResult {
    fn new(
        input_path: PathBuf,
        output_path: PathBuf,
        expanded_source_path: Option<PathBuf>,
    ) -> Self {
        Self {
            input_path,
            output_path,
            expanded_source_path,
            success: false,
            error_message: None,
            typescript_errors: Vec::new(),
            biome_errors: Vec::new(),
        }
    }
}

struct TestRunner {
    config: TestRunnerConfig,
}

impl TestRunner {
    fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let config = TestRunnerConfig::new()?;
        Ok(TestRunner { config })
    }

    fn run(&self) -> Result<(), Box<dyn std::error::Error>> {
        // Validate directories and binary
        self.config.validate_directories()?;

        // Get files to process
        let files = self.config.get_files_to_process()?;

        if self.config.verbose {
            println!("Found {} files to process:", files.len());
            for file in &files {
                println!("  {}", file.display());
            }
            println!();
        }

        // Process each file
        let mut results = Vec::new();
        for file_path in files {
            let result = self.process_file(&file_path)?;
            results.push(result);
        }

        // Print results
        self.print_results(&results);

        // Check if any compilation failed
        let failed_count = results.iter().filter(|r| !r.success).count();
        if failed_count > 0 {
            return Err(format!("{} files failed to compile", failed_count).into());
        }

        // The behavioral suite imports the JavaScript outputs, so it only exercises a JS run.
        if self.config.run_behavioral_tests
            && matches!(self.config.output_format, OutputFormat::JavaScript)
        {
            println!("\n");
            println!("{}", "=".repeat(50));
            println!("Running Behavioral Tests");
            println!("{}", "=".repeat(50));

            match self.run_behavioral_tests() {
                Ok(suite) => {
                    self.print_behavioral_results(&suite);
                    if suite.failed > 0 {
                        return Err(format!("{} behavioral tests failed", suite.failed).into());
                    }
                }
                Err(error) => {
                    return Err(format!("behavioral tests could not run: {error}").into());
                }
            }
        }

        Ok(())
    }

    fn process_file(
        &self,
        input_path: &Path,
    ) -> Result<CompilationResult, Box<dyn std::error::Error>> {
        let base_name = input_path.file_stem().unwrap().to_string_lossy();
        let ext = self.config.output_format.extension();

        // Determine output paths based on debug mode
        let (output_path, expanded_source_path) = if self.config.debug_mode {
            // Debug mode: create a directory for each file
            let file_dir = self.config.outputs_dir.join(base_name.as_ref());
            fs::create_dir_all(&file_dir)?;

            let output = file_dir.join(format!("output.{}", ext));
            let expanded = file_dir.join("source.expanded.rs");
            (output, Some(expanded))
        } else {
            // Flat mode: single file per input
            let output = self
                .config
                .outputs_dir
                .join(format!("{}.{}", base_name, ext));
            (output, None)
        };

        let mut result = CompilationResult::new(
            input_path.to_path_buf(),
            output_path.clone(),
            expanded_source_path.clone(),
        );

        if self.config.verbose {
            println!(
                "Processing: {} → {} ({})",
                input_path.display(),
                output_path.display(),
                self.config.output_format.name()
            );
            if let Some(ref expanded) = expanded_source_path {
                println!("  Expanded source: {}", expanded.display());
            }
        }

        // If debug mode, get the expanded source
        if self.config.debug_mode
            && let Some(ref expanded_path) = expanded_source_path
        {
            // Check if expansion is disabled
            let should_expand = match self.config.expand {
                Some(false) => false,
                _ => true, // Default or explicit --expand
            };

            if should_expand {
                match expand_source(input_path) {
                    Ok(expanded) => {
                        fs::write(expanded_path, expanded)?;
                        if self.config.verbose {
                            println!("  Expanded source written to {}", expanded_path.display());
                        }
                    }
                    Err(e) => {
                        // Expansion failed - just copy the original source
                        if self.config.verbose {
                            println!("  Note: Expansion failed ({}), copying original source", e);
                        }
                        fs::copy(input_path, expanded_path)?;
                    }
                }
            } else {
                // Expansion disabled - just copy the original source
                fs::copy(input_path, expanded_path)?;
            }
        }

        // Run the compiler
        let mut cmd = Command::new(&self.config.rydshift_binary);

        // Add expansion flag if specified
        match self.config.expand {
            Some(true) => {
                cmd.arg("--expand");
            }
            Some(false) => {
                cmd.arg("--no-expand");
            }
            None => {
                // Default: expansion enabled to capture full macro capabilities
                cmd.arg("--expand");
            }
        }

        cmd.arg(input_path).arg(&output_path);

        let output = cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).output()?;

        if output.status.success() {
            // Format the output file with biome first
            self.format_with_biome(&output_path);

            // Check TypeScript compilation unless skipped
            if !self.config.skip_typescript {
                result.typescript_errors = self.check_typescript_compilation(&output_path)?;
            }

            // Check Biome lint unless skipped
            if !self.config.skip_lint {
                result.biome_errors = self.check_biome_lint(&output_path)?;
            }

            // Mark as failed if there are any errors
            let ts_errors = result.typescript_errors.len();
            let biome_errors = result.biome_errors.len();

            if ts_errors == 0 && biome_errors == 0 {
                result.success = true;
            } else {
                result.success = false;
                let mut error_parts = Vec::new();
                if ts_errors > 0 {
                    error_parts.push(format!("{} TypeScript error(s)", ts_errors));
                }
                if biome_errors > 0 {
                    error_parts.push(format!("{} Biome error(s)", biome_errors));
                }
                result.error_message = Some(error_parts.join(", "));
            }
        } else {
            result.success = false;
            result.error_message = Some(String::from_utf8_lossy(&output.stderr).to_string());
        }

        Ok(result)
    }

    fn check_typescript_compilation(
        &self,
        ts_file: &Path,
    ) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let mut errors = Vec::new();

        // Check if tsc is available
        let tsc_output = Command::new("tsc")
            .arg("--noEmit")
            .arg("--skipLibCheck")
            .arg("--strict")
            .arg("--target")
            .arg("ES2022")
            .arg("--moduleResolution")
            .arg("node")
            .arg(ts_file)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output();

        match tsc_output {
            Ok(output) => {
                if !output.status.success() {
                    // tsc outputs errors to stdout, not stderr
                    let stdout = String::from_utf8_lossy(&output.stdout);
                    let stderr = String::from_utf8_lossy(&output.stderr);

                    // Collect errors from both stdout and stderr
                    for line in stdout.lines().chain(stderr.lines()) {
                        if line.contains("error TS") {
                            errors.push(line.to_string());
                        }
                    }
                }
            }
            Err(e) => {
                // tsc not available
                if self.config.verbose {
                    println!(
                        "  Note: tsc not available ({}), skipping TypeScript check",
                        e
                    );
                }
            }
        }

        Ok(errors)
    }

    fn format_with_biome(&self, ts_file: &Path) {
        // Not fatal: the lint step that follows still reports the output's problems.
        match Command::new("biome")
            .arg("format")
            .arg("--write")
            .arg(ts_file)
            .output()
        {
            Ok(output) if output.status.success() => {}
            Ok(output) => eprintln!(
                "biome format failed for {}: {}",
                ts_file.display(),
                String::from_utf8_lossy(&output.stderr).trim()
            ),
            Err(error) => eprintln!("biome format could not run: {error}"),
        }
    }

    fn check_biome_lint(&self, ts_file: &Path) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let mut errors = Vec::new();

        // Run biome lint only (not format check since we already formatted)
        let biome_output = Command::new("biome")
            .arg("lint")
            .arg(ts_file)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output();

        match biome_output {
            Ok(output) => {
                if !output.status.success() {
                    let stdout = String::from_utf8_lossy(&output.stdout);
                    let stderr = String::from_utf8_lossy(&output.stderr);

                    // Collect actual lint error lines
                    for line in stdout.lines().chain(stderr.lines()) {
                        // Skip summary lines, only get actual errors
                        let trimmed = line.trim();
                        if (trimmed.contains("error[") || trimmed.contains("lint/"))
                            && !trimmed.contains("Found")
                            && !trimmed.contains("Some errors")
                        {
                            errors.push(trimmed.to_string());
                        }
                    }
                }
            }
            Err(e) => {
                // biome not available
                if self.config.verbose {
                    println!("  Note: biome not available ({}), skipping lint check", e);
                }
            }
        }

        Ok(errors)
    }

    fn run_behavioral_tests(&self) -> Result<BehavioralTestSuite, Box<dyn std::error::Error>> {
        // Check if the ts-runner directory exists
        if !self.config.ts_runner_dir.exists() {
            return Err(format!(
                "TS runner directory not found: {}",
                self.config.ts_runner_dir.display()
            )
            .into());
        }

        let output = Command::new("deno")
            .arg("run")
            .arg("-A")
            .arg("run-all.ts")
            .current_dir(&self.config.ts_runner_dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        if self.config.verbose {
            println!("TypeScript runner output:\n{}", stdout);
            if !stderr.is_empty() {
                println!("TypeScript runner stderr:\n{}", stderr);
            }
        }

        // Parse the output to extract test results
        let mut results = Vec::new();
        let mut total = 0;
        let mut passed = 0;
        let mut failed = 0;

        // Parse lines looking for test results
        // Format: "Total: X | Passed: Y | Failed: Z"
        let mut current_file = String::new();
        for line in stdout.lines() {
            let line = line.trim();

            // Track current file
            if line.starts_with("Testing:") {
                current_file = line.trim_start_matches("Testing:").trim().to_string();
            }

            // Parse summary line format: "Total: X | Passed: Y | Failed: Z"
            if line.starts_with("Total:") && line.contains("Passed:") && line.contains("Failed:") {
                // Parse format "Total: 7 | Passed: 5 | Failed: 2"
                let mut t = 0;
                let mut p = 0;
                let mut f = 0;

                for part in line.split('|') {
                    let part = part.trim();
                    if part.starts_with("Total:") {
                        if let Ok(n) = part.trim_start_matches("Total:").trim().parse::<usize>() {
                            t = n;
                        }
                    } else if part.starts_with("Passed:") {
                        if let Ok(n) = part.trim_start_matches("Passed:").trim().parse::<usize>() {
                            p = n;
                        }
                    } else if part.starts_with("Failed:")
                        && let Ok(n) = part.trim_start_matches("Failed:").trim().parse::<usize>()
                    {
                        f = n;
                    }
                }

                if t > 0 {
                    let test_passed = f == 0;
                    results.push(BehavioralTestResult {
                        name: current_file.clone(),
                        passed: test_passed,
                        rust_result: format!("{}/{}", p, t),
                        ts_result: format!("{} passed", p),
                        error: if test_passed {
                            None
                        } else {
                            Some(format!("{} test(s) failed", f))
                        },
                    });

                    total += t;
                    passed += p;
                    failed += f;
                }
            }

            // Parse individual test failures (format: "❌ test_name")
            if line.starts_with("❌") && !line.contains("Error") {
                let test_name = line
                    .trim_start_matches("❌")
                    .split_whitespace()
                    .next()
                    .unwrap_or("unknown");
                let full_name = format!("{}::{}", current_file, test_name);
                results.push(BehavioralTestResult {
                    name: full_name,
                    passed: false,
                    rust_result: "expected".to_string(),
                    ts_result: "failed".to_string(),
                    error: Some("Test failed".to_string()),
                });
            }
        }

        // If we couldn't parse output, check exit code
        if results.is_empty() {
            if output.status.success() {
                return Ok(BehavioralTestSuite {
                    total: 0,
                    passed: 0,
                    failed: 0,
                    results: vec![],
                });
            } else {
                return Err(format!(
                    "Behavioral tests failed with no parseable output:\n{}{}",
                    stdout, stderr
                )
                .into());
            }
        }

        Ok(BehavioralTestSuite {
            total,
            passed,
            failed,
            results,
        })
    }

    fn print_behavioral_results(&self, suite: &BehavioralTestSuite) {
        if suite.results.is_empty() {
            println!("No behavioral tests were run.");
            return;
        }

        for result in &suite.results {
            if result.passed {
                println!("✅ {}", result.name);
            } else {
                println!(
                    "❌ {}: {}",
                    result.name,
                    result.error.as_deref().unwrap_or("failed")
                );
            }
        }

        println!("\nBehavioral Test Summary:");
        println!("  Total: {}", suite.total);
        println!("  Passed: {}", suite.passed);
        println!("  Failed: {}", suite.failed);
    }

    fn print_results(&self, results: &[CompilationResult]) {
        println!("\nCompilation Results:");
        println!("{}", "=".repeat(50));

        let mut success_count = 0;
        let mut error_count = 0;

        for result in results {
            let input_name = result.input_path.file_name().unwrap().to_string_lossy();

            if result.success {
                success_count += 1;
                if self.config.debug_mode {
                    // In debug mode, show the directory path
                    let dir_name = result
                        .output_path
                        .parent()
                        .and_then(|p| p.file_name())
                        .map(|n| n.to_string_lossy())
                        .unwrap_or_default();
                    println!("✅ {} → {}/", input_name, dir_name);
                } else {
                    println!(
                        "✅ {} → {}",
                        input_name,
                        result.output_path.file_name().unwrap().to_string_lossy()
                    );
                }
            } else {
                error_count += 1;
                if self.config.debug_mode {
                    let dir_name = result
                        .output_path
                        .parent()
                        .and_then(|p| p.file_name())
                        .map(|n| n.to_string_lossy())
                        .unwrap_or_default();
                    println!(
                        "❌ {} → {}/: {}",
                        input_name,
                        dir_name,
                        result
                            .error_message
                            .as_ref()
                            .unwrap_or(&"Unknown error".to_string())
                    );
                } else {
                    println!(
                        "❌ {} → {}: {}",
                        input_name,
                        result.output_path.file_name().unwrap().to_string_lossy(),
                        result
                            .error_message
                            .as_ref()
                            .unwrap_or(&"Unknown error".to_string())
                    );
                }
                // Show TypeScript errors if present
                if !result.typescript_errors.is_empty() {
                    println!("  TypeScript errors:");
                    for error in &result.typescript_errors {
                        println!("    {}", error);
                    }
                }
                // Show Biome errors if present
                if !result.biome_errors.is_empty() {
                    println!("  Biome errors:");
                    for error in &result.biome_errors {
                        println!("    {}", error);
                    }
                }
            }
        }

        println!("\nSummary:");
        println!("  Successful: {}", success_count);
        println!("  Failed: {}", error_count);
        println!("  Total: {}", results.len());

        if self.config.debug_mode && success_count > 0 {
            println!("\nOutput Structure (debug mode):");
            println!("  {}/", self.config.outputs_dir.display());
            println!("    └── <file_name>/");
            println!(
                "        ├── output.{}",
                self.config.output_format.extension()
            );
            println!("        └── source.expanded.rs");
        }

        if error_count > 0 {
            println!("\nFailed files:");
            for result in results {
                if !result.success {
                    println!("  - {}", result.input_path.display());
                }
            }
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let runner = TestRunner::new()?;
    runner.run()
}
