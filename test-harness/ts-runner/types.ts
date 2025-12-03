/**
 * Type definitions for the test harness
 */

export type ComparisonType =
	| "eq" // Exact string equality
	| "float_eq" // Float with 0.0001 tolerance
	| "bigint_eq" // BigInt comparison
	| "json_eq" // Deep JSON comparison
	| "struct_eq" // Object field comparison (order-independent)
	| "array_eq" // Array comparison
	| "option_eq" // null vs value
	| "result_eq" // {ok, value/error} comparison
	| "console_eq"; // Console output comparison

export type ArgType =
	| "number"
	| "bigint"
	| "string"
	| "boolean"
	| "json"
	| "option_some"
	| "option_none"
	| "result_ok"
	| "result_err"
	| "tagged_enum"
	| "vec"
	| "undefined";

export interface ArgSpec {
	value: string;
	type: ArgType;
}

export interface ExpectedValue {
	value: string;
	type: ArgType;
}

export interface TestCaseDefinition {
	/** Test name, e.g., "add_basic" */
	name: string;

	/** Source module name, e.g., "mathematical_operations" */
	module: string;

	/** Function path, e.g., "add" or "Point.distanceFromOrigin" */
	function: string;

	/** Function arguments */
	args?: ArgSpec[];

	/** Expected return value */
	expected: ExpectedValue;

	/** Comparison strategy */
	comparison: ComparisonType;

	/** Whether this test produces console output */
	expectsConsoleOutput?: boolean;

	/** Expected stdout lines */
	expectedStdout?: string[];

	/** Expected stderr lines */
	expectedStderr?: string[];

	/** Whether the function should panic/throw */
	expectsPanic?: boolean;

	/** Expected panic message substring */
	expectedPanicMessage?: string;

	/** Skip this test on JavaScript side */
	skipJs?: boolean;

	/** Skip this test on Rust side */
	skipRust?: boolean;

	/** Reason for skipping */
	skipReason?: string;
}

export interface TestResult {
	name: string;
	passed: boolean;
	expected: string;
	actual: string;
	error?: string;
	stdout?: string[];
	stderr?: string[];
}

export interface TestSuiteResult {
	total: number;
	passed: number;
	failed: number;
	results: TestResult[];
}

export interface ParityResult {
	name: string;
	rustValue: string;
	jsValue: string;
	rustStdout?: string[];
	jsStdout?: string[];
	rustStderr?: string[];
	jsStderr?: string[];
	match: boolean;
	error?: string;
}

export interface ParitySuiteResult {
	total: number;
	matched: number;
	mismatched: number;
	results: ParityResult[];
}

export interface ModuleTestCases {
	module: string;
	tests: TestCaseDefinition[];
}
