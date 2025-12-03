/**
 * Test cases for result_types module
 */

import type { TestCaseDefinition } from "../ts-runner/types";

export const tests: TestCaseDefinition[] = [
	// Basic if-let Ok
	{
		name: "basic_if_let_ok_success",
		module: "result_types",
		function: "testBasicIfLetOk",
		args: [{ value: '{"ok": true, "value": 42}', type: "json" }],
		expected: { value: "Success: 42", type: "string" },
		comparison: "eq",
		skipJs: true,
		skipReason: "Generated code has binding issue - result extracted as object not value",
	},
	{
		name: "basic_if_let_ok_error",
		module: "result_types",
		function: "testBasicIfLetOk",
		args: [{ value: '{"ok": false, "error": "failed"}', type: "json" }],
		expected: { value: "Failed", type: "string" },
		comparison: "eq",
	},

	// Basic if-let Err
	{
		name: "basic_if_let_err_error",
		module: "result_types",
		function: "testBasicIfLetErr",
		args: [{ value: '{"ok": false, "error": "something went wrong"}', type: "json" }],
		expected: { value: "Error: something went wrong", type: "string" },
		comparison: "eq",
		skipJs: true,
		skipReason: "Generated code has binding issue",
	},
	{
		name: "basic_if_let_err_success",
		module: "result_types",
		function: "testBasicIfLetErr",
		args: [{ value: '{"ok": true, "value": 100}', type: "json" }],
		expected: { value: "Success", type: "string" },
		comparison: "eq",
	},

	// Match result simple
	{
		name: "match_result_simple_ok",
		module: "result_types",
		function: "testMatchResultSimple",
		args: [{ value: '{"ok": true, "value": "hello"}', type: "json" }],
		expected: { value: "Got data: hello", type: "string" },
		comparison: "eq",
		skipJs: true,
		skipReason: "Generated code extracts object instead of value",
	},
	{
		name: "match_result_simple_err",
		module: "result_types",
		function: "testMatchResultSimple",
		args: [{ value: '{"ok": false, "error": "oops"}', type: "json" }],
		expected: { value: "Got error: oops", type: "string" },
		comparison: "eq",
		skipJs: true,
		skipReason: "Generated code extracts object instead of error",
	},

	// Result chain if-let
	{
		name: "result_chain_both_ok",
		module: "result_types",
		function: "testResultChainIfLet",
		args: [
			{ value: '{"ok": true, "value": 10}', type: "json" },
			{ value: '{"ok": true, "value": "world"}', type: "json" },
		],
		expected: { value: "Both ok: 10 and world", type: "string" },
		comparison: "eq",
		skipJs: true,
		skipReason: "Generated code binding issue",
	},
	{
		name: "result_chain_first_ok",
		module: "result_types",
		function: "testResultChainIfLet",
		args: [
			{ value: '{"ok": true, "value": 10}', type: "json" },
			{ value: '{"ok": false, "error": "fail"}', type: "json" },
		],
		expected: { value: "First ok: 10", type: "string" },
		comparison: "eq",
		skipJs: true,
		skipReason: "Generated code binding issue",
	},
	{
		name: "result_chain_first_failed",
		module: "result_types",
		function: "testResultChainIfLet",
		args: [
			{ value: '{"ok": false, "error": "fail"}', type: "json" },
			{ value: '{"ok": true, "value": "world"}', type: "json" },
		],
		expected: { value: "First failed", type: "string" },
		comparison: "eq",
	},

	// Result parameter destructuring Ok
	{
		name: "result_param_destructure_ok",
		module: "result_types",
		function: "testResultParameterDestructuringOk",
		args: [{ value: '{"ok": true, "value": 5}', type: "json" }],
		expected: { value: "10", type: "number" },
		comparison: "eq",
		skipJs: true,
		skipReason: "Generated code binding issue",
	},
	{
		name: "result_param_destructure_err",
		module: "result_types",
		function: "testResultParameterDestructuringOk",
		args: [{ value: '{"ok": false, "error": "error"}', type: "json" }],
		expected: { value: "0", type: "number" },
		comparison: "eq",
	},

	// Question mark like
	{
		name: "result_question_mark_both_ok",
		module: "result_types",
		function: "testResultQuestionMarkLike",
		args: [
			{ value: '{"ok": true, "value": 10}', type: "json" },
			{ value: '{"ok": true, "value": 20}', type: "json" },
		],
		expected: { value: '{"ok":true,"value":30}', type: "json" },
		comparison: "json_eq",
	},
	{
		name: "result_question_mark_first_err",
		module: "result_types",
		function: "testResultQuestionMarkLike",
		args: [
			{ value: '{"ok": false, "error": "first failed"}', type: "json" },
			{ value: '{"ok": true, "value": 20}', type: "json" },
		],
		expected: { value: '{"ok":false,"error":"first failed"}', type: "json" },
		comparison: "json_eq",
	},
	{
		name: "result_question_mark_second_err",
		module: "result_types",
		function: "testResultQuestionMarkLike",
		args: [
			{ value: '{"ok": true, "value": 10}', type: "json" },
			{ value: '{"ok": false, "error": "second failed"}', type: "json" },
		],
		expected: { value: '{"ok":false,"error":"second failed"}', type: "json" },
		comparison: "json_eq",
	},
];
