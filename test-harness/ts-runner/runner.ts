/**
 * TypeScript Test Runner
 *
 * This module runs tests against the transpiled TypeScript code
 * and compares results with the Rust WASM tests.
 */

import * as path from "node:path";
import * as fs from "node:fs";

// Types
interface TestCaseDefinition {
	name: string;
	function: string;
	args?: string[];
	expected: string;
	comparison: "eq" | "float_eq" | "bigint_eq";
}

interface TestResult {
	name: string;
	passed: boolean;
	expected: string;
	actual: string;
	error?: string;
}

interface TestSuiteResult {
	total: number;
	passed: number;
	failed: number;
	results: TestResult[];
}

// Test case definitions (matching the Rust side)
const testCases: TestCaseDefinition[] = [
	{
		name: "test_bigint_literals",
		function: "testBigintLiterals",
		expected: "9007199254740993",
		comparison: "bigint_eq",
	},
	{
		name: "test_bigint_arithmetic",
		function: "testBigintArithmetic",
		expected: "3000000000000",
		comparison: "bigint_eq",
	},
	{
		name: "test_point_methods",
		function: "testPointMethods",
		expected: "5",
		comparison: "float_eq",
	},
	{
		name: "test_traffic_light_duration",
		function: "testTrafficLight",
		expected: "60",
		comparison: "eq",
	},
	{
		name: "test_drawable_rectangle",
		function: "testDrawableRectangle",
		expected: "50",
		comparison: "float_eq",
	},
	{
		name: "test_module_functions",
		function: "mathUtils.add",
		args: ["10", "20"],
		expected: "30",
		comparison: "eq",
	},
	{
		name: "test_enum_struct_variant",
		function: "processMessage",
		args: ['{ "tag": "Move", "x": 10, "y": 20 }'],
		expected: "Move to (10, 20)",
		comparison: "eq",
	},
];

// Comparison functions
function compare(
	actual: unknown,
	expected: string,
	comparison: string,
): boolean {
	switch (comparison) {
		case "eq":
			return String(actual) === expected;
		case "float_eq":
			return Math.abs(Number(actual) - Number(expected)) < 0.0001;
		case "bigint_eq":
			return BigInt(actual as bigint) === BigInt(expected);
		default:
			return String(actual) === expected;
	}
}

// Get nested function from module
function getFunction(module: Record<string, unknown>, path: string): Function {
	const parts = path.split(".");
	let current: unknown = module;
	for (const part of parts) {
		current = (current as Record<string, unknown>)[part];
	}
	return current as Function;
}

// Parse argument string to actual value
function parseArg(arg: string): unknown {
	// Try to parse as JSON first (for objects)
	if (arg.startsWith("{") || arg.startsWith("[")) {
		try {
			return JSON.parse(arg);
		} catch {
			return arg;
		}
	}
	// Try to parse as number
	if (!Number.isNaN(Number(arg))) {
		return Number(arg);
	}
	return arg;
}

// Run a single test
function runTest(
	module: Record<string, unknown>,
	testCase: TestCaseDefinition,
): TestResult {
	try {
		const fn = getFunction(module, testCase.function);
		if (typeof fn !== "function") {
			return {
				name: testCase.name,
				passed: false,
				expected: testCase.expected,
				actual: "undefined",
				error: `Function ${testCase.function} not found`,
			};
		}

		const args = (testCase.args || []).map(parseArg);
		const result = fn(...args);
		const passed = compare(result, testCase.expected, testCase.comparison);

		return {
			name: testCase.name,
			passed,
			expected: testCase.expected,
			actual: String(result),
			error: passed ? undefined : "Values do not match",
		};
	} catch (error) {
		return {
			name: testCase.name,
			passed: false,
			expected: testCase.expected,
			actual: "error",
			error: error instanceof Error ? error.message : String(error),
		};
	}
}

// Run all TypeScript tests
export async function runTypeScriptTests(
	modulePath: string,
): Promise<TestSuiteResult> {
	const results: TestResult[] = [];

	// Dynamically import the transpiled module
	const absolutePath = path.resolve(modulePath);
	if (!fs.existsSync(absolutePath)) {
		return {
			total: testCases.length,
			passed: 0,
			failed: testCases.length,
			results: testCases.map((tc) => ({
				name: tc.name,
				passed: false,
				expected: tc.expected,
				actual: "error",
				error: `Module not found: ${absolutePath}`,
			})),
		};
	}

	try {
		const module = await import(absolutePath);

		for (const testCase of testCases) {
			results.push(runTest(module, testCase));
		}
	} catch (error) {
		return {
			total: testCases.length,
			passed: 0,
			failed: testCases.length,
			results: testCases.map((tc) => ({
				name: tc.name,
				passed: false,
				expected: tc.expected,
				actual: "error",
				error: `Failed to import module: ${error instanceof Error ? error.message : String(error)}`,
			})),
		};
	}

	const passed = results.filter((r) => r.passed).length;
	const failed = results.filter((r) => !r.passed).length;

	return {
		total: results.length,
		passed,
		failed,
		results,
	};
}

// Compare Rust and TypeScript results
export function compareResults(
	rustResults: TestSuiteResult,
	tsResults: TestSuiteResult,
): {
	allMatch: boolean;
	mismatches: Array<{
		name: string;
		rustValue: string;
		tsValue: string;
	}>;
} {
	const mismatches: Array<{
		name: string;
		rustValue: string;
		tsValue: string;
	}> = [];

	for (const rustResult of rustResults.results) {
		const tsResult = tsResults.results.find((r) => r.name === rustResult.name);
		if (!tsResult) {
			mismatches.push({
				name: rustResult.name,
				rustValue: rustResult.actual,
				tsValue: "NOT_FOUND",
			});
			continue;
		}

		// Compare actual values (not just pass/fail)
		if (rustResult.actual !== tsResult.actual) {
			mismatches.push({
				name: rustResult.name,
				rustValue: rustResult.actual,
				tsValue: tsResult.actual,
			});
		}
	}

	return {
		allMatch: mismatches.length === 0,
		mismatches,
	};
}

// Pretty print results
export function printResults(
	label: string,
	results: TestSuiteResult,
): void {
	console.log(`\n${"=".repeat(60)}`);
	console.log(`${label}`);
	console.log(`${"=".repeat(60)}`);
	console.log(
		`Total: ${results.total} | Passed: ${results.passed} | Failed: ${results.failed}`,
	);
	console.log("-".repeat(60));

	for (const result of results.results) {
		const status = result.passed ? "\u2705" : "\u274C";
		console.log(`${status} ${result.name}`);
		if (!result.passed) {
			console.log(`   Expected: ${result.expected}`);
			console.log(`   Actual:   ${result.actual}`);
			if (result.error) {
				console.log(`   Error:    ${result.error}`);
			}
		}
	}
}

// Main entry point
async function main(): Promise<void> {
	const args = process.argv.slice(2);
	const modulePath =
		args[0] || "../../rust2ts/outputs/advanced_features.ts";

	console.log("Rust2TS Test Harness - TypeScript Runner");
	console.log(`Testing module: ${modulePath}`);

	const tsResults = await runTypeScriptTests(modulePath);
	printResults("TypeScript Test Results", tsResults);

	// Exit with appropriate code
	process.exit(tsResults.failed > 0 ? 1 : 0);
}

main().catch(console.error);
