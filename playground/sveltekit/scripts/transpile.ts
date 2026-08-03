#!/usr/bin/env -S deno run -A
/**
 * Pre-test transpilation script
 *
 * Runs the rydshift transpiler to generate fresh TypeScript bindings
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
	await Deno.mkdir(OUT_DIR, { recursive: true });

	// Check Rust code compiles
	console.log("[1/2] Checking Rust code...");
	await run("cargo", ["check", "-p", RUST_APP_CRATE], ROOT_DIR);

	// Run transpiler
	console.log("[2/2] Running transpiler...");
	await run("cargo", ["rust2ts", "--crate", RUST_APP_CRATE, "-o", OUT_DIR], ROOT_DIR);

	console.log();
	console.log("Transpilation complete!");
}

main().catch((error) => {
	console.error("Transpilation failed:", error);
	Deno.exit(1);
});
