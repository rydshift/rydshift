#!/usr/bin/env -S deno run -A
/**
 * Pre-test transpilation script for Vanilla playground
 *
 * Runs the rydshift transpiler to generate fresh TypeScript
 * from Rust source code before running tests.
 */
import * as path from "node:path";

// Replaces bun's `$` shell. Throws on non-zero exit, like `$` does by default.
async function run(cmd: string, args: string[], cwd?: string): Promise<void> {
	const { code } = await new Deno.Command(cmd, { args, cwd }).spawn().status;
	if (code !== 0) {
		throw new Error(`${cmd} ${args.join(" ")} exited with ${code}`);
	}
}

const PLAYGROUND_DIR = path.resolve(import.meta.dirname!, "..");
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
	await Deno.mkdir(path.dirname(JS_OUTPUT), { recursive: true });

	// Run transpiler (--no-expand since this is a standalone crate without macros)
	// Note: We skip cargo check because rydshift supports extern "JavaScript" blocks
	// which rustc doesn't recognize. rydshift only needs to parse the Rust source.
	console.log("[1/1] Running transpiler...");
	await run(
		"cargo",
		["run", "--release", "--bin", "rydshift", "--", "--no-expand", RUST_INPUT, JS_OUTPUT],
		ROOT_DIR,
	);

	console.log();
	console.log("Transpilation complete!");
}

main().catch((error) => {
	console.error("Transpilation failed:", error);
	Deno.exit(1);
});
