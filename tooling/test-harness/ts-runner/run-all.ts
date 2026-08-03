/**
 * Comprehensive Test Runner
 *
 * This script runs tests against all generated JavaScript files
 * in the outputs directory using the new test infrastructure.
 */

import * as fs from "node:fs";
import * as path from "node:path";
import { runModuleTests, printResults } from "./runner";
import type { TestSuiteResult, TestResult } from "./types";
import {
	allModuleTests,
	getJsOutputPath,
	getModuleTests,
	getTotalTestCount,
} from "../test-cases/index";

// Path relative to test-harness/ts-runner directory
const OUTPUTS_DIR = "../../../rydshift/outputs/javascript";

interface FileSummary {
	file: string;
	module: string;
	total: number;
	passed: number;
	failed: number;
	skipped: number;
	errors: string[];
	results: TestResult[];
}

// Report output path
const REPORT_PATH = path.resolve(
	import.meta.dirname || __dirname,
	"../test-results.md",
);

/**
 * Run tests using the new test case registry.
 */
async function runWithRegistry(): Promise<void> {
	console.log("Rydshift Test Harness - Comprehensive Test Runner");
	console.log("Using test case registry\n");
	console.log(`Total modules: ${allModuleTests.length}`);
	console.log(`Total test cases: ${getTotalTestCount()}\n`);

	const summaries: FileSummary[] = [];
	let totalTests = 0;
	let totalPassed = 0;
	let totalFailed = 0;
	let totalSkipped = 0;

	for (const { module, tests } of allModuleTests) {
		if (tests.length === 0) {
			console.log(`\u23ED  Skipping ${module} (no tests defined)`);
			continue;
		}

		const jsPath = path.resolve(
			import.meta.dirname || __dirname,
			getJsOutputPath(module),
		);

		if (!fs.existsSync(jsPath)) {
			console.log(`\u26A0  ${module}: JavaScript output not found`);
			summaries.push({
				file: `${module}.js`,
				module,
				total: tests.length,
				passed: 0,
				failed: tests.length,
				skipped: 0,
				errors: ["JavaScript output file not found"],
				results: tests.map((t) => ({
					name: t.name,
					passed: false,
					expected: t.expected.value,
					actual: "error",
					error: "JavaScript output file not found",
				})),
			});
			totalFailed += tests.length;
			continue;
		}

		console.log(`\n\u25B6  Testing ${module} (${tests.length} tests)...`);

		try {
			const results = await runModuleTests(jsPath, tests);

			const skipped = results.results.filter(
				(r) => r.actual === "SKIPPED",
			).length;
			const actualPassed = results.passed - skipped; // Skipped tests are marked as passed
			const actualFailed = results.failed;

			totalTests += results.total;
			totalPassed += actualPassed;
			totalFailed += actualFailed;
			totalSkipped += skipped;

			const errors = results.results
				.filter((r) => !r.passed && r.actual !== "SKIPPED")
				.map((r) => `${r.name}: ${r.error || "mismatch"}`);

			summaries.push({
				file: `${module}.js`,
				module,
				total: results.total,
				passed: actualPassed,
				failed: actualFailed,
				skipped,
				errors,
				results: results.results,
			});

			// Print brief results
			if (actualFailed === 0) {
				const skipMsg = skipped > 0 ? ` (${skipped} skipped)` : "";
				console.log(`   \u2705 ${actualPassed}/${results.total} passed${skipMsg}`);
			} else {
				console.log(
					`   \u274C ${actualFailed} failed, ${actualPassed} passed`,
				);
				for (const result of results.results.filter(
					(r) => !r.passed && r.actual !== "SKIPPED",
				)) {
					console.log(`      - ${result.name}`);
					console.log(`        Expected: ${result.expected}`);
					console.log(`        Actual:   ${result.actual}`);
				}
			}
		} catch (error) {
			const errorMsg = error instanceof Error ? error.message : String(error);
			console.log(`   \u274C Error: ${errorMsg}`);
			summaries.push({
				file: `${module}.js`,
				module,
				total: tests.length,
				passed: 0,
				failed: tests.length,
				skipped: 0,
				errors: [errorMsg],
				results: tests.map((t) => ({
					name: t.name,
					passed: false,
					expected: t.expected.value,
					actual: "error",
					error: errorMsg,
				})),
			});
			totalFailed += tests.length;
		}
	}

	// Print summary
	printSummary(summaries, totalTests, totalPassed, totalFailed, totalSkipped);

	// Generate markdown report
	generateMarkdownReport(
		summaries,
		totalTests,
		totalPassed,
		totalFailed,
		totalSkipped,
	);

	process.exit(totalFailed > 0 ? 1 : 0);
}

/**
 * Generate a detailed markdown report of test results.
 */
function generateMarkdownReport(
	summaries: FileSummary[],
	totalTests: number,
	totalPassed: number,
	totalFailed: number,
	totalSkipped: number,
): void {
	const timestamp = new Date().toISOString();
	const passRate =
		totalTests > 0
			? ((totalPassed / (totalTests - totalSkipped)) * 100).toFixed(1)
			: "0";

	let md = `# Rydshift Test Results

Generated: ${timestamp}

## Summary

| Metric | Value |
|--------|-------|
| Total Tests | ${totalTests} |
| Passed | ${totalPassed} ✅ |
| Failed | ${totalFailed} ❌ |
| Skipped | ${totalSkipped} ⏭️ |
| Pass Rate | ${passRate}% |

## Module Results

`;

	// Add module summary table
	md += `| Module | Total | Passed | Failed | Skipped | Status |
|--------|-------|--------|--------|---------|--------|
`;

	for (const summary of summaries) {
		const status =
			summary.failed === 0
				? "✅ Pass"
				: summary.passed === 0
					? "❌ Fail"
					: "⚠️ Partial";
		md += `| ${summary.module} | ${summary.total} | ${summary.passed} | ${summary.failed} | ${summary.skipped} | ${status} |\n`;
	}

	// Add detailed failure information
	const failedModules = summaries.filter((s) => s.failed > 0);

	if (failedModules.length > 0) {
		md += `\n## Detailed Failure Report\n\n`;

		for (const summary of failedModules) {
			md += `### ${summary.module}\n\n`;
			md += `**File:** \`${summary.file}\`\n\n`;

			const failedTests = summary.results.filter(
				(r) => !r.passed && r.actual !== "SKIPPED",
			);

			if (failedTests.length > 0) {
				md += `<details>\n<summary>${failedTests.length} failed test(s)</summary>\n\n`;

				for (const test of failedTests) {
					md += `#### ❌ ${test.name}\n\n`;
					md += `| Field | Value |\n`;
					md += `|-------|-------|\n`;
					md += `| Expected | \`${escapeMarkdown(test.expected)}\` |\n`;
					md += `| Actual | \`${escapeMarkdown(test.actual)}\` |\n`;

					if (test.error) {
						md += `| Error | ${escapeMarkdown(test.error)} |\n`;
					}

					if (test.stdout && test.stdout.length > 0) {
						md += `\n**Captured stdout:**\n\`\`\`\n${test.stdout.join("\n")}\n\`\`\`\n`;
					}

					if (test.stderr && test.stderr.length > 0) {
						md += `\n**Captured stderr:**\n\`\`\`\n${test.stderr.join("\n")}\n\`\`\`\n`;
					}

					md += `\n`;
				}

				md += `</details>\n\n`;
			}
		}
	}

	// Add passed modules section
	const passedModules = summaries.filter(
		(s) => s.failed === 0 && s.passed > 0,
	);

	if (passedModules.length > 0) {
		md += `## Passing Modules\n\n`;

		for (const summary of passedModules) {
			const skipNote =
				summary.skipped > 0 ? ` (${summary.skipped} skipped)` : "";
			md += `- ✅ **${summary.module}**: ${summary.passed} tests passed${skipNote}\n`;
		}

		md += `\n`;
	}

	// Add skipped tests section
	const skippedTests: { module: string; test: TestResult }[] = [];
	for (const summary of summaries) {
		for (const result of summary.results) {
			if (result.actual === "SKIPPED") {
				skippedTests.push({ module: summary.module, test: result });
			}
		}
	}

	if (skippedTests.length > 0) {
		md += `## Skipped Tests\n\n`;
		md += `| Module | Test | Reason |\n`;
		md += `|--------|------|--------|\n`;

		for (const { module, test } of skippedTests) {
			md += `| ${module} | ${test.name} | ${test.error || "Skipped"} |\n`;
		}

		md += `\n`;
	}

	// Add test categories breakdown
	md += `## Test Categories\n\n`;
	md += `| Category | Description |\n`;
	md += `|----------|-------------|\n`;
	md += `| mathematical_operations | Basic arithmetic, math functions |\n`;
	md += `| option_types | Option<T> handling (Some/None) |\n`;
	md += `| result_types | Result<T, E> handling (Ok/Err) |\n`;
	md += `| match_expressions | Pattern matching, guards, ranges |\n`;
	md += `| shadowing_test | Variable shadowing semantics |\n`;
	md += `| console_test | println!/eprintln! output |\n`;
	md += `| advanced_features | BigInt, statics, traits, enums |\n`;

	md += `\n---\n\n`;
	md += `*Report generated by Rydshift Test Harness*\n`;

	// Write the report
	fs.writeFileSync(REPORT_PATH, md);
	console.log(`\n📄 Detailed report written to: ${REPORT_PATH}`);
}

/**
 * Escape special markdown characters in strings.
 */
function escapeMarkdown(text: string): string {
	return text
		.replace(/\|/g, "\\|")
		.replace(/`/g, "\\`")
		.replace(/\n/g, " ")
		.slice(0, 200); // Truncate very long strings
}

/**
 * Run tests by scanning the outputs directory (legacy mode).
 */
async function runLegacyMode(): Promise<void> {
	console.log("Rydshift Test Harness - Legacy Mode\n");

	const outputsPath = path.resolve(
		import.meta.dirname || __dirname,
		OUTPUTS_DIR,
	);

	if (!fs.existsSync(outputsPath)) {
		console.error(`Outputs directory not found: ${outputsPath}`);
		process.exit(1);
	}

	const files = fs
		.readdirSync(outputsPath)
		.filter((f) => f.endsWith(".js"))
		.sort();

	if (files.length === 0) {
		console.log("No JavaScript files found in outputs directory.");
		process.exit(0);
	}

	console.log(`Found ${files.length} JavaScript file(s).\n`);

	for (const file of files) {
		const moduleName = file.replace(".js", "");
		const tests = getModuleTests(moduleName);

		if (tests.length === 0) {
			console.log(`\u23ED  ${file}: No tests defined`);
		} else {
			console.log(`\u2705 ${file}: ${tests.length} tests available`);
		}
	}

	console.log("\nRun with --registry to execute tests using the test registry.");
}

/**
 * Print summary of all test runs.
 */
function printSummary(
	summaries: FileSummary[],
	totalTests: number,
	totalPassed: number,
	totalFailed: number,
	totalSkipped: number,
): void {
	console.log("\n" + "=".repeat(60));
	console.log("SUMMARY");
	console.log("=".repeat(60));
	console.log(`Modules tested: ${summaries.length}`);
	console.log(`Total tests:    ${totalTests}`);
	console.log(`Passed:         ${totalPassed} \u2705`);
	console.log(`Failed:         ${totalFailed} \u274C`);
	console.log(`Skipped:        ${totalSkipped} \u23ED`);
	console.log(
		`Pass rate:      ${totalTests > 0 ? ((totalPassed / (totalTests - totalSkipped)) * 100).toFixed(1) : 0}%`,
	);
	console.log("-".repeat(60));

	const failedModules = summaries.filter((s) => s.failed > 0);
	if (failedModules.length > 0) {
		console.log("\nModules with failures:");
		for (const f of failedModules) {
			console.log(`  \u274C ${f.module}: ${f.failed} failure(s)`);
			for (const err of f.errors.slice(0, 5)) {
				console.log(`      - ${err}`);
			}
			if (f.errors.length > 5) {
				console.log(`      ... and ${f.errors.length - 5} more`);
			}
		}
	}

	const passedModules = summaries.filter((s) => s.failed === 0 && s.passed > 0);
	if (passedModules.length > 0) {
		console.log("\nModules passing all tests:");
		for (const f of passedModules) {
			const skipMsg = f.skipped > 0 ? ` (${f.skipped} skipped)` : "";
			console.log(`  \u2705 ${f.module}: ${f.passed} passed${skipMsg}`);
		}
	}
}

/**
 * Show help message.
 */
function showHelp(): void {
	console.log(`
Rydshift Test Harness - Comprehensive Test Runner

Usage:
  deno run -A run-all.ts                Run all tests using registry
  deno run -A run-all.ts --legacy       Scan outputs directory (legacy mode)
  deno run -A run-all.ts --list         List all modules and test counts
  deno run -A run-all.ts --help         Show this help

Options:
  --legacy      Run in legacy mode (scan directory)
  --list, -l    List available modules
  --help, -h    Show help message
`);
}

/**
 * List all modules.
 */
function listModules(): void {
	console.log("Available test modules:");
	console.log("-".repeat(50));

	let total = 0;
	for (const { module, tests } of allModuleTests) {
		const count = tests.length;
		total += count;
		const status = count > 0 ? "\u2705" : "\u23ED ";
		console.log(`${status} ${module.padEnd(35)} ${count} tests`);
	}

	console.log("-".repeat(50));
	console.log(`Total: ${total} tests across ${allModuleTests.length} modules`);
}

// Main entry point
async function main(): Promise<void> {
	const args = process.argv.slice(2);

	if (args.includes("--help") || args.includes("-h")) {
		showHelp();
		return;
	}

	if (args.includes("--list") || args.includes("-l")) {
		listModules();
		return;
	}

	if (args.includes("--legacy")) {
		await runLegacyMode();
		return;
	}

	// Default: run with registry
	await runWithRegistry();
}

main().catch((error) => {
	console.error("Fatal error:", error);
	process.exit(1);
});
