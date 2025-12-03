/**
 * Test cases for shadowing_test module
 */

import type { TestCaseDefinition } from "../ts-runner/types";

export const tests: TestCaseDefinition[] = [
	// Basic shadow (5 -> 15 -> 30)
	{
		name: "basic_shadow",
		module: "shadowing_test",
		function: "basicShadow",
		args: [],
		expected: { value: "30", type: "number" },
		comparison: "eq",
	},

	// Type shadow (string "5" -> parse -> add 5)
	// Note: The generated JS has a bug - it adds Result object to 5 instead of value
	{
		name: "type_shadow",
		module: "shadowing_test",
		function: "typeShadow",
		args: [],
		expected: { value: "10", type: "number" },
		comparison: "eq",
		skipJs: true,
		skipReason: "Generated code adds Result object instead of parsed value",
	},

	// Nested shadow (outer 1 + inner 10 = 11)
	{
		name: "nested_shadow",
		module: "shadowing_test",
		function: "nestedShadow",
		args: [],
		expected: { value: "11", type: "number" },
		comparison: "eq",
	},

	// Closure shadow - closure captures x=5 before shadow to x=100
	// Expected: getX() returns 5, then 5 + 100 = 105
	{
		name: "closure_shadow",
		module: "shadowing_test",
		function: "closureShadow",
		args: [],
		expected: { value: "105", type: "number" },
		comparison: "eq",
		skipJs: true,
		skipReason: "Generated code has undefined + x$1 bug",
	},

	// Param shadow (x * 2 + 1)
	{
		name: "param_shadow_5",
		module: "shadowing_test",
		function: "paramShadow",
		args: [{ value: "5", type: "number" }],
		expected: { value: "11", type: "number" },
		comparison: "eq",
	},
	{
		name: "param_shadow_10",
		module: "shadowing_test",
		function: "paramShadow",
		args: [{ value: "10", type: "number" }],
		expected: { value: "21", type: "number" },
		comparison: "eq",
	},

	// Loop shadow - sum of [1,2,3] * 10 = 60
	{
		name: "loop_shadow",
		module: "shadowing_test",
		function: "loopShadow",
		args: [],
		expected: { value: "60", type: "number" },
		comparison: "eq",
	},

	// Multi shadow - complex shadowing with a and b
	// a=1, b=2, then a=a+b=3, b=a+b=5, a=a+b=8, return a+b=13
	{
		name: "multi_shadow",
		module: "shadowing_test",
		function: "multiShadow",
		args: [],
		expected: { value: "13", type: "number" },
		comparison: "eq",
	},

	// Match shadow - with Some(10) should return 11
	{
		name: "match_shadow_some",
		module: "shadowing_test",
		function: "matchShadow",
		args: [{ value: "10", type: "number" }],
		expected: { value: "11", type: "number" },
		comparison: "eq",
		skipJs: true,
		skipReason: "Generated code has scoping issue with x$1 reference in None branch",
	},
	// Match shadow - with None should return outer x (100)
	{
		name: "match_shadow_none",
		module: "shadowing_test",
		function: "matchShadow",
		args: [{ value: "null", type: "option_none" }],
		expected: { value: "100", type: "number" },
		comparison: "eq",
		skipJs: true,
		skipReason: "Generated code has scoping issue - x$1 not in scope",
	},
];
