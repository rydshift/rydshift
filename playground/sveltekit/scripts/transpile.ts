#!/usr/bin/env bun
/**
 * Pre-test transpilation script
 *
 * Runs the rydshift transpiler to generate fresh TypeScript bindings
 * from Rust source code before running tests.
 */
import { $ } from "bun";
import * as path from "node:path";

const PLAYGROUND_DIR = path.resolve(import.meta.dirname, "..");
const ROOT_DIR = path.resolve(PLAYGROUND_DIR, "..", "..");
const RUST_APP_CRATE = "mirror";
const OUT_DIR = path.join(PLAYGROUND_DIR, "src/ts-bindings");

async function main() {
	console.log("=".repeat(60));
	console.log("  Transpiling Rust to TypeScript");
	console.log("=".repeat(60));
	console.log();

	console.log(`Crate:    ${RUST_APP_CRATE}`);
	console.log(`Output:   ${OUT_DIR}`);
	console.log();

	// Ensure output directory exists
	await $`mkdir -p ${OUT_DIR}`;

	// Check Rust code compiles
	console.log("[1/2] Checking Rust code...");
	await $`cargo check -p ${RUST_APP_CRATE}`.cwd(ROOT_DIR);

	// Run transpiler
	console.log("[2/2] Running transpiler...");
	await $`cargo rust2ts --crate ${RUST_APP_CRATE} -o ${OUT_DIR}`.cwd(ROOT_DIR);

	console.log();
	console.log("Transpilation complete!");
}

main().catch((error) => {
	console.error("Transpilation failed:", error);
	process.exit(1);
});
