/**
 * Test cases for test_macros module
 *
 * Tests panic!, assert!, dbg!, and unreachable! macros.
 */

import type { TestCaseDefinition } from "../ts-runner/types";

export const tests: TestCaseDefinition[] = [
	// Panic macro - should throw
	{
		name: "test_panic_macros",
		module: "test_macros",
		function: "testPanicMacros",
		args: [],
		expected: { value: "panic", type: "string" },
		comparison: "eq",
		expectsPanic: true,
		expectedPanicMessage: "This is a panic message",
	},

	// Assert macros - passing case
	{
		name: "test_assert_macros_passing",
		module: "test_macros",
		function: "testAssertMacros",
		args: [
			{ value: "5", type: "number" },
			{ value: "5", type: "number" },
		],
		expected: { value: "undefined", type: "undefined" },
		comparison: "eq",
	},

	// Assert macros - failing case
	{
		name: "test_assert_macros_failing",
		module: "test_macros",
		function: "testAssertMacros",
		args: [
			{ value: "5", type: "number" },
			{ value: "10", type: "number" },
		],
		expected: { value: "panic", type: "string" },
		comparison: "eq",
		expectsPanic: true,
	},

	// dbg! macro - returns the value
	{
		name: "test_dbg_macros",
		module: "test_macros",
		function: "testDbgMacros",
		args: [{ value: "42", type: "number" }],
		expected: { value: "42", type: "number" },
		comparison: "eq",
	},
];
