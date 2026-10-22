#!/usr/bin/env -S deno run -A
/**
 * Pre-test translation for the vanilla playground.
 *
 * Compiles the playground's Rust crate with rydshift, then bundles the generated TypeScript
 * and the runtime it imports into the one JavaScript module the page loads.
 */
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const PLAYGROUND_DIR = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const ROOT_DIR = resolve(PLAYGROUND_DIR, "..", "..");
const MANIFEST = join(PLAYGROUND_DIR, "rust/Cargo.toml");
const GENERATED_DIR = join(PLAYGROUND_DIR, "generated");
const ENTRY = join(GENERATED_DIR, "index.ts");
const BUNDLE = join(GENERATED_DIR, "lib.js");
const WORKERS_DIR = join(GENERATED_DIR, "workers");
/** The runtime's workers of an island's threads, which it starts from beside the module that asks. */
const RUNTIME_WORKERS = ["spawner", "thread"].map((name) => ({
	entry: join(ROOT_DIR, "mirror/typescript/dist/island", `${name}.js`),
	bundle: join(GENERATED_DIR, "island", `${name}.js`),
}));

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

/** The modules the build wrote for workers: `<module>.worker.<function>.ts`. */
async function workerModules(directory: string): Promise<string[]> {
	const found: string[] = [];
	for await (const entry of Deno.readDir(directory)) {
		const path = join(directory, entry.name);
		if (entry.isDirectory) found.push(...(await workerModules(path)));
		else if (entry.name.includes(".worker.") && entry.name.endsWith(".ts")) found.push(path);
	}
	return found;
}

async function main(): Promise<void> {
	console.log(`Manifest: ${MANIFEST}`);
	console.log(`Output:   ${BUNDLE}`);

	// A module the crate no longer has must not leave its file behind.
	await emptied(GENERATED_DIR);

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
	// A worker loads a module of its own, which the program names by its `.ts` path: each is a
	// bundle of its own, which the server answers that path with.
	for (const worker of await workerModules(GENERATED_DIR)) {
		const bundled = join(WORKERS_DIR, relative(GENERATED_DIR, worker).replace(/\.ts$/, ".js"));
		await run("deno", ["bundle", "--platform", "browser", "--output", bundled, worker], ROOT_DIR);
	}
	for (const { entry, bundle } of RUNTIME_WORKERS) {
		await run("deno", ["bundle", "--platform", "browser", "--output", bundle, entry], ROOT_DIR);
	}

	console.log("Translation complete.");
}

main().catch((error) => {
	console.error("Translation failed:", error);
	Deno.exit(1);
});
