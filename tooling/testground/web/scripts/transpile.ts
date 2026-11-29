#!/usr/bin/env -S deno run -A
/**
 * Builds the web testground as a project of a user's would be: translates the crate, installs the
 * runtime as the package `npm pack` makes of it rather than the workspace's link, so the bundle
 * reads only what the published package holds, and bundles the output and the runtime it imports
 * into the modules the page and its workers load.
 */
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const WEB_DIR = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const ROOT_DIR = resolve(WEB_DIR, "..", "..", "..");
const MANIFEST = join(WEB_DIR, "Cargo.toml");
const GENERATED_DIR = join(WEB_DIR, "generated");
const ENTRY = join(GENERATED_DIR, "index.ts");
const BUNDLE = join(GENERATED_DIR, "lib.js");
const WORKERS_DIR = join(GENERATED_DIR, "workers");
const RUNTIME_SOURCE = join(ROOT_DIR, "mirror/typescript");
const PACKED_DIR = join(GENERATED_DIR, "packed");
/** Where the bundle finds `@rydshift/mirror`: the package's own `node_modules`. */
const RUNTIME_INSTALLED = join(WEB_DIR, "node_modules/@rydshift/mirror");
/** The runtime's workers of an island's threads, which it starts from beside the module that asks. */
const RUNTIME_WORKERS = ["spawner", "thread"].map((name) => ({
	entry: join(RUNTIME_INSTALLED, "dist/island", `${name}.js`),
	bundle: join(GENERATED_DIR, "island", `${name}.js`),
}));

async function run(command: string, args: string[], cwd: string): Promise<void> {
	const { code } = await new Deno.Command(command, { args, cwd }).spawn().status;
	if (code !== 0) {
		throw new Error(`${command} ${args.join(" ")} exited with ${code}`);
	}
}

/** What `command` printed, once it succeeded. */
async function output(command: string, args: string[], cwd: string): Promise<string> {
	const { code, stdout } = await new Deno.Command(command, { args, cwd, stderr: "inherit" }).output();
	if (code !== 0) {
		throw new Error(`${command} ${args.join(" ")} exited with ${code}`);
	}
	return new TextDecoder().decode(stdout);
}

/** Removes `path` and what is in it, a link without what it points to. */
async function removed(path: string): Promise<void> {
	try {
		await Deno.remove(path, { recursive: true });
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

/** Packs the built runtime and unpacks the tarball where a package manager installs it. */
async function installRuntime(): Promise<void> {
	await Deno.mkdir(PACKED_DIR, { recursive: true });
	const packed: unknown = JSON.parse(await output("npm", ["pack", "--json", "--pack-destination", PACKED_DIR], RUNTIME_SOURCE));
	const filename = Array.isArray(packed) && typeof packed[0]?.filename === "string" ? packed[0].filename : undefined;
	if (filename === undefined) throw new Error(`npm pack named no tarball: ${JSON.stringify(packed)}`);
	await removed(RUNTIME_INSTALLED);
	await Deno.mkdir(RUNTIME_INSTALLED, { recursive: true });
	await run("tar", ["-xzf", join(PACKED_DIR, filename), "-C", RUNTIME_INSTALLED, "--strip-components=1"], WEB_DIR);
}

async function main(): Promise<void> {
	// A module the crate no longer has must not leave its file behind.
	await removed(GENERATED_DIR);

	console.log("[1/4] Building the runtime...");
	await run("pixi", ["run", "build:mirror"], ROOT_DIR);

	console.log("[2/4] Installing the runtime as its package...");
	await installRuntime();

	console.log("[3/4] Compiling Rust to TypeScript...");
	await run("pixi", ["run", "rydshift", "build", "--manifest-path", MANIFEST, "--out", GENERATED_DIR], ROOT_DIR);

	console.log("[4/4] Bundling for the browser...");
	await run("deno", ["bundle", "--platform", "browser", "--output", BUNDLE, ENTRY], WEB_DIR);
	// A worker loads a module of its own, which the program names by its `.ts` path: each is a
	// bundle of its own, which the server answers that path with.
	for (const worker of await workerModules(GENERATED_DIR)) {
		const bundled = join(WORKERS_DIR, relative(GENERATED_DIR, worker).replace(/\.ts$/, ".js"));
		await run("deno", ["bundle", "--platform", "browser", "--output", bundled, worker], WEB_DIR);
	}
	for (const { entry, bundle } of RUNTIME_WORKERS) {
		await run("deno", ["bundle", "--platform", "browser", "--output", bundle, entry], WEB_DIR);
	}
}

main().catch((error) => {
	console.error("The build failed:", error);
	Deno.exit(1);
});
