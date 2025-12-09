#!/usr/bin/env bun
/**
 * Pre-test transpilation script for Vanilla playground
 *
 * Runs the rydshift transpiler to generate fresh TypeScript
 * from Rust source code before running tests.
 */
import { $ } from "bun";
import * as path from "node:path";

const PLAYGROUND_DIR = path.resolve(import.meta.dirname, "..");
const ROOT_DIR = path.resolve(PLAYGROUND_DIR, "..", "..");
const RUST_INPUT = path.join(ROOT_DIR, "mirror/rust/src/lib.rs");
const TS_OUTPUT = path.join(PLAYGROUND_DIR, "generated/mirror.ts");

async function main() {
	console.log("=".repeat(60));
	console.log("  Transpiling Rust to TypeScript (Vanilla Playground)");
	console.log("=".repeat(60));
	console.log();

	console.log(`Input:    ${RUST_INPUT}`);
	console.log(`Output:   ${TS_OUTPUT}`);
	console.log();

	// Ensure output directory exists
	await $`mkdir -p ${path.dirname(TS_OUTPUT)}`;

	// Check Rust code compiles
	console.log("[1/2] Checking Rust code...");
	await $`cargo check -p mirror`.cwd(ROOT_DIR);

	// Run transpiler
	console.log("[2/2] Running transpiler...");
	await $`cargo run --package rydshift -- ${RUST_INPUT} ${TS_OUTPUT}`.cwd(
		ROOT_DIR,
	);

	console.log();
	console.log("Transpilation complete!");
}

main().catch((error) => {
	console.error("Transpilation failed:", error);
	process.exit(1);
});
