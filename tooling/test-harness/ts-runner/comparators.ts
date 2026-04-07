/**
 * Comparison functions for test result verification.
 *
 * Supports various comparison strategies for different data types
 * to ensure behavioral parity between Rust and JavaScript outputs.
 */

import type { ComparisonType } from "./types";

const FLOAT_TOLERANCE = 0.01; // Use larger tolerance to handle float precision differences

/**
 * Main comparison function that dispatches to specific comparators.
 */
export function compareValues(
	actual: unknown,
	expected: unknown,
	comparison: ComparisonType,
): boolean {
	switch (comparison) {
		case "eq":
			return compareEqual(actual, expected);

		case "float_eq":
			return compareFloatEqual(actual, expected);

		case "bigint_eq":
			return compareBigIntEqual(actual, expected);

		case "json_eq":
			return compareJsonEqual(actual, expected);

		case "struct_eq":
			return compareStructEqual(actual, expected);

		case "array_eq":
			return compareArrayEqual(actual, expected);

		case "option_eq":
			return compareOptionEqual(actual, expected);

		case "result_eq":
			return compareResultEqual(actual, expected);

		case "console_eq":
			return compareConsoleEqual(actual, expected);

		default:
			return compareEqual(actual, expected);
	}
}

/**
 * Exact string equality comparison.
 */
export function compareEqual(actual: unknown, expected: unknown): boolean {
	return String(actual) === String(expected);
}

/**
 * Float comparison with tolerance.
 */
export function compareFloatEqual(actual: unknown, expected: unknown): boolean {
	const actualNum = Number(actual);
	const expectedNum = Number(expected);

	if (Number.isNaN(actualNum) && Number.isNaN(expectedNum)) {
		return true;
	}

	if (Number.isNaN(actualNum) || Number.isNaN(expectedNum)) {
		return false;
	}

	if (!Number.isFinite(actualNum) || !Number.isFinite(expectedNum)) {
		return actualNum === expectedNum;
	}

	return Math.abs(actualNum - expectedNum) < FLOAT_TOLERANCE;
}

/**
 * BigInt comparison.
 */
export function compareBigIntEqual(
	actual: unknown,
	expected: unknown,
): boolean {
	try {
		const actualBigInt =
			typeof actual === "bigint" ? actual : BigInt(String(actual));
		const expectedBigInt =
			typeof expected === "bigint" ? expected : BigInt(String(expected));
		return actualBigInt === expectedBigInt;
	} catch {
		return false;
	}
}

/**
 * Deep JSON comparison via serialization.
 */
export function compareJsonEqual(actual: unknown, expected: unknown): boolean {
	try {
		const actualJson = JSON.stringify(actual, jsonReplacer);
		const expectedJson = JSON.stringify(expected, jsonReplacer);
		return actualJson === expectedJson;
	} catch {
		return false;
	}
}

/**
 * Object/struct comparison (order-independent).
 */
export function compareStructEqual(
	actual: unknown,
	expected: unknown,
): boolean {
	if (typeof actual !== "object" || typeof expected !== "object") {
		return compareEqual(actual, expected);
	}

	if (actual === null || expected === null) {
		return actual === expected;
	}

	const actualObj = actual as Record<string, unknown>;
	const expectedObj = expected as Record<string, unknown>;

	const actualKeys = Object.keys(actualObj).sort();
	const expectedKeys = Object.keys(expectedObj).sort();

	if (actualKeys.length !== expectedKeys.length) {
		return false;
	}

	for (let i = 0; i < actualKeys.length; i++) {
		if (actualKeys[i] !== expectedKeys[i]) {
			return false;
		}
	}

	return actualKeys.every((key) => {
		const comparison = inferComparisonType(actualObj[key]);
		return compareValues(actualObj[key], expectedObj[key], comparison);
	});
}

/**
 * Array comparison with element-wise matching.
 */
export function compareArrayEqual(
	actual: unknown,
	expected: unknown,
): boolean {
	if (!Array.isArray(actual) || !Array.isArray(expected)) {
		return false;
	}

	if (actual.length !== expected.length) {
		return false;
	}

	return actual.every((item, index) => {
		const comparison = inferComparisonType(item);
		return compareValues(item, expected[index], comparison);
	});
}

/**
 * Option (nullable) comparison.
 * None is represented as null/undefined.
 * Some(value) is represented as the value itself.
 */
export function compareOptionEqual(
	actual: unknown,
	expected: unknown,
): boolean {
	const actualIsNone = actual === null || actual === undefined;
	const expectedIsNone = expected === null || expected === undefined;

	if (actualIsNone && expectedIsNone) {
		return true;
	}

	if (actualIsNone !== expectedIsNone) {
		return false;
	}

	const comparison = inferComparisonType(actual);
	return compareValues(actual, expected, comparison);
}

/**
 * Result type comparison.
 * Result is represented as { ok: boolean, value?: T, error?: E }
 */
export function compareResultEqual(
	actual: unknown,
	expected: unknown,
): boolean {
	if (typeof actual !== "object" || typeof expected !== "object") {
		return false;
	}

	if (actual === null || expected === null) {
		return false;
	}

	const actualRes = actual as { ok: boolean; value?: unknown; error?: unknown };
	const expectedRes = expected as {
		ok: boolean;
		value?: unknown;
		error?: unknown;
	};

	if (actualRes.ok !== expectedRes.ok) {
		return false;
	}

	if (actualRes.ok) {
		const comparison = inferComparisonType(actualRes.value);
		return compareValues(actualRes.value, expectedRes.value, comparison);
	} else {
		const comparison = inferComparisonType(actualRes.error);
		return compareValues(actualRes.error, expectedRes.error, comparison);
	}
}

/**
 * Console output comparison.
 * Compares arrays of stdout/stderr lines.
 */
export function compareConsoleEqual(
	actual: unknown,
	expected: unknown,
): boolean {
	if (!Array.isArray(actual) || !Array.isArray(expected)) {
		return false;
	}

	if (actual.length !== expected.length) {
		return false;
	}

	return actual.every((line, index) => String(line) === String(expected[index]));
}

/**
 * Infer the appropriate comparison type based on value type.
 */
export function inferComparisonType(value: unknown): ComparisonType {
	if (value === null || value === undefined) {
		return "option_eq";
	}

	if (typeof value === "bigint") {
		return "bigint_eq";
	}

	if (typeof value === "number") {
		return Number.isInteger(value) ? "eq" : "float_eq";
	}

	if (Array.isArray(value)) {
		return "array_eq";
	}

	if (typeof value === "object") {
		if ("ok" in value && typeof (value as { ok: unknown }).ok === "boolean") {
			return "result_eq";
		}
		return "struct_eq";
	}

	return "eq";
}

/**
 * JSON replacer for BigInt serialization.
 */
function jsonReplacer(_key: string, value: unknown): unknown {
	if (typeof value === "bigint") {
		return value.toString() + "n";
	}
	return value;
}

/**
 * Generate a human-readable diff between two values.
 */
export function generateDiff(actual: unknown, expected: unknown): string {
	const actualStr =
		typeof actual === "object"
			? JSON.stringify(actual, jsonReplacer, 2)
			: String(actual);
	const expectedStr =
		typeof expected === "object"
			? JSON.stringify(expected, jsonReplacer, 2)
			: String(expected);

	return `Expected: ${expectedStr}\nActual:   ${actualStr}`;
}
