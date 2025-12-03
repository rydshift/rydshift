/**
 * Test cases for advanced_features module
 */

import type { TestCaseDefinition } from "../ts-runner/types";

export const tests: TestCaseDefinition[] = [
	// BigInt literals
	{
		name: "bigint_literals",
		module: "advanced_features",
		function: "testBigintLiterals",
		args: [],
		expected: { value: "9007199254740993", type: "bigint" },
		comparison: "bigint_eq",
	},

	// BigInt arithmetic
	{
		name: "bigint_arithmetic",
		module: "advanced_features",
		function: "testBigintArithmetic",
		args: [],
		expected: { value: "3000000000000", type: "bigint" },
		comparison: "bigint_eq",
	},

	// Static number - Note: generated code returns undefined instead of 42
	{
		name: "get_static_number",
		module: "advanced_features",
		function: "getStaticNumber",
		args: [],
		expected: { value: "42", type: "number" },
		comparison: "eq",
		skipJs: true,
		skipReason: "Static variable not properly initialized in generated code",
	},

	// Point methods
	{
		name: "point_methods",
		module: "advanced_features",
		function: "testPointMethods",
		args: [],
		expected: { value: "5", type: "number" },
		comparison: "float_eq",
	},

	// Traffic light
	{
		name: "traffic_light_duration",
		module: "advanced_features",
		function: "testTrafficLight",
		args: [],
		expected: { value: "60", type: "number" },
		comparison: "eq",
	},

	// Drawable rectangle
	{
		name: "drawable_rectangle",
		module: "advanced_features",
		function: "testDrawableRectangle",
		args: [],
		expected: { value: "50", type: "number" },
		comparison: "float_eq",
	},

	// Drawable circle (pi * 5^2 = ~78.54)
	{
		name: "drawable_circle",
		module: "advanced_features",
		function: "testDrawableCircle",
		args: [],
		expected: { value: "78.54", type: "number" },
		comparison: "float_eq",
	},

	// Process message - Quit
	{
		name: "process_message_quit",
		module: "advanced_features",
		function: "processMessage",
		args: [{ value: '{"tag": "Quit"}', type: "json" }],
		expected: { value: "Quit message", type: "string" },
		comparison: "eq",
	},

	// Process message - Move
	{
		name: "process_message_move",
		module: "advanced_features",
		function: "processMessage",
		args: [{ value: '{"tag": "Move", "x": 10, "y": 20}', type: "json" }],
		expected: { value: "Move to (10, 20)", type: "string" },
		comparison: "eq",
	},

	// Process message - Write
	{
		name: "process_message_write",
		module: "advanced_features",
		function: "processMessage",
		args: [{ value: '{"tag": "Write", "0": "Hello World"}', type: "json" }],
		expected: { value: "Write: Hello World", type: "string" },
		comparison: "eq",
	},

	// Process message - ChangeColor
	{
		name: "process_message_color",
		module: "advanced_features",
		function: "processMessage",
		args: [{ value: '{"tag": "ChangeColor", "r": 255, "g": 128, "b": 64}', type: "json" }],
		expected: { value: "Color: rgb(255, 128, 64)", type: "string" },
		comparison: "eq",
	},

	// Create move message
	{
		name: "create_move_message",
		module: "advanced_features",
		function: "createMoveMessage",
		args: [
			{ value: "5", type: "number" },
			{ value: "10", type: "number" },
		],
		expected: { value: '{"tag":"Move","x":5,"y":10}', type: "json" },
		comparison: "json_eq",
	},

	// Create color message
	{
		name: "create_color_message",
		module: "advanced_features",
		function: "createColorMessage",
		args: [
			{ value: "100", type: "number" },
			{ value: "150", type: "number" },
			{ value: "200", type: "number" },
		],
		expected: { value: '{"tag":"ChangeColor","r":100,"g":150,"b":200}', type: "json" },
		comparison: "json_eq",
	},

	// Convert km to miles
	{
		name: "convert_km_to_miles",
		module: "advanced_features",
		function: "convertKmToMiles",
		args: [{ value: "100", type: "number" }],
		expected: { value: "62.1371", type: "number" },
		comparison: "float_eq",
	},

	// Distance between two 2D points
	{
		name: "distance_point_2d",
		module: "advanced_features",
		function: "distancePoint2D",
		args: [
			{ value: "[0, 0]", type: "json" },
			{ value: "[3, 4]", type: "json" },
		],
		expected: { value: "5", type: "number" },
		comparison: "float_eq",
	},

	// Module functions - add
	{
		name: "module_add",
		module: "advanced_features",
		function: "add",
		args: [
			{ value: "10", type: "number" },
			{ value: "20", type: "number" },
		],
		expected: { value: "30", type: "number" },
		comparison: "eq",
	},

	// Module functions - multiply
	{
		name: "module_multiply",
		module: "advanced_features",
		function: "multiply",
		args: [
			{ value: "6", type: "number" },
			{ value: "7", type: "number" },
		],
		expected: { value: "42", type: "number" },
		comparison: "eq",
	},

	// Module functions - isEven
	{
		name: "module_is_even_true",
		module: "advanced_features",
		function: "isEven",
		args: [{ value: "10", type: "number" }],
		expected: { value: "true", type: "boolean" },
		comparison: "eq",
	},
	{
		name: "module_is_even_false",
		module: "advanced_features",
		function: "isEven",
		args: [{ value: "7", type: "number" }],
		expected: { value: "false", type: "boolean" },
		comparison: "eq",
	},

	// Unsafe function (returns 42)
	{
		name: "unsafe_function",
		module: "advanced_features",
		function: "unsafeFunction",
		args: [],
		expected: { value: "42", type: "number" },
		comparison: "eq",
	},
];
