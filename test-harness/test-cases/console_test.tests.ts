/**
 * Test cases for console_test module
 */

import type { TestCaseDefinition } from "../ts-runner/types";

export const tests: TestCaseDefinition[] = [
	// Basic println
	{
		name: "basic_println",
		module: "console_test",
		function: "testBasicPrintln",
		args: [],
		expected: { value: "undefined", type: "undefined" },
		comparison: "eq",
		expectsConsoleOutput: true,
		expectedStdout: [
			"",
			"Hello, world!",
			"This is a simple message",
		],
	},

	// println with variables
	{
		name: "println_with_variables",
		module: "console_test",
		function: "testPrintlnWithVariables",
		args: [],
		expected: { value: "undefined", type: "undefined" },
		comparison: "eq",
		expectsConsoleOutput: true,
		expectedStdout: [
			"Name: Alice",
			"Age: 30",
			"Score: 95.5",
			"User Alice is 30 years old with score 95.5",
		],
	},

	// println with expressions
	{
		name: "println_with_expressions",
		module: "console_test",
		function: "testPrintlnWithExpressions",
		args: [],
		expected: { value: "undefined", type: "undefined" },
		comparison: "eq",
		expectsConsoleOutput: true,
		expectedStdout: [
			"x + y = 30",
			"x * y = 200",
			"Result: y is greater",
		],
	},

	// print without newline (note: JS console.log adds newline, so each print is separate)
	{
		name: "print_without_newline",
		module: "console_test",
		function: "testPrintWithoutNewline",
		args: [],
		expected: { value: "undefined", type: "undefined" },
		comparison: "eq",
		expectsConsoleOutput: true,
		expectedStdout: [
			"This is ",
			"printed ",
			"without newlines",
		],
	},

	// eprintln error output
	{
		name: "eprintln_error_output",
		module: "console_test",
		function: "testEprintlnErrorOutput",
		args: [],
		expected: { value: "undefined", type: "undefined" },
		comparison: "eq",
		expectsConsoleOutput: true,
		expectedStderr: [
			"This is an error message",
			"Error code: 404",
			"Failed to process: user_data.json",
		],
	},

	// Complex formatting
	{
		name: "complex_formatting",
		module: "console_test",
		function: "testComplexFormatting",
		args: [],
		expected: { value: "undefined", type: "undefined" },
		comparison: "eq",
		expectsConsoleOutput: true,
		expectedStdout: [
			"User Profile:",
			"  ID: 12345",
			"  Name: Bob",
			"  Active: true",
			"  Balance: $1250.75",
		],
	},

	// println with structs
	{
		name: "println_with_structs",
		module: "console_test",
		function: "testPrintlnWithStructs",
		args: [],
		expected: { value: "undefined", type: "undefined" },
		comparison: "eq",
		expectsConsoleOutput: true,
		expectedStdout: [
			"User: Charlie (25) - charlie@example.com",
		],
	},

	// Debug output
	{
		name: "debug_output",
		module: "console_test",
		function: "testDebugOutput",
		args: [],
		expected: { value: "undefined", type: "undefined" },
		comparison: "eq",
		expectsConsoleOutput: true,
		expectedStdout: [
			"Point: 10,20",
			"Maybe value: 42",
			"Result: [object Object]",
		],
	},
];
