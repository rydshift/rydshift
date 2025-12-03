/**
 * Test cases for match_expressions module
 */

import type { TestCaseDefinition } from "../ts-runner/types";

export const tests: TestCaseDefinition[] = [
	// Basic match
	{
		name: "basic_match_zero",
		module: "match_expressions",
		function: "testBasicMatch",
		args: [{ value: "0", type: "number" }],
		expected: { value: "zero", type: "string" },
		comparison: "eq",
	},
	{
		name: "basic_match_one",
		module: "match_expressions",
		function: "testBasicMatch",
		args: [{ value: "1", type: "number" }],
		expected: { value: "one", type: "string" },
		comparison: "eq",
	},
	{
		name: "basic_match_two",
		module: "match_expressions",
		function: "testBasicMatch",
		args: [{ value: "2", type: "number" }],
		expected: { value: "two", type: "string" },
		comparison: "eq",
	},
	{
		name: "basic_match_other",
		module: "match_expressions",
		function: "testBasicMatch",
		args: [{ value: "99", type: "number" }],
		expected: { value: "other", type: "string" },
		comparison: "eq",
	},

	// Enum match
	{
		name: "enum_match_red",
		module: "match_expressions",
		function: "testEnumMatch",
		args: [{ value: '{"tag": "Red"}', type: "json" }],
		expected: { value: "red", type: "string" },
		comparison: "eq",
	},
	{
		name: "enum_match_green",
		module: "match_expressions",
		function: "testEnumMatch",
		args: [{ value: '{"tag": "Green"}', type: "json" }],
		expected: { value: "green", type: "string" },
		comparison: "eq",
	},
	{
		name: "enum_match_blue",
		module: "match_expressions",
		function: "testEnumMatch",
		args: [{ value: '{"tag": "Blue"}', type: "json" }],
		expected: { value: "blue", type: "string" },
		comparison: "eq",
	},
	{
		name: "enum_match_rgb",
		module: "match_expressions",
		function: "testEnumMatch",
		args: [{ value: '{"tag": "Rgb", "0": 255, "1": 128, "2": 64}', type: "json" }],
		expected: { value: "rgb(255, 128, 64)", type: "string" },
		comparison: "eq",
	},
	{
		name: "enum_match_named",
		module: "match_expressions",
		function: "testEnumMatch",
		args: [{ value: '{"tag": "Named", "name": "crimson"}', type: "json" }],
		expected: { value: "named: crimson", type: "string" },
		comparison: "eq",
	},

	// Range match
	{
		name: "range_match_small",
		module: "match_expressions",
		function: "testRangeMatch",
		args: [{ value: "3", type: "number" }],
		expected: { value: "small", type: "string" },
		comparison: "eq",
	},
	{
		name: "range_match_medium",
		module: "match_expressions",
		function: "testRangeMatch",
		args: [{ value: "8", type: "number" }],
		expected: { value: "medium", type: "string" },
		comparison: "eq",
	},
	{
		name: "range_match_large",
		module: "match_expressions",
		function: "testRangeMatch",
		args: [{ value: "15", type: "number" }],
		expected: { value: "large", type: "string" },
		comparison: "eq",
	},
	{
		name: "range_match_out_of_range",
		module: "match_expressions",
		function: "testRangeMatch",
		args: [{ value: "50", type: "number" }],
		expected: { value: "out of range", type: "string" },
		comparison: "eq",
	},

	// Or patterns - note: char values are passed as single-character strings
	{
		name: "or_pattern_vowel_a",
		module: "match_expressions",
		function: "testOrPatterns",
		args: [{ value: "a", type: "string" }],
		expected: { value: "vowel", type: "string" },
		comparison: "eq",
	},
	{
		name: "or_pattern_vowel_e",
		module: "match_expressions",
		function: "testOrPatterns",
		args: [{ value: "e", type: "string" }],
		expected: { value: "vowel", type: "string" },
		comparison: "eq",
	},
	{
		name: "or_pattern_digit",
		module: "match_expressions",
		function: "testOrPatterns",
		args: [{ value: "5", type: "string" }],
		expected: { value: "digit", type: "string" },
		comparison: "eq",
	},
	{
		name: "or_pattern_letter",
		module: "match_expressions",
		function: "testOrPatterns",
		args: [{ value: "x", type: "string" }],
		expected: { value: "letter", type: "string" },
		comparison: "eq",
	},
	{
		name: "or_pattern_other",
		module: "match_expressions",
		function: "testOrPatterns",
		args: [{ value: "!", type: "string" }],
		expected: { value: "other", type: "string" },
		comparison: "eq",
	},
];
