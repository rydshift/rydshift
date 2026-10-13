#!/usr/bin/env -S deno run -A
/**
 * Pre-test translation for the vanilla playground.
 *
 * Compiles the playground's Rust crate with rydshift, then bundles the generated TypeScript
 * and the runtime it imports into the one JavaScript module the page loads.
 */
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const PLAYGROUND_DIR = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const ROOT_DIR = resolve(PLAYGROUND_DIR, "..", "..");
const MANIFEST = join(PLAYGROUND_DIR, "rust/Cargo.toml");
const GENERATED_DIR = join(PLAYGROUND_DIR, "generated");
const ENTRY = join(GENERATED_DIR, "index.ts");
const BUNDLE = join(GENERATED_DIR, "lib.js");

async function run(command: string, args: string[], cwd: string): Promise<void> {
	const { code } = await new Deno.Command(command, { args, cwd }).spawn().status;
	if (code !== 0) {
		throw new Error(`${command} ${args.join(" ")} exited with ${code}`);
	}
}

async function main(): Promise<void> {
	console.log(`Manifest: ${MANIFEST}`);
	console.log(`Output:   ${BUNDLE}`);

	console.log("[1/3] Building the runtime...");
	await run("pixi", ["run", "build:mirror"], ROOT_DIR);

	console.log("[2/3] Compiling Rust to TypeScript...");
	await run(
		"cargo",
		["run", "--quiet", "--bin", "rydshift", "--", "build", "--manifest-path", MANIFEST, "--out", GENERATED_DIR],
		ROOT_DIR,
	);

	console.log("[3/3] Bundling for the browser...");
	await run("deno", ["bundle", "--platform", "browser", "--output", BUNDLE, ENTRY], ROOT_DIR);

	console.log("Translation complete.");
}

main().catch((error) => {
	console.error("Translation failed:", error);
	Deno.exit(1);
});
