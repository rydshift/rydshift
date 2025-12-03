/**
 * Test cases for option_types module
 */

import type { TestCaseDefinition } from "../ts-runner/types";

export const tests: TestCaseDefinition[] = [
	// Basic if-let Some
	{
		name: "basic_if_let_some_value",
		module: "option_types",
		function: "testBasicIfLetSome",
		args: [{ value: "42", type: "number" }],
		expected: { value: "Got number: 42", type: "string" },
		comparison: "eq",
	},
	{
		name: "basic_if_let_some_none",
		module: "option_types",
		function: "testBasicIfLetSome",
		args: [{ value: "null", type: "option_none" }],
		expected: { value: "No number", type: "string" },
		comparison: "eq",
	},

	// Basic if-let None
	{
		name: "basic_if_let_none_with_none",
		module: "option_types",
		function: "testBasicIfLetNone",
		args: [{ value: "null", type: "option_none" }],
		expected: { value: "Value is None", type: "string" },
		comparison: "eq",
	},
	{
		name: "basic_if_let_none_with_some",
		module: "option_types",
		function: "testBasicIfLetNone",
		args: [{ value: "10", type: "number" }],
		expected: { value: "Value exists", type: "string" },
		comparison: "eq",
	},

	// Match option simple
	{
		name: "match_option_simple_some",
		module: "option_types",
		function: "testMatchOptionSimple",
		args: [{ value: '"hello"', type: "string" }],
		expected: { value: "Text: hello", type: "string" },
		comparison: "eq",
	},
	{
		name: "match_option_simple_none",
		module: "option_types",
		function: "testMatchOptionSimple",
		args: [{ value: "null", type: "option_none" }],
		expected: { value: "No text", type: "string" },
		comparison: "eq",
	},

	// Option tuple
	{
		name: "option_tuple_some",
		module: "option_types",
		function: "testOptionTuple",
		args: [{ value: "[42, \"hello\"]", type: "json" }],
		expected: { value: "Pair: 42 and hello", type: "string" },
		comparison: "eq",
	},
	{
		name: "option_tuple_none",
		module: "option_types",
		function: "testOptionTuple",
		args: [{ value: "null", type: "option_none" }],
		expected: { value: "No pair", type: "string" },
		comparison: "eq",
	},

	// If-let chain
	{
		name: "if_let_chain_both",
		module: "option_types",
		function: "testOptionInIfLetChain",
		args: [
			{ value: "10", type: "number" },
			{ value: '"world"', type: "string" },
		],
		expected: { value: "Both: 10 and world", type: "string" },
		comparison: "eq",
	},
	{
		name: "if_let_chain_first_only",
		module: "option_types",
		function: "testOptionInIfLetChain",
		args: [
			{ value: "10", type: "number" },
			{ value: "null", type: "option_none" },
		],
		expected: { value: "Only number: 10", type: "string" },
		comparison: "eq",
	},
	{
		name: "if_let_chain_neither",
		module: "option_types",
		function: "testOptionInIfLetChain",
		args: [
			{ value: "null", type: "option_none" },
			{ value: "null", type: "option_none" },
		],
		expected: { value: "No number", type: "string" },
		comparison: "eq",
	},

	// Option parameter destructuring
	{
		name: "option_param_destructure_some",
		module: "option_types",
		function: "testOptionParameterDestructuring",
		args: [{ value: "5", type: "number" }],
		expected: { value: "10", type: "number" },
		comparison: "eq",
	},
	{
		name: "option_param_destructure_none",
		module: "option_types",
		function: "testOptionParameterDestructuring",
		args: [{ value: "null", type: "option_none" }],
		expected: { value: "0", type: "number" },
		comparison: "eq",
	},

	// is_some and is_none
	{
		name: "option_is_some_none_with_some",
		module: "option_types",
		function: "testOptionIsSomeNone",
		args: [{ value: "42", type: "number" }],
		expected: { value: "[true,false]", type: "json" },
		comparison: "json_eq",
	},
	{
		name: "option_is_some_none_with_none",
		module: "option_types",
		function: "testOptionIsSomeNone",
		args: [{ value: "null", type: "option_none" }],
		expected: { value: "[false,true]", type: "json" },
		comparison: "json_eq",
	},
];
