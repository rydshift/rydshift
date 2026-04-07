#!/usr/bin/env bun
/**
 * Unified test script for rydshift
 *
 * This script:
 * 1. Generates JavaScript from Rust source
 * 2. Generates TypeScript from Rust source
 * 3. Runs parity tests comparing expected vs JS output
 *
 * Usage:
 *   bun scripts/test-all.ts              # Run all steps
 *   bun scripts/test-all.ts --js-only        # Only generate JS
 *   bun scripts/test-all.ts --ts-only        # Only generate TS
 *   bun scripts/test-all.ts --parity-only    # Only run parity tests (skip codegen)
 *   bun scripts/test-all.ts --codegen-only   # Only run codegen (skip parity)
 *   bun scripts/test-all.ts --help           # Show help
 */

import { $ } from "bun";
import * as path from "node:path";

const TOOLING_DIR = path.resolve(import.meta.dirname, "..");
const ROOT_DIR = path.resolve(TOOLING_DIR, "..");
const TS_RUNNER_DIR = path.join(TOOLING_DIR, "test-harness/ts-runner");

interface Config {
	generateJs: boolean;
	generateTs: boolean;
	runParity: boolean;
	verbose: boolean;
}

function parseArgs(): Config {
	const args = process.argv.slice(2);

	if (args.includes("--help") || args.includes("-h")) {
		console.log(`
Rydshift Unified Test Script

Usage:
  bun scripts/test-all.ts [OPTIONS]

Options:
  --js-only         Only generate JavaScript (no TypeScript, no parity)
  --ts-only         Only generate TypeScript (no JavaScript, no parity)
  --parity-only     Only run parity tests (skip code generation)
  --codegen-only    Only run code generation (skip parity tests)
  --verbose, -v     Show verbose output
  --help, -h        Show this help message

Examples:
  bun scripts/test-all.ts                    # Full test suite
  bun scripts/test-all.ts --js-only          # Quick JS generation test
  bun scripts/test-all.ts --parity-only      # Just run parity tests
`);
		process.exit(0);
	}

	const config: Config = {
		generateJs: true,
		generateTs: true,
		runParity: true,
		verbose: args.includes("--verbose") || args.includes("-v"),
	};

	if (args.includes("--js-only")) {
		config.generateTs = false;
		config.runParity = false;
	}

	if (args.includes("--ts-only")) {
		config.generateJs = false;
		config.runParity = false;
	}

	if (args.includes("--parity-only")) {
		config.generateJs = false;
		config.generateTs = false;
	}

	if (args.includes("--codegen-only")) {
		config.runParity = false;
	}

	return config;
}

function printHeader(title: string): void {
	console.log("\n" + "=".repeat(60));
	console.log(`  ${title}`);
	console.log("=".repeat(60) + "\n");
}

function printStep(step: number, total: number, description: string): void {
	console.log(`\n[${step}/${total}] ${description}`);
	console.log("-".repeat(40));
}

async function generateCode(format: "js" | "ts", verbose: boolean): Promise<boolean> {
	const formatName = format === "js" ? "JavaScript" : "TypeScript";
	const flag = format === "js" ? "--js" : "--ts";

	console.log(`Generating ${formatName} from Rust sources...`);

	try {
		// First ensure cargo is built
		await $`cargo build --package rydshift`.cwd(ROOT_DIR).quiet();

		// Run the test runner which generates code (skip behavioral tests since we run parity separately)
		const result = await $`cargo run --bin test-runner -- ${flag} --skip-behavioral`.cwd(ROOT_DIR).nothrow();

		if (verbose || result.exitCode !== 0) {
			console.log(result.stdout.toString());
			if (result.stderr.toString()) {
				console.error(result.stderr.toString());
			}
		}

		if (result.exitCode === 0) {
			console.log(`${formatName} generation completed`);
			return true;
		} else {
			console.error(`${formatName} generation failed with exit code ${result.exitCode}`);
			return false;
		}
	} catch (error) {
		console.error(`Failed to generate ${formatName}:`, error);
		return false;
	}
}

async function runParityTests(verbose: boolean): Promise<boolean> {
	console.log("Running parity tests...");

	try {
		// Run parity tests in JS-only mode (no WASM required)
		const result = await $`bun run-parity.ts --js-only`.cwd(TS_RUNNER_DIR).nothrow();

		console.log(result.stdout.toString());

		if (result.stderr.toString()) {
			console.error(result.stderr.toString());
		}

		return result.exitCode === 0;
	} catch (error) {
		console.error("Parity tests failed:", error);
		return false;
	}
}

async function main(): Promise<void> {
	const config = parseArgs();
	const startTime = Date.now();

	printHeader("Rydshift Test Suite");

	console.log("Configuration:");
	console.log(`  Generate JS:      ${config.generateJs ? "Yes" : "No"}`);
	console.log(`  Generate TS:      ${config.generateTs ? "Yes" : "No"}`);
	console.log(`  Run parity tests: ${config.runParity ? "Yes" : "No"}`);
	console.log(`  Verbose:          ${config.verbose ? "Yes" : "No"}`);

	const steps: Array<{ name: string; run: () => Promise<boolean> }> = [];

	if (config.generateJs) {
		steps.push({
			name: "Generate JavaScript",
			run: () => generateCode("js", config.verbose),
		});
	}

	if (config.generateTs) {
		steps.push({
			name: "Generate TypeScript",
			run: () => generateCode("ts", config.verbose),
		});
	}

	if (config.runParity) {
		steps.push({
			name: "Run Parity Tests",
			run: () => runParityTests(config.verbose),
		});
	}

	if (steps.length === 0) {
		console.log("\nNo steps to run. Use --help for usage information.");
		process.exit(0);
	}

	let passed = 0;
	let failed = 0;

	for (let i = 0; i < steps.length; i++) {
		const step = steps[i];
		printStep(i + 1, steps.length, step.name);

		const success = await step.run();
		if (success) {
			passed++;
			console.log(`\n  Result: PASSED`);
		} else {
			failed++;
			console.log(`\n  Result: FAILED`);
		}
	}

	const elapsed = ((Date.now() - startTime) / 1000).toFixed(2);

	printHeader("Summary");
	console.log(`Steps passed:  ${passed}/${steps.length}`);
	console.log(`Steps failed:  ${failed}/${steps.length}`);
	console.log(`Total time:    ${elapsed}s`);

	if (failed > 0) {
		console.log("\nSome steps failed. Check the output above for details.");
		process.exit(1);
	}

	console.log("\nAll steps completed successfully!");
	process.exit(0);
}

main().catch((error) => {
	console.error("Fatal error:", error);
	process.exit(1);
});
