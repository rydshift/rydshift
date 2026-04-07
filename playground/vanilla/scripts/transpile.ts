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
const RUST_INPUT = path.join(PLAYGROUND_DIR, "rust/src/lib.rs");
const JS_OUTPUT = path.join(PLAYGROUND_DIR, "generated/lib.js");

async function main() {
	console.log("=".repeat(60));
	console.log("  Transpiling Rust to JavaScript (Vanilla Playground)");
	console.log("=".repeat(60));
	console.log();

	console.log(`Input:    ${RUST_INPUT}`);
	console.log(`Output:   ${JS_OUTPUT}`);
	console.log();

	// Ensure output directory exists
	await $`mkdir -p ${path.dirname(JS_OUTPUT)}`;

	// Run transpiler (--no-expand since this is a standalone crate without macros)
	// Note: We skip cargo check because rydshift supports extern "JavaScript" blocks
	// which rustc doesn't recognize. rydshift only needs to parse the Rust source.
	console.log("[1/1] Running transpiler...");
	await $`cargo run --release --bin rydshift -- --no-expand ${RUST_INPUT} ${JS_OUTPUT}`.cwd(
		ROOT_DIR,
	);

	console.log();
	console.log("Transpilation complete!");
}

main().catch((error) => {
	console.error("Transpilation failed:", error);
	process.exit(1);
});
