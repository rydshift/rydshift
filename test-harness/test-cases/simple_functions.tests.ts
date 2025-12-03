/**
 * Test cases for simple_functions module
 */

import type { TestCaseDefinition } from "../ts-runner/types";

export const tests: TestCaseDefinition[] = [
	// Add two numbers
	{
		name: "add_two_numbers",
		module: "simple_functions",
		function: "addTwoNumbers",
		args: [
			{ value: "5", type: "number" },
			{ value: "3", type: "number" },
		],
		expected: { value: "8", type: "number" },
		comparison: "eq",
	},
	{
		name: "add_two_numbers_negative",
		module: "simple_functions",
		function: "addTwoNumbers",
		args: [
			{ value: "-10", type: "number" },
			{ value: "7", type: "number" },
		],
		expected: { value: "-3", type: "number" },
		comparison: "eq",
	},

	// Calculate discount price
	{
		name: "calculate_discount_10_percent",
		module: "simple_functions",
		function: "calculateDiscountPrice",
		args: [
			{ value: "100.0", type: "number" },
			{ value: "0.1", type: "number" },
		],
		expected: { value: "90", type: "number" },
		comparison: "float_eq",
	},
	{
		name: "calculate_discount_25_percent",
		module: "simple_functions",
		function: "calculateDiscountPrice",
		args: [
			{ value: "200.0", type: "number" },
			{ value: "0.25", type: "number" },
		],
		expected: { value: "150", type: "number" },
		comparison: "float_eq",
	},

	// Get user display name
	{
		name: "get_user_display_name",
		module: "simple_functions",
		function: "getUserDisplayName",
		args: [
			{ value: '"John"', type: "string" },
			{ value: '"Doe"', type: "string" },
		],
		expected: { value: "John Doe", type: "string" },
		comparison: "eq",
	},

	// Validate email format
	{
		name: "validate_email_valid",
		module: "simple_functions",
		function: "validateEmailFormat",
		args: [{ value: '"user@example.com"', type: "string" }],
		expected: { value: "true", type: "boolean" },
		comparison: "eq",
	},
	{
		name: "validate_email_no_at",
		module: "simple_functions",
		function: "validateEmailFormat",
		args: [{ value: '"userexample.com"', type: "string" }],
		expected: { value: "false", type: "boolean" },
		comparison: "eq",
	},
	{
		name: "validate_email_no_dot",
		module: "simple_functions",
		function: "validateEmailFormat",
		args: [{ value: '"user@examplecom"', type: "string" }],
		expected: { value: "false", type: "boolean" },
		comparison: "eq",
	},

	// Temperature conversion
	{
		name: "convert_temperature_freezing",
		module: "simple_functions",
		function: "convertTemperatureUnits",
		args: [{ value: "0.0", type: "number" }],
		expected: { value: "32", type: "number" },
		comparison: "float_eq",
	},
	{
		name: "convert_temperature_boiling",
		module: "simple_functions",
		function: "convertTemperatureUnits",
		args: [{ value: "100.0", type: "number" }],
		expected: { value: "212", type: "number" },
		comparison: "float_eq",
	},
];
