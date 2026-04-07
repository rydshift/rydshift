/**
 * TypeScript Test Runner
 *
 * This module runs tests against the transpiled JavaScript code
 * and compares results with the Rust WASM tests.
 */

import * as path from "node:path";
import * as fs from "node:fs";
import type {
	TestCaseDefinition,
	TestResult,
	TestSuiteResult,
	ArgSpec,
	ExpectedValue,
} from "./types";
import { ConsoleCapture } from "./console-capture";
import { compareValues, generateDiff } from "./comparators";

// Module cache for dynamic imports
const moduleCache = new Map<string, Record<string, unknown>>();

/**
 * Load a module dynamically with caching.
 */
async function loadModule(
	modulePath: string,
): Promise<Record<string, unknown>> {
	const absolutePath = path.resolve(modulePath);

	if (moduleCache.has(absolutePath)) {
		return moduleCache.get(absolutePath)!;
	}

	if (!fs.existsSync(absolutePath)) {
		throw new Error(`Module not found: ${absolutePath}`);
	}

	const module = await import(absolutePath);
	moduleCache.set(absolutePath, module);
	return module;
}

/**
 * Clear the module cache (useful for testing).
 */
export function clearModuleCache(): void {
	moduleCache.clear();
}

/**
 * Get nested function from module by path (e.g., "mathUtils.add").
 */
function getFunction(
	module: Record<string, unknown>,
	functionPath: string,
): Function {
	const parts = functionPath.split(".");
	let current: unknown = module;

	for (const part of parts) {
		if (current === null || current === undefined) {
			throw new Error(`Cannot access ${part} on ${current}`);
		}
		current = (current as Record<string, unknown>)[part];
	}

	if (typeof current !== "function") {
		throw new Error(`${functionPath} is not a function`);
	}

	return current as Function;
}

/**
 * Parse an argument specification to its runtime value.
 */
function parseArg(arg: ArgSpec): unknown {
	switch (arg.type) {
		case "number":
			return Number(arg.value);

		case "bigint":
			return BigInt(arg.value);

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

		case "tagged_enum":
			return JSON.parse(arg.value);

		case "vec":
			return JSON.parse(arg.value);

		case "undefined":
			return undefined;

		default:
			// Try JSON parse, fall back to string
			try {
				if (arg.value.startsWith("{") || arg.value.startsWith("[")) {
					return JSON.parse(arg.value);
				}
				if (!Number.isNaN(Number(arg.value))) {
					return Number(arg.value);
				}
			} catch {
				// Fall through to return as string
			}
			return arg.value;
	}
}

/**
 * Parse an expected value specification to its runtime value.
 */
function parseExpected(expected: ExpectedValue): unknown {
	switch (expected.type) {
		case "number":
			return Number(expected.value);

		case "bigint":
			return BigInt(expected.value);

		case "boolean":
			return expected.value === "true";

		case "json":
			return JSON.parse(expected.value);

		case "undefined":
			return undefined;

		case "option_none":
			return null;

		case "option_some":
			return JSON.parse(expected.value);

		case "result_ok":
			return { ok: true, value: JSON.parse(expected.value) };

		case "result_err":
			return { ok: false, error: JSON.parse(expected.value) };

		default:
			return expected.value;
	}
}

/**
 * Run a single test case.
 */
export async function runSingleTest(
	module: Record<string, unknown>,
	testCase: TestCaseDefinition,
): Promise<TestResult> {
	const consoleCapture = new ConsoleCapture();

	try {
		// Skip if marked
		if (testCase.skipJs) {
			return {
				name: testCase.name,
				passed: true,
				expected: testCase.expected.value,
				actual: "SKIPPED",
				error: testCase.skipReason || "Skipped",
			};
		}

		const fn = getFunction(module, testCase.function);
		const args = (testCase.args || []).map(parseArg);

		// Start console capture if needed
		if (testCase.expectsConsoleOutput) {
			consoleCapture.start();
		}

		let result: unknown;
		let error: Error | undefined;

		try {
			result = fn(...args);
			if (result instanceof Promise) {
				result = await result;
			}
		} catch (e) {
			error = e instanceof Error ? e : new Error(String(e));
		}

		const capturedOutput = consoleCapture.stop();

		// Handle panic tests
		if (testCase.expectsPanic) {
			if (error) {
				const panicMatches =
					!testCase.expectedPanicMessage ||
					error.message.includes(testCase.expectedPanicMessage);
				return {
					name: testCase.name,
					passed: panicMatches,
					expected: testCase.expectedPanicMessage || "panic",
					actual: error.message,
					error: panicMatches ? undefined : "Panic message mismatch",
				};
			}
			return {
				name: testCase.name,
				passed: false,
				expected: "panic",
				actual: String(result),
				error: "Expected panic but function succeeded",
			};
		}

		// Handle unexpected errors
		if (error) {
			return {
				name: testCase.name,
				passed: false,
				expected: testCase.expected.value,
				actual: "error",
				error: error.message,
			};
		}

		// Handle console output tests
		if (testCase.expectsConsoleOutput) {
			const expectedStdout = testCase.expectedStdout || [];
			const expectedStderr = testCase.expectedStderr || [];

			const stdoutMatches =
				JSON.stringify(capturedOutput.stdout) ===
				JSON.stringify(expectedStdout);
			const stderrMatches =
				JSON.stringify(capturedOutput.stderr) ===
				JSON.stringify(expectedStderr);

			return {
				name: testCase.name,
				passed: stdoutMatches && stderrMatches,
				expected: JSON.stringify({
					stdout: expectedStdout,
					stderr: expectedStderr,
				}),
				actual: JSON.stringify({
					stdout: capturedOutput.stdout,
					stderr: capturedOutput.stderr,
				}),
				error:
					stdoutMatches && stderrMatches ? undefined : "Console output mismatch",
				stdout: capturedOutput.stdout,
				stderr: capturedOutput.stderr,
			};
		}

		// Standard value comparison
		const expected = parseExpected(testCase.expected);
		const passed = compareValues(result, expected, testCase.comparison);

		// Properly format values for display (use JSON.stringify for objects)
		const formatForDisplay = (value: unknown): string => {
			if (value === null) return "null";
			if (value === undefined) return "undefined";
			if (typeof value === "object") return JSON.stringify(value);
			return String(value);
		};

		return {
			name: testCase.name,
			passed,
			expected: formatForDisplay(expected),
			actual: formatForDisplay(result),
			error: passed ? undefined : generateDiff(result, expected),
		};
	} catch (error) {
		consoleCapture.stop();
		return {
			name: testCase.name,
			passed: false,
			expected: testCase.expected.value,
			actual: "error",
			error: error instanceof Error ? error.message : String(error),
		};
	}
}

/**
 * Run all tests for a module.
 */
export async function runModuleTests(
	modulePath: string,
	testCases: TestCaseDefinition[],
): Promise<TestSuiteResult> {
	const results: TestResult[] = [];

	try {
		const module = await loadModule(modulePath);

		for (const testCase of testCases) {
			results.push(await runSingleTest(module, testCase));
		}
	} catch (error) {
		// Module load failed - mark all tests as failed
		return {
			total: testCases.length,
			passed: 0,
			failed: testCases.length,
			results: testCases.map((tc) => ({
				name: tc.name,
				passed: false,
				expected: tc.expected.value,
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

/**
 * Pretty print test results.
 */
export function printResults(label: string, results: TestSuiteResult): void {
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

// =============================================================================
// Legacy compatibility - for backward compat with existing test definitions
// =============================================================================

interface LegacyTestCase {
	name: string;
	function: string;
	args?: string[];
	expected: string;
	comparison: "eq" | "float_eq" | "bigint_eq";
}

/**
 * Convert legacy test case format to new format.
 */
function convertLegacyTestCase(
	legacy: LegacyTestCase,
	moduleName: string,
): TestCaseDefinition {
	return {
		name: legacy.name,
		module: moduleName,
		function: legacy.function,
		args: legacy.args?.map((arg) => ({
			value: arg,
			type: "json" as const,
		})),
		expected: {
			value: legacy.expected,
			type: "string" as const,
		},
		comparison: legacy.comparison,
	};
}

// Legacy test cases for advanced_features (for backward compatibility)
const legacyTestCases: LegacyTestCase[] = [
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

/**
 * Legacy function for running TypeScript tests.
 * Kept for backward compatibility.
 */
export async function runTypeScriptTests(
	modulePath: string,
): Promise<TestSuiteResult> {
	const testCases = legacyTestCases.map((tc) =>
		convertLegacyTestCase(tc, "advanced_features"),
	);
	return runModuleTests(modulePath, testCases);
}

/**
 * Compare Rust and TypeScript results.
 */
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

// Main entry point - only runs when executed directly
async function main(): Promise<void> {
	const args = process.argv.slice(2);
	const modulePath = args[0] || "../../../rydshift/outputs/advanced_features.js";

	console.log("Rydshift Test Harness - TypeScript Runner");
	console.log(`Testing module: ${modulePath}`);

	const tsResults = await runTypeScriptTests(modulePath);
	printResults("TypeScript Test Results", tsResults);

	process.exit(tsResults.failed > 0 ? 1 : 0);
}

// Only run main when this file is executed directly (not imported)
if (import.meta.main) {
	main().catch(console.error);
}
