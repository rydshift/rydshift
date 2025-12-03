/**
 * Test cases for mathematical_operations module
 */

import type { TestCaseDefinition } from "../ts-runner/types";

export const tests: TestCaseDefinition[] = [
	// Basic arithmetic
	{
		name: "add_positive",
		module: "mathematical_operations",
		function: "add",
		args: [
			{ value: "5", type: "number" },
			{ value: "3", type: "number" },
		],
		expected: { value: "8", type: "number" },
		comparison: "eq",
	},
	{
		name: "add_negative",
		module: "mathematical_operations",
		function: "add",
		args: [
			{ value: "-10", type: "number" },
			{ value: "7", type: "number" },
		],
		expected: { value: "-3", type: "number" },
		comparison: "eq",
	},
	{
		name: "subtract_basic",
		module: "mathematical_operations",
		function: "subtract",
		args: [
			{ value: "10.5", type: "number" },
			{ value: "3.2", type: "number" },
		],
		expected: { value: "7.3", type: "number" },
		comparison: "float_eq",
	},
	{
		name: "multiply_basic",
		module: "mathematical_operations",
		function: "multiply",
		args: [
			{ value: "6", type: "number" },
			{ value: "7", type: "number" },
		],
		expected: { value: "42", type: "number" },
		comparison: "eq",
	},
	{
		name: "divide_basic",
		module: "mathematical_operations",
		function: "divide",
		args: [
			{ value: "10.0", type: "number" },
			{ value: "2.0", type: "number" },
		],
		expected: { value: "5", type: "number" },
		comparison: "float_eq",
	},
	{
		name: "divide_by_zero",
		module: "mathematical_operations",
		function: "divide",
		args: [
			{ value: "10.0", type: "number" },
			{ value: "0.0", type: "number" },
		],
		expected: { value: "0", type: "number" },
		comparison: "float_eq",
	},

	// Area and perimeter
	{
		name: "calculate_area",
		module: "mathematical_operations",
		function: "calculateArea",
		args: [
			{ value: "5.0", type: "number" },
			{ value: "4.0", type: "number" },
		],
		expected: { value: "20", type: "number" },
		comparison: "float_eq",
	},
	{
		name: "calculate_perimeter",
		module: "mathematical_operations",
		function: "calculatePerimeter",
		args: [
			{ value: "5.0", type: "number" },
			{ value: "3.0", type: "number" },
		],
		expected: { value: "16", type: "number" },
		comparison: "float_eq",
	},

	// Boolean checks
	{
		name: "is_even_true",
		module: "mathematical_operations",
		function: "isEven",
		args: [{ value: "4", type: "number" }],
		expected: { value: "true", type: "boolean" },
		comparison: "eq",
	},
	{
		name: "is_even_false",
		module: "mathematical_operations",
		function: "isEven",
		args: [{ value: "7", type: "number" }],
		expected: { value: "false", type: "boolean" },
		comparison: "eq",
	},
	{
		name: "is_positive_true",
		module: "mathematical_operations",
		function: "isPositive",
		args: [{ value: "5.0", type: "number" }],
		expected: { value: "true", type: "boolean" },
		comparison: "eq",
	},
	{
		name: "is_positive_false",
		module: "mathematical_operations",
		function: "isPositive",
		args: [{ value: "-3.0", type: "number" }],
		expected: { value: "false", type: "boolean" },
		comparison: "eq",
	},
	{
		name: "is_positive_zero",
		module: "mathematical_operations",
		function: "isPositive",
		args: [{ value: "0.0", type: "number" }],
		expected: { value: "false", type: "boolean" },
		comparison: "eq",
	},

	// Value operations
	{
		name: "absolute_value_positive",
		module: "mathematical_operations",
		function: "absoluteValue",
		args: [{ value: "5.0", type: "number" }],
		expected: { value: "5", type: "number" },
		comparison: "float_eq",
	},
	{
		name: "absolute_value_negative",
		module: "mathematical_operations",
		function: "absoluteValue",
		args: [{ value: "-7.0", type: "number" }],
		expected: { value: "7", type: "number" },
		comparison: "float_eq",
	},
	{
		name: "max_of_two",
		module: "mathematical_operations",
		function: "maxOfTwo",
		args: [
			{ value: "10", type: "number" },
			{ value: "20", type: "number" },
		],
		expected: { value: "20", type: "number" },
		comparison: "eq",
	},
	{
		name: "min_of_two",
		module: "mathematical_operations",
		function: "minOfTwo",
		args: [
			{ value: "10.0", type: "number" },
			{ value: "20.0", type: "number" },
		],
		expected: { value: "10", type: "number" },
		comparison: "float_eq",
	},

	// Powers
	{
		name: "square",
		module: "mathematical_operations",
		function: "square",
		args: [{ value: "5.0", type: "number" }],
		expected: { value: "25", type: "number" },
		comparison: "float_eq",
	},
	{
		name: "cube",
		module: "mathematical_operations",
		function: "cube",
		args: [{ value: "3.0", type: "number" }],
		expected: { value: "27", type: "number" },
		comparison: "float_eq",
	},

	// Financial calculations
	{
		name: "compound_interest",
		module: "mathematical_operations",
		function: "calculateCompoundInterest",
		args: [
			{ value: "1000.0", type: "number" },
			{ value: "0.05", type: "number" },
			{ value: "2.0", type: "number" },
		],
		expected: { value: "102.5", type: "number" },
		comparison: "float_eq",
	},

	// Temperature conversions
	{
		name: "celsius_to_fahrenheit_freezing",
		module: "mathematical_operations",
		function: "celsiusToFahrenheit",
		args: [{ value: "0.0", type: "number" }],
		expected: { value: "32", type: "number" },
		comparison: "float_eq",
	},
	{
		name: "celsius_to_fahrenheit_boiling",
		module: "mathematical_operations",
		function: "celsiusToFahrenheit",
		args: [{ value: "100.0", type: "number" }],
		expected: { value: "212", type: "number" },
		comparison: "float_eq",
	},
	{
		name: "fahrenheit_to_celsius_freezing",
		module: "mathematical_operations",
		function: "fahrenheitToCelsius",
		args: [{ value: "32.0", type: "number" }],
		expected: { value: "0", type: "number" },
		comparison: "float_eq",
	},

	// Distance calculation
	{
		name: "calculate_distance",
		module: "mathematical_operations",
		function: "calculateDistance",
		args: [
			{ value: "0.0", type: "number" },
			{ value: "0.0", type: "number" },
			{ value: "3.0", type: "number" },
			{ value: "4.0", type: "number" },
		],
		expected: { value: "5", type: "number" },
		comparison: "float_eq",
	},

	// Range sum
	{
		name: "sum_of_range",
		module: "mathematical_operations",
		function: "sumOfRange",
		args: [
			{ value: "1", type: "number" },
			{ value: "5", type: "number" },
		],
		expected: { value: "15", type: "number" },
		comparison: "eq",
	},

	// Factorial
	{
		name: "factorial_0",
		module: "mathematical_operations",
		function: "factorial",
		args: [{ value: "0", type: "number" }],
		expected: { value: "1", type: "number" },
		comparison: "eq",
	},
	{
		name: "factorial_1",
		module: "mathematical_operations",
		function: "factorial",
		args: [{ value: "1", type: "number" }],
		expected: { value: "1", type: "number" },
		comparison: "eq",
	},
	{
		name: "factorial_5",
		module: "mathematical_operations",
		function: "factorial",
		args: [{ value: "5", type: "number" }],
		expected: { value: "120", type: "number" },
		comparison: "eq",
	},
	{
		name: "factorial_10",
		module: "mathematical_operations",
		function: "factorial",
		args: [{ value: "10", type: "number" }],
		expected: { value: "3628800", type: "number" },
		comparison: "eq",
	},
];
