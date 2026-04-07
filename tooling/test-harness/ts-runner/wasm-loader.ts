/**
 * WASM Module Loader
 *
 * Loads and initializes the Rust WASM module for parity testing.
 */

import * as path from "node:path";
import * as fs from "node:fs";

// WASM module path - built by wasm-pack
const WASM_PKG_PATH = path.resolve(
	import.meta.dirname || __dirname,
	"../pkg",
);

interface WasmModule {
	runTestFunction: (
		module: string,
		functionName: string,
		argsJson: string,
	) => string;
	listTestFunctions: () => string;
	runRustTests: () => {
		total: () => number;
		passed: () => number;
		failed: () => number;
		toJson: () => string;
	};
	getVersion: () => string;
}

let wasmModule: WasmModule | null = null;
let loadError: Error | null = null;

/**
 * Check if WASM module is available
 */
export function isWasmAvailable(): boolean {
	const jsPath = path.join(WASM_PKG_PATH, "test_harness.js");
	return fs.existsSync(jsPath);
}

/**
 * Load the WASM module
 */
export async function loadWasmModule(): Promise<WasmModule> {
	if (wasmModule) {
		return wasmModule;
	}

	if (loadError) {
		throw loadError;
	}

	const jsPath = path.join(WASM_PKG_PATH, "test_harness.js");

	if (!fs.existsSync(jsPath)) {
		loadError = new Error(
			`WASM module not found. Run 'wasm-pack build --target nodejs' in test-harness directory first.\n` +
				`Expected path: ${jsPath}`,
		);
		throw loadError;
	}

	try {
		// Dynamic import the WASM module
		const module = await import(jsPath);
		wasmModule = module as WasmModule;
		return wasmModule;
	} catch (error) {
		loadError =
			error instanceof Error ? error : new Error(String(error));
		throw loadError;
	}
}

/**
 * Clear the cached module (for testing)
 */
export function clearWasmCache(): void {
	wasmModule = null;
	loadError = null;
}

/**
 * Execution result from WASM
 */
export interface WasmExecutionResult {
	success: boolean;
	value: unknown;
	error: string | null;
	stdout: string[];
	stderr: string[];
}

/**
 * Run a test function via WASM
 */
export async function runRustFunction(
	moduleName: string,
	functionName: string,
	args: unknown[],
): Promise<WasmExecutionResult> {
	const wasm = await loadWasmModule();
	const argsJson = JSON.stringify(args);
	const resultJson = wasm.runTestFunction(moduleName, functionName, argsJson);
	return JSON.parse(resultJson) as WasmExecutionResult;
}

/**
 * List all available Rust test functions
 */
export async function listRustFunctions(): Promise<
	Array<{ module: string; functions: string[] }>
> {
	const wasm = await loadWasmModule();
	const json = wasm.listTestFunctions();
	const parsed = JSON.parse(json) as Array<[string, string[]]>;
	return parsed.map(([module, functions]) => ({ module, functions }));
}

/**
 * Get WASM module version
 */
export async function getWasmVersion(): Promise<string> {
	const wasm = await loadWasmModule();
	return wasm.getVersion();
}

/**
 * Run all built-in Rust tests
 */
export async function runBuiltInRustTests(): Promise<{
	total: number;
	passed: number;
	failed: number;
	results: unknown;
}> {
	const wasm = await loadWasmModule();
	const results = wasm.runRustTests();
	return {
		total: results.total(),
		passed: results.passed(),
		failed: results.failed(),
		results: JSON.parse(results.toJson()),
	};
}
