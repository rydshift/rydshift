#!/usr/bin/env -S deno run -A
/**
 * Translation for the Apple playground.
 *
 * Translates the playground's Rust crate to Swift, writes the Swift package the app builds it
 * from, each crate a module of its own, and generates the Xcode project around them.
 */
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const PLAYGROUND_DIR = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const ROOT_DIR = resolve(PLAYGROUND_DIR, "..", "..");
const MANIFEST = join(PLAYGROUND_DIR, "rust/Cargo.toml");
const GENERATED_DIR = join(PLAYGROUND_DIR, "generated");
/** Where the crate's own modules go: the package's library target. */
const CRATE_DIR = join(GENERATED_DIR, "crate");
/** Where the crates it uses go, each a target of its own beside it, not inside it. */
const DEPS_DIR = join(GENERATED_DIR, "deps");
const CRATE = "playground_apple";

async function run(command: string, args: string[], cwd: string, env: Record<string, string> = {}): Promise<void> {
	const { code } = await new Deno.Command(command, { args, cwd, env }).spawn().status;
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

/** A dependency's Swift module: its directory's name with every other character an underscore,
 * as the back end names it (`rydshift_swift/src/paths.rs`). */
function moduleOf(directory: string): string {
	return directory.replace(/[^A-Za-z0-9]/g, "_");
}

/** The modules the Swift files in `directory` import. */
async function imports(directory: string): Promise<Set<string>> {
	const found = new Set<string>();
	for await (const entry of Deno.readDir(directory)) {
		if (!entry.isFile || !entry.name.endsWith(".swift")) continue;
		const text = await Deno.readTextFile(join(directory, entry.name));
		for (const line of text.split("\n")) {
			const imported = /^import (\w+)$/.exec(line.trim())?.[1];
			if (imported !== undefined) found.add(imported);
		}
	}
	return found;
}

type Target = { readonly name: string; readonly path: string; readonly uses: readonly string[] };

/** The package the app builds the translation from, over the runtime's. */
function manifest(targets: readonly Target[]): string {
	const runtime = [`.product(name: "RydshiftMirror", package: "swift")`, `.product(name: "RydshiftApple", package: "swift")`];
	const written = targets.map((target) => {
		const dependencies = [...runtime, ...target.uses.map((name) => JSON.stringify(name))].join(", ");
		return `        .target(name: ${JSON.stringify(target.name)}, dependencies: [${dependencies}], path: ${JSON.stringify(target.path)}),`;
	});
	return `// swift-tools-version: 6.3
// Written by scripts/transpile.ts: the playground crate's translation, and the crates it uses.

import PackageDescription

let package = Package(
    name: "Generated",
    platforms: [.macOS(.v15), .iOS(.v18), .macCatalyst(.v18)],
    products: [.library(name: ${JSON.stringify(CRATE)}, targets: [${JSON.stringify(CRATE)}])],
    dependencies: [.package(path: "../../../mirror/swift")],
    targets: [
${written.join("\n")}
    ]
)
`;
}

async function main(): Promise<void> {
	// A module the crate no longer has must not leave its file behind.
	await emptied(GENERATED_DIR);

	console.log("[1/3] Translating the crate...");
	// The launcher, the driver and the Swift back end's plugin built from the tree, which
	// `pixi run apple:transpile` builds first.
	const built = join(ROOT_DIR, "target/debug");
	await run(join(built, "cargo-rydshift"), ["build", "--manifest-path", MANIFEST, "--out", CRATE_DIR], ROOT_DIR, {
		RYDSHIFT_DRIVER: join(built, "rydshift-driver"),
		RYDSHIFT_PLUGIN: join(built, "rydshift-swift"),
	});

	console.log("[2/3] Writing the package...");
	try {
		await Deno.rename(join(CRATE_DIR, "deps"), DEPS_DIR);
	} catch (error) {
		if (!(error instanceof Deno.errors.NotFound)) throw error;
	}
	const dependencies: Target[] = [];
	try {
		for await (const entry of Deno.readDir(DEPS_DIR)) {
			if (entry.isDirectory) dependencies.push({ name: moduleOf(entry.name), path: `deps/${entry.name}`, uses: [] });
		}
	} catch (error) {
		if (!(error instanceof Deno.errors.NotFound)) throw error;
	}
	const modules = new Set(dependencies.map((dependency) => dependency.name));
	const targets: Target[] = [];
	for (const dependency of dependencies.sort((first, second) => first.name.localeCompare(second.name))) {
		const imported = await imports(join(GENERATED_DIR, dependency.path));
		targets.push({ ...dependency, uses: [...imported].filter((name) => name !== dependency.name && modules.has(name)).sort() });
	}
	const used = await imports(CRATE_DIR);
	targets.push({ name: CRATE, path: "crate", uses: [...used].filter((name) => modules.has(name)).sort() });
	await Deno.writeTextFile(join(GENERATED_DIR, "Package.swift"), manifest(targets));

	console.log("[3/3] Generating the Xcode project...");
	await run("xcodegen", ["generate", "--spec", join(PLAYGROUND_DIR, "project.yml"), "--project", PLAYGROUND_DIR], ROOT_DIR);
}

await main();
