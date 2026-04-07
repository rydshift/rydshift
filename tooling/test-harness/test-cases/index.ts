/**
 * Test Cases Registry
 *
 * Central registry for all module test cases.
 * Each module has its own test file with test case definitions.
 */

import type { TestCaseDefinition, ModuleTestCases } from "../ts-runner/types";

// Import all test case files
import { tests as mathematicalOperationsTests } from "./mathematical_operations.tests";
import { tests as optionTypesTests } from "./option_types.tests";
import { tests as resultTypesTests } from "./result_types.tests";
import { tests as matchExpressionsTests } from "./match_expressions.tests";
import { tests as shadowingTestTests } from "./shadowing_test.tests";
import { tests as consoleTestTests } from "./console_test.tests";
import { tests as advancedFeaturesTests } from "./advanced_features.tests";
import { tests as closureTypesTests } from "./closure_types_test.tests";
import { tests as completeExampleTests } from "./complete_example.tests";
import { tests as constructorFixTests } from "./constructor_fix_test.tests";
import { tests as gigaComplexTests } from "./giga_complex.tests";
import { tests as hyperComplexTests } from "./hyper_complex.tests";
import { tests as parameterDestructuringTests } from "./parameter_destructuring.tests";
import { tests as simpleDebugTests } from "./simple_debug.tests";
import { tests as simpleFunctionsTests } from "./simple_functions.tests";
import { tests as templateLiteralTests } from "./template_literal_issues.tests";
import { tests as testMacrosTests } from "./test_macros.tests";

/**
 * All module test cases organized by module name.
 */
export const allModuleTests: ModuleTestCases[] = [
	{ module: "mathematical_operations", tests: mathematicalOperationsTests },
	{ module: "option_types", tests: optionTypesTests },
	{ module: "result_types", tests: resultTypesTests },
	{ module: "match_expressions", tests: matchExpressionsTests },
	{ module: "shadowing_test", tests: shadowingTestTests },
	{ module: "console_test", tests: consoleTestTests },
	{ module: "advanced_features", tests: advancedFeaturesTests },
	{ module: "closure_types_test", tests: closureTypesTests },
	{ module: "complete_example", tests: completeExampleTests },
	{ module: "constructor_fix_test", tests: constructorFixTests },
	{ module: "giga_complex", tests: gigaComplexTests },
	{ module: "hyper_complex", tests: hyperComplexTests },
	{ module: "parameter_destructuring", tests: parameterDestructuringTests },
	{ module: "simple_debug", tests: simpleDebugTests },
	{ module: "simple_functions", tests: simpleFunctionsTests },
	{ module: "template_literal_issues", tests: templateLiteralTests },
	{ module: "test_macros", tests: testMacrosTests },
];

/**
 * Get test cases for a specific module.
 */
export function getModuleTests(moduleName: string): TestCaseDefinition[] {
	const module = allModuleTests.find((m) => m.module === moduleName);
	return module?.tests || [];
}

/**
 * Get all test cases flattened.
 */
export function getAllTests(): TestCaseDefinition[] {
	return allModuleTests.flatMap((m) => m.tests);
}

/**
 * Get total test count.
 */
export function getTotalTestCount(): number {
	return allModuleTests.reduce((sum, m) => sum + m.tests.length, 0);
}

/**
 * Get module names.
 */
export function getModuleNames(): string[] {
	return allModuleTests.map((m) => m.module);
}

/**
 * JavaScript output path for a module (debug mode structure).
 */
export function getJsOutputPath(moduleName: string): string {
	return `../../../rydshift/outputs/javascript/${moduleName}/output.js`;
}
