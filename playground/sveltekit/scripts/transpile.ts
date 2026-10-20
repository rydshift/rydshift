#!/usr/bin/env -S deno run -A
/**
 * Pre-test translation for the SvelteKit playground.
 *
 * Compiles the playground's Rust crate with rydshift into `src/ts-bindings`, the TypeScript the
 * playground's components import.
 */
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const PLAYGROUND_DIR = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const ROOT_DIR = resolve(PLAYGROUND_DIR, "..", "..");
const MANIFEST = join(PLAYGROUND_DIR, "rust/Cargo.toml");
const OUT_DIR = join(PLAYGROUND_DIR, "src/ts-bindings");

async function run(command: string, args: string[], cwd: string): Promise<void> {
	const { code } = await new Deno.Command(command, { args, cwd }).spawn().status;
	if (code !== 0) {
		throw new Error(`${command} ${args.join(" ")} exited with ${code}`);
	}
}

/** Removes `directory` and what is in it: generated output, which a build writes afresh. */
async function emptied(directory: string): Promise<void> {
	try {
		await Deno.remove(directory, { recursive: true });
	} catch (error) {
		if (!(error instanceof Deno.errors.NotFound)) throw error;
	}
}

async function main(): Promise<void> {
	console.log(`Manifest: ${MANIFEST}`);
	console.log(`Output:   ${OUT_DIR}`);
	// A module the crate no longer has must not leave its file behind.
	await emptied(OUT_DIR);
	await run(
		"cargo",
		["run", "--quiet", "--bin", "rydshift", "--", "build", "--manifest-path", MANIFEST, "--out", OUT_DIR],
		ROOT_DIR,
	);
	console.log("Translation complete.");
}

main().catch((error) => {
	console.error("Translation failed:", error);
	Deno.exit(1);
});
