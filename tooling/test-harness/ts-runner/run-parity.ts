/**
 * Parity Test Runner
 *
 * Runs tests against both Rust (via WASM) and JavaScript outputs
 * and compares results to ensure behavioral parity.
 */

import * as path from "node:path";
import * as fs from "node:fs";
import type {
	TestCaseDefinition,
	TestResult,
	ParityResult,
	ParitySuiteResult,
} from "./types";
import { runModuleTests, runSingleTest, clearModuleCache } from "./runner";
import {
	allModuleTests,
	getJsOutputPath,
	getTotalTestCount,
} from "../test-cases/index";
import {
	isWasmAvailable,
	loadWasmModule,
	runRustFunction,
	type WasmExecutionResult,
} from "./wasm-loader";

// Convert snake_case to camelCase for Rust function dispatch
function toSnakeCase(str: string): string {
	return str.replace(/([A-Z])/g, "_$1").toLowerCase();
}

/**
 * Run a single test against both Rust and JavaScript
 */
async function runParityTest(
	moduleName: string,
	test: TestCaseDefinition,
	jsModule: Record<string, unknown>,
): Promise<ParityResult> {
	// Skip tests marked for JS skip
	if (test.skipJs) {
		return {
			name: test.name,
			rustValue: "SKIPPED",
			jsValue: "SKIPPED",
			match: true,
			error: test.skipReason || "Skipped",
		};
	}

	// Prepare arguments
	const args = (test.args || []).map((arg) => {
		switch (arg.type) {
			case "number":
				return Number(arg.value);
			case "string":
				return arg.value;
			case "boolean":
				return arg.value === "true";
			case "json":
				return JSON.parse(arg.value);
			case "option_some":
				return JSON.parse(arg.value);
			case "option_none":
				return null;
			case "result_ok":
				return { ok: true, value: JSON.parse(arg.value) };
			case "result_err":
				return { ok: false, error: JSON.parse(arg.value) };
			default:
				try {
					return JSON.parse(arg.value);
				} catch {
					return arg.value;
				}
		}
	});

	// Run Rust test
	let rustResult: WasmExecutionResult;
	let rustValue: string;
	try {
		// Convert camelCase function name to snake_case for Rust
		const rustFunctionName = toSnakeCase(test.function);
		rustResult = await runRustFunction(moduleName, rustFunctionName, args);

		if (rustResult.success) {
			rustValue = formatValue(rustResult.value);
		} else if (rustResult.error?.startsWith("panic:")) {
			rustValue = "panic";
		} else {
			rustValue = `error: ${rustResult.error}`;
		}
	} catch (error) {
		rustValue = `error: ${error instanceof Error ? error.message : String(error)}`;
	}

	// Run JavaScript test
	let jsValue: string;
	try {
		const jsResult = await runSingleTest(jsModule, test);
		if (jsResult.passed) {
			jsValue = jsResult.actual;
		} else if (jsResult.error?.includes("panic")) {
			jsValue = "panic";
		} else {
			jsValue = jsResult.actual;
		}
	} catch (error) {
		jsValue = `error: ${error instanceof Error ? error.message : String(error)}`;
	}

	// Compare results
	const match = compareResults(rustValue, jsValue, test.comparison);

	return {
		name: test.name,
		rustValue,
		jsValue,
		match,
		error: match ? undefined : `Rust: ${rustValue} vs JS: ${jsValue}`,
	};
}

/**
 * Format a value for comparison
 */
function formatValue(value: unknown): string {
	if (value === null) return "null";
	if (value === undefined) return "undefined";
	if (typeof value === "object") return JSON.stringify(value);
	return String(value);
}

/**
 * Compare two result values
 */
function compareResults(
	rustValue: string,
	jsValue: string,
	comparison: string,
): boolean {
	// Handle error cases
	if (rustValue.startsWith("error:") || jsValue.startsWith("error:")) {
		return rustValue === jsValue;
	}

	switch (comparison) {
		case "float_eq": {
			const rustNum = parseFloat(rustValue);
			const jsNum = parseFloat(jsValue);
			// Use tolerance of 0.01 to handle floating point precision differences
			return Math.abs(rustNum - jsNum) < 0.01;
		}
		case "bigint_eq":
			return rustValue === jsValue;
		case "json_eq":
		case "struct_eq":
			try {
				const rustObj = JSON.parse(rustValue);
				const jsObj = JSON.parse(jsValue);
				// Sort keys for consistent comparison (handles different key ordering)
				const sortedStringify = (obj: unknown): string =>
					JSON.stringify(obj, Object.keys(obj as object).sort());
				return sortedStringify(rustObj) === sortedStringify(jsObj);
			} catch {
				return rustValue === jsValue;
			}
		default:
			return rustValue === jsValue;
	}
}

/**
 * Run parity tests for a single module.
 */
async function runModuleParityTests(
	moduleName: string,
	tests: TestCaseDefinition[],
	useWasm: boolean,
): Promise<ParityResult[]> {
	const jsPath = getJsOutputPath(moduleName);
	const absoluteJsPath = path.resolve(
		import.meta.dirname || __dirname,
		jsPath,
	);

	// Check if JS file exists
	if (!fs.existsSync(absoluteJsPath)) {
		return tests.map((test) => ({
			name: test.name,
			rustValue: "N/A",
			jsValue: "error: JS file not found",
			match: false,
			error: `JavaScript output not found: ${jsPath}`,
		}));
	}

	// Load JavaScript module
	let jsModule: Record<string, unknown>;
	try {
		jsModule = await import(absoluteJsPath);
	} catch (error) {
		return tests.map((test) => ({
			name: test.name,
			rustValue: "N/A",
			jsValue: `error: ${error instanceof Error ? error.message : String(error)}`,
			match: false,
			error: `Failed to load JS module: ${error instanceof Error ? error.message : String(error)}`,
		}));
	}

	if (useWasm) {
		// Full parity mode - run both Rust and JS
		const results: ParityResult[] = [];
		for (const test of tests) {
			results.push(await runParityTest(moduleName, test, jsModule));
		}
		return results;
	} else {
		// JavaScript-only mode (fallback)
		const jsResults = await runModuleTests(absoluteJsPath, tests);
		return jsResults.results.map((jsResult) => ({
			name: jsResult.name,
			rustValue: jsResult.expected, // Expected value represents Rust behavior
			jsValue: jsResult.actual,
			jsStdout: jsResult.stdout,
			jsStderr: jsResult.stderr,
			match: jsResult.passed,
			error: jsResult.error,
		}));
	}
}

/**
 * Run all parity tests.
 */
async function runAllParityTests(useWasm: boolean): Promise<{
	results: ParitySuiteResult;
	moduleResults: Map<string, ParityResult[]>;
}> {
	const allResults: ParityResult[] = [];
	const moduleResults = new Map<string, ParityResult[]>();

	console.log("=".repeat(60));
	console.log("Rydshift Parity Test Runner");
	console.log("=".repeat(60));

	if (useWasm) {
		console.log("Mode: DUAL EXECUTION (Rust WASM + JavaScript)");
		try {
			const wasm = await loadWasmModule();
			console.log(`WASM Version: ${wasm.getVersion()}`);
		} catch (error) {
			console.error(
				`Failed to load WASM: ${error instanceof Error ? error.message : String(error)}`,
			);
			console.log("Falling back to JavaScript-only mode...\n");
			useWasm = false;
		}
	} else {
		console.log("Mode: JavaScript-only (WASM not available)");
	}

	console.log(`Total modules: ${allModuleTests.length}`);
	console.log(`Total test cases: ${getTotalTestCount()}`);
	console.log("-".repeat(60));

	for (const { module, tests } of allModuleTests) {
		if (tests.length === 0) {
			console.log(`⏭  Skipping ${module} (no tests defined)`);
			continue;
		}

		console.log(`\n▶  Testing ${module} (${tests.length} tests)...`);

		const results = await runModuleParityTests(module, tests, useWasm);
		allResults.push(...results);
		moduleResults.set(module, results);

		// Print summary for this module
		const passed = results.filter((r) => r.match).length;
		const failed = results.filter((r) => !r.match).length;
		const skipped = results.filter(
			(r) => r.rustValue === "SKIPPED" || r.jsValue === "SKIPPED",
		).length;

		if (failed === 0) {
			const skipMsg = skipped > 0 ? ` (${skipped} skipped)` : "";
			console.log(`   ✅ All ${passed - skipped} tests passed${skipMsg}`);
		} else {
			console.log(`   ❌ ${failed}/${results.length} tests failed`);
			// Print failed tests
			for (const result of results.filter((r) => !r.match)) {
				console.log(`      - ${result.name}`);
				console.log(`        Rust: ${result.rustValue}`);
				console.log(`        JS:   ${result.jsValue}`);
			}
		}
	}

	const matched = allResults.filter((r) => r.match).length;
	const mismatched = allResults.filter((r) => !r.match).length;

	return {
		results: {
			total: allResults.length,
			matched,
			mismatched,
			results: allResults,
		},
		moduleResults,
	};
}

/**
 * Print final summary.
 */
function printSummary(results: ParitySuiteResult, useWasm: boolean): void {
	console.log("\n" + "=".repeat(60));
	console.log("SUMMARY");
	console.log("=".repeat(60));
	console.log(`Mode:         ${useWasm ? "Dual Execution" : "JavaScript Only"}`);
	console.log(`Total tests:  ${results.total}`);
	console.log(`Passed:       ${results.matched} ✅`);
	console.log(`Failed:       ${results.mismatched} ❌`);
	console.log(
		`Pass rate:    ${((results.matched / results.total) * 100).toFixed(1)}%`,
	);
	console.log("=".repeat(60));

	if (results.mismatched > 0) {
		console.log("\nFailed tests:");
		for (const result of results.results.filter((r) => !r.match)) {
			console.log(`  ❌ ${result.name}`);
			if (result.rustValue !== result.jsValue) {
				console.log(`     Rust: ${result.rustValue}`);
				console.log(`     JS:   ${result.jsValue}`);
			}
		}
	}
}

/**
 * Escape special markdown characters.
 */
function escapeMarkdown(text: string): string {
	return text.replace(/([|`*_{}[\]()#+\-.!])/g, "\\$1");
}

/**
 * Generate markdown report for parity test results.
 */
function generateMarkdownReport(
	results: ParitySuiteResult,
	moduleResults: Map<string, ParityResult[]>,
	useWasm: boolean,
): string {
	const timestamp = new Date().toISOString();
	const skipped = results.results.filter(
		(r) => r.rustValue === "SKIPPED" || r.jsValue === "SKIPPED",
	).length;

	let md = `# Rydshift Parity Test Results\n\n`;
	md += `Generated: ${timestamp}\n\n`;
	md += `## Summary\n\n`;
	md += `| Metric | Value |\n`;
	md += `|--------|-------|\n`;
	md += `| Mode | ${useWasm ? "Dual Execution (Rust WASM + JavaScript)" : "JavaScript Only"} |\n`;
	md += `| Total Tests | ${results.total} |\n`;
	md += `| Passed | ${results.matched} ✅ |\n`;
	md += `| Failed | ${results.mismatched} ❌ |\n`;
	md += `| Skipped | ${skipped} ⏭️ |\n`;
	md += `| Pass Rate | ${((results.matched / results.total) * 100).toFixed(1)}% |\n\n`;

	// Module results table
	md += `## Module Results\n\n`;
	md += `| Module | Total | Passed | Failed | Skipped | Status |\n`;
	md += `|--------|-------|--------|--------|---------|--------|\n`;

	for (const [moduleName, tests] of moduleResults) {
		const passed = tests.filter((t) => t.match).length;
		const failed = tests.filter((t) => !t.match).length;
		const moduleSkipped = tests.filter(
			(t) => t.rustValue === "SKIPPED" || t.jsValue === "SKIPPED",
		).length;
		const status =
			failed === 0
				? "✅ Pass"
				: failed === tests.length
					? "❌ Fail"
					: "⚠️ Partial";
		md += `| ${moduleName} | ${tests.length} | ${passed} | ${failed} | ${moduleSkipped} | ${status} |\n`;
	}

	md += `\n## Detailed Failure Report\n\n`;

	// Group failures by module
	for (const [moduleName, tests] of moduleResults) {
		const failures = tests.filter((t) => !t.match && t.rustValue !== "SKIPPED");
		if (failures.length === 0) continue;

		md += `### ${moduleName}\n\n`;
		md += `<details>\n`;
		md += `<summary>${failures.length} failed test(s)</summary>\n\n`;

		for (const failure of failures) {
			md += `#### ❌ ${failure.name}\n\n`;
			md += `| Field | Value |\n`;
			md += `|-------|-------|\n`;
			md += `| Rust | \`${escapeMarkdown(failure.rustValue)}\` |\n`;
			md += `| JavaScript | \`${escapeMarkdown(failure.jsValue)}\` |\n`;
			if (failure.error) {
				md += `| Error | ${escapeMarkdown(failure.error)} |\n`;
			}
			md += `\n`;
		}

		md += `</details>\n\n`;
	}

	// Passing modules
	md += `## Passing Modules\n\n`;
	for (const [moduleName, tests] of moduleResults) {
		const passed = tests.filter((t) => t.match).length;
		const skippedCount = tests.filter(
			(t) => t.rustValue === "SKIPPED" || t.jsValue === "SKIPPED",
		).length;
		if (passed === tests.length) {
			const skipNote = skippedCount > 0 ? ` (${skippedCount} skipped)` : "";
			md += `- ✅ **${moduleName}**: ${passed - skippedCount} tests passed${skipNote}\n`;
		}
	}

	md += `\n---\n\n*Report generated by Rydshift Parity Test Runner*\n`;

	return md;
}

/**
 * Write markdown report to file.
 */
function writeMarkdownReport(
	results: ParitySuiteResult,
	moduleResults: Map<string, ParityResult[]>,
	useWasm: boolean,
): void {
	const reportPath = path.resolve(
		import.meta.dirname || __dirname,
		"../parity-results.md",
	);
	const md = generateMarkdownReport(results, moduleResults, useWasm);
	fs.writeFileSync(reportPath, md);
	console.log(`\nReport written to: ${reportPath}`);
}

/**
 * Run a single module's tests.
 */
async function runSingleModule(
	moduleName: string,
	useWasm: boolean,
): Promise<void> {
	const moduleTests = allModuleTests.find((m) => m.module === moduleName);

	if (!moduleTests) {
		console.error(`Module not found: ${moduleName}`);
		console.log("Available modules:");
		for (const m of allModuleTests) {
			console.log(`  - ${m.module}`);
		}
		process.exit(1);
	}

	console.log(`Running tests for: ${moduleName}`);
	console.log(`Tests: ${moduleTests.tests.length}`);
	console.log(`Mode: ${useWasm ? "Dual Execution" : "JavaScript Only"}`);

	const results = await runModuleParityTests(
		moduleName,
		moduleTests.tests,
		useWasm,
	);

	const passed = results.filter((r) => r.match).length;
	const failed = results.filter((r) => !r.match).length;

	console.log("\n" + "=".repeat(60));
	console.log(`${moduleName} Test Results`);
	console.log("=".repeat(60));
	console.log(`Total: ${results.length} | Passed: ${passed} | Failed: ${failed}`);
	console.log("-".repeat(60));

	for (const result of results) {
		const status = result.match ? "✅" : "❌";
		console.log(`${status} ${result.name}`);
		if (!result.match) {
			console.log(`   Rust: ${result.rustValue}`);
			console.log(`   JS:   ${result.jsValue}`);
			if (result.error) {
				console.log(`   Error: ${result.error}`);
			}
		}
	}

	process.exit(failed > 0 ? 1 : 0);
}

/**
 * List all available modules and test counts.
 */
function listModules(): void {
	console.log("Available test modules:");
	console.log("-".repeat(40));

	let total = 0;
	for (const { module, tests } of allModuleTests) {
		const count = tests.length;
		total += count;
		const status = count > 0 ? "✅" : "⏭ ";
		console.log(`${status} ${module.padEnd(30)} ${count} tests`);
	}

	console.log("-".repeat(40));
	console.log(`Total: ${total} tests across ${allModuleTests.length} modules`);
}

/**
 * Show help message.
 */
function showHelp(): void {
	console.log(`
Rydshift Parity Test Runner

Usage:
  deno run -A run-parity.ts              Run all parity tests
  deno run -A run-parity.ts <module>     Run tests for specific module
  deno run -A run-parity.ts --list       List all modules and test counts
  deno run -A run-parity.ts --help       Show this help

Options:
  -l, --list       List available modules
  -h, --help       Show help message
  --js-only        Run JavaScript tests only (skip WASM)
  --wasm           Force WASM mode (fail if unavailable)

Notes:
  - By default, uses WASM if available, falls back to JS-only mode
  - WASM mode requires 'wasm-pack build --target nodejs' to be run first
  - Parity tests compare Rust WASM output against JavaScript output
`);
}

// Main entry point
async function main(): Promise<void> {
	const args = process.argv.slice(2);

	if (args.includes("--list") || args.includes("-l")) {
		listModules();
		return;
	}

	if (args.includes("--help") || args.includes("-h")) {
		showHelp();
		return;
	}

	// Determine WASM mode
	let useWasm = isWasmAvailable();

	if (args.includes("--js-only")) {
		useWasm = false;
	} else if (args.includes("--wasm")) {
		if (!isWasmAvailable()) {
			console.error(
				"WASM mode requested but WASM module not available.",
			);
			console.error(
				"Run 'wasm-pack build --target nodejs' in test-harness directory.",
			);
			process.exit(1);
		}
		useWasm = true;
	}

	// Filter out flags to get module name
	const moduleArg = args.find((a) => !a.startsWith("-"));

	if (moduleArg) {
		await runSingleModule(moduleArg, useWasm);
		return;
	}

	const { results, moduleResults } = await runAllParityTests(useWasm);
	printSummary(results, useWasm);
	writeMarkdownReport(results, moduleResults, useWasm);
	process.exit(results.mismatched > 0 ? 1 : 0);
}

main().catch((error) => {
	console.error("Fatal error:", error);
	process.exit(1);
});
