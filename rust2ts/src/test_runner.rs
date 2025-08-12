use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use walkdir::WalkDir;

#[derive(Debug)]
struct TestRunnerConfig {
    lib_dir: PathBuf,
    outputs_dir: PathBuf,
    rust2ts_binary: PathBuf,
    verbose: bool,
    check_typescript: bool,
    specific_files: Option<Vec<String>>,
}

impl TestRunnerConfig {
    fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let args: Vec<String> = env::args().collect();
        let mut verbose = false;
        let mut check_typescript = false;
        let mut specific_files = None;

        // Parse command line arguments
        for arg in &args[1..] {
            match arg.as_str() {
                "--verbose" | "-v" => verbose = true,
                "--check-ts" | "--typescript" => check_typescript = true,
                "--help" | "-h" => {
                    println!("Usage: test-runner [OPTIONS] [FILES...]");
                    println!();
                    println!("Options:");
                    println!("  --verbose, -v           Enable verbose output");
                    println!("  --check-ts, --typescript Check TypeScript compilation");
                    println!("  --help, -h              Show this help message");
                    println!();
                    println!("Arguments:");
                    println!(
                        "  FILES...                Specific .rs files to process (default: all)"
                    );
                    println!();
                    println!("Examples:");
                    println!("  test-runner                    # Process all files");
                    println!("  test-runner if_let_patterns.rs # Process specific file");
                    println!("  test-runner -v --check-ts      # Verbose with TS checking");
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

        let lib_dir = base_dir.join("rust2ts").join("src").join("lib");
        let outputs_dir = base_dir.join("rust2ts").join("outputs");

        // Try multiple possible locations for the rust2ts binary
        let rust2ts_binary = Self::find_rust2ts_binary(&base_dir)?;

        if verbose {
            println!("Lib directory: {}", lib_dir.display());
            println!("Outputs directory: {}", outputs_dir.display());
            println!("Rust2TS binary: {}", rust2ts_binary.display());
        }

        Ok(TestRunnerConfig {
            lib_dir,
            outputs_dir,
            rust2ts_binary,
            verbose,
            check_typescript,
            specific_files,
        })
    }

    fn find_base_directory() -> Result<PathBuf, Box<dyn std::error::Error>> {
        // Try multiple approaches to find the workspace root
        let current_dir = env::current_dir()?;

        // Approach 1: Look for rust2ts directory in current directory
        if current_dir.join("rust2ts").exists() {
            return Ok(current_dir);
        }

        // Approach 2: Look for rust2ts directory in parent directories
        let mut dir = current_dir.clone();
        while let Some(parent) = dir.parent() {
            if parent.join("rust2ts").exists() {
                return Ok(parent.to_path_buf());
            }
            dir = parent.to_path_buf();
        }

        // Approach 3: Try relative to the binary location
        if let Ok(exe_path) = env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                // Go up to target/debug and then to workspace root
                if let Some(target_dir) = exe_dir.parent() {
                    if let Some(workspace_root) = target_dir.parent() {
                        if workspace_root.join("rust2ts").exists() {
                            return Ok(workspace_root.to_path_buf());
                        }
                    }
                }
            }
        }

        Err("Could not find workspace root directory containing rust2ts/".into())
    }

    fn find_rust2ts_binary(base_dir: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
        let possible_paths = vec![
            base_dir.join("target").join("debug").join("rust2ts"),
            base_dir
                .join("rust2ts")
                .join("target")
                .join("debug")
                .join("rust2ts"),
            base_dir.join("target").join("release").join("rust2ts"),
            base_dir
                .join("rust2ts")
                .join("target")
                .join("release")
                .join("rust2ts"),
        ];

        for path in possible_paths {
            if path.exists() {
                return Ok(path);
            }
        }

        Err("Could not find rust2ts binary. Try running 'cargo build' first.".into())
    }

    fn validate_directories(&self) -> Result<(), Box<dyn std::error::Error>> {
        if !self.lib_dir.exists() {
            return Err(format!("Lib directory does not exist: {}", self.lib_dir.display()).into());
        }

        if !self.rust2ts_binary.exists() {
            return Err(format!(
                "Rust2TS binary does not exist: {}",
                self.rust2ts_binary.display()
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
                    && path.extension().map_or(false, |ext| ext == "rs")
                    && path.file_name().map_or(false, |name| name != "mod.rs")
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
    success: bool,
    error_message: Option<String>,
    typescript_errors: Vec<String>,
}

impl CompilationResult {
    fn new(input_path: PathBuf, output_path: PathBuf) -> Self {
        Self {
            input_path,
            output_path,
            success: false,
            error_message: None,
            typescript_errors: Vec::new(),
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

        Ok(())
    }

    fn process_file(
        &self,
        input_path: &Path,
    ) -> Result<CompilationResult, Box<dyn std::error::Error>> {
        let base_name = input_path.file_stem().unwrap().to_string_lossy();
        let output_path = self.config.outputs_dir.join(format!("{}.ts", base_name));

        let mut result = CompilationResult::new(input_path.to_path_buf(), output_path.clone());

        if self.config.verbose {
            println!(
                "Processing: {} → {}",
                input_path.display(),
                output_path.display()
            );
        }

        // Run the compiler
        let output = Command::new(&self.config.rust2ts_binary)
            .arg(input_path)
            .arg(&output_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()?;

        if output.status.success() {
            result.success = true;

            // Check TypeScript compilation if requested
            if self.config.check_typescript {
                result.typescript_errors = self.check_typescript_compilation(&output_path)?;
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
            .arg(ts_file)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output();

        match tsc_output {
            Ok(output) => {
                if !output.status.success() {
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    for line in stderr.lines() {
                        if line.contains("error") {
                            errors.push(line.to_string());
                        }
                    }
                }
            }
            Err(_) => {
                // tsc not available, skip TypeScript checking
                if self.config.verbose {
                    println!("  Note: tsc not available, skipping TypeScript compilation check");
                }
            }
        }

        Ok(errors)
    }

    fn print_results(&self, results: &[CompilationResult]) {
        println!("\nCompilation Results:");
        println!("{}", "=".repeat(50));

        let mut success_count = 0;
        let mut error_count = 0;

        for result in results {
            if result.success {
                success_count += 1;
                print!(
                    "✅ {} → {}",
                    result.input_path.file_name().unwrap().to_string_lossy(),
                    result.output_path.file_name().unwrap().to_string_lossy()
                );

                if !result.typescript_errors.is_empty() {
                    println!(" (⚠️  {} TS errors)", result.typescript_errors.len());
                    if self.config.verbose {
                        for error in &result.typescript_errors {
                            println!("    {}", error);
                        }
                    }
                } else {
                    println!();
                }
            } else {
                error_count += 1;
                println!(
                    "❌ {}: {}",
                    result.input_path.file_name().unwrap().to_string_lossy(),
                    result
                        .error_message
                        .as_ref()
                        .unwrap_or(&"Unknown error".to_string())
                );
            }
        }

        println!("\nSummary:");
        println!("  Successful: {}", success_count);
        println!("  Failed: {}", error_count);
        println!("  Total: {}", results.len());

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
