/**
 * Test cases for closure_types_test module
 */

import type { TestCaseDefinition } from "../ts-runner/types";

export const tests: TestCaseDefinition[] = [
	// Closure with explicit types - note: generated code returns undefined instead of closure result
	{
		name: "closure_with_explicit_types",
		module: "closure_types_test",
		function: "testClosureWithExplicitTypes",
		args: [],
		expected: { value: "8", type: "number" },
		comparison: "eq",
		skipJs: true,
		skipReason: "Generated code returns undefined instead of calling the closure",
	},

	// Closure in iterator - console output test
	{
		name: "closure_in_iterator",
		module: "closure_types_test",
		function: "testClosureInIterator",
		args: [],
		expected: { value: "undefined", type: "undefined" },
		comparison: "eq",
		expectsConsoleOutput: true,
		expectedStdout: ["2,4,6,8,10"],
	},

	// Filter closure - console output test
	{
		name: "filter_closure",
		module: "closure_types_test",
		function: "testFilterClosure",
		args: [],
		expected: { value: "undefined", type: "undefined" },
		comparison: "eq",
		expectsConsoleOutput: true,
		expectedStdout: ["2,4"],
	},
];
