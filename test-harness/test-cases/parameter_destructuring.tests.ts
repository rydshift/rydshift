/**
 * Test cases for parameter_destructuring module
 */

import type { TestCaseDefinition } from "../ts-runner/types";

export const tests: TestCaseDefinition[] = [
	// Tuple params
	{
		name: "tuple_params",
		module: "parameter_destructuring",
		function: "testTupleParams",
		args: [{ value: "[3, 5]", type: "json" }],
		expected: { value: "8", type: "number" },
		comparison: "eq",
	},

	// Struct params - destructures Point { x, y }
	{
		name: "struct_params",
		module: "parameter_destructuring",
		function: "testStructParams",
		args: [{ value: '{"x": 10, "y": 20}', type: "json" }],
		expected: { value: "200", type: "number" },
		comparison: "eq",
	},

	// Nested tuple params
	{
		name: "nested_tuple_params",
		module: "parameter_destructuring",
		function: "testNestedTupleParams",
		args: [{ value: "[[1, 2], [3, 4]]", type: "json" }],
		expected: { value: "10", type: "number" },
		comparison: "eq",
	},

	// Array destructuring [a, b, c]
	{
		name: "array_destructuring",
		module: "parameter_destructuring",
		function: "testArrayDestructuring",
		args: [{ value: "[10, 20, 30]", type: "json" }],
		expected: { value: "60", type: "number" },
		comparison: "eq",
	},

	// Multiple struct params
	{
		name: "multiple_struct_params",
		module: "parameter_destructuring",
		function: "testMultipleStructParams",
		args: [
			{ value: '{"x": 0, "y": 0}', type: "json" },
			{ value: '{"x": 3, "y": 4}', type: "json" },
		],
		expected: { value: "5", type: "number" },
		comparison: "float_eq",
	},
];
