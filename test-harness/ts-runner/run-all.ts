/**
 * Comprehensive Test Runner
 *
 * This script runs tests against all generated TypeScript files
 * in the outputs directory.
 */

import * as fs from "node:fs";
import * as path from "node:path";
import { runTypeScriptTests, printResults } from "./runner.ts";

// Path relative to test-harness/ts-runner directory
const OUTPUTS_DIR = "../../rust2ts/outputs";

interface FileSummary {
	file: string;
	total: number;
	passed: number;
	failed: number;
	errors: string[];
}

async function main(): Promise<void> {
	console.log("Rust2TS Test Harness - Comprehensive Test Runner\n");

	const outputsPath = path.resolve(import.meta.dirname || __dirname, OUTPUTS_DIR);

	if (!fs.existsSync(outputsPath)) {
		console.error(`Outputs directory not found: ${outputsPath}`);
		process.exit(1);
	}

	const files = fs
		.readdirSync(outputsPath)
		.filter((f) => f.endsWith(".ts"))
		.sort();

	if (files.length === 0) {
		console.log("No TypeScript files found in outputs directory.");
		process.exit(0);
	}

	console.log(`Found ${files.length} TypeScript file(s) to test.\n`);

	const summaries: FileSummary[] = [];
	let totalTests = 0;
	let totalPassed = 0;
	let totalFailed = 0;

	for (const file of files) {
		const filePath = path.join(outputsPath, file);
		console.log(`\nTesting: ${file}`);
		console.log("-".repeat(40));

		try {
			const results = await runTypeScriptTests(filePath);

			totalTests += results.total;
			totalPassed += results.passed;
			totalFailed += results.failed;

			const errors = results.results
				.filter((r) => !r.passed)
				.map((r) => `${r.name}: ${r.error || "mismatch"}`);

			summaries.push({
				file,
				total: results.total,
				passed: results.passed,
				failed: results.failed,
				errors,
			});

			// Print brief results
			const status = results.failed === 0 ? "\u2705" : "\u274C";
			console.log(
				`${status} ${results.passed}/${results.total} tests passed`,
			);

			if (results.failed > 0) {
				for (const result of results.results.filter((r) => !r.passed)) {
					console.log(`  - ${result.name}: ${result.error || "mismatch"}`);
				}
			}
		} catch (error) {
			console.log(
				`\u274C Error: ${error instanceof Error ? error.message : String(error)}`,
			);
			summaries.push({
				file,
				total: 0,
				passed: 0,
				failed: 1,
				errors: [String(error)],
			});
			totalFailed++;
		}
	}

	// Print summary
	console.log("\n" + "=".repeat(60));
	console.log("SUMMARY");
	console.log("=".repeat(60));
	console.log(`Files tested: ${files.length}`);
	console.log(`Total tests: ${totalTests}`);
	console.log(`Passed: ${totalPassed}`);
	console.log(`Failed: ${totalFailed}`);
	console.log("-".repeat(60));

	const failedFiles = summaries.filter((s) => s.failed > 0);
	if (failedFiles.length > 0) {
		console.log("\nFailed files:");
		for (const f of failedFiles) {
			console.log(`  \u274C ${f.file}: ${f.failed} failure(s)`);
			for (const err of f.errors) {
				console.log(`      - ${err}`);
			}
		}
	}

	// Exit with appropriate code
	process.exit(totalFailed > 0 ? 1 : 0);
}

main().catch(console.error);
