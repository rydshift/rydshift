#!/usr/bin/env -S deno run -A
/**
 * Translation for one of the Apple playground's apps: `appkit`, `uikit`, which runs on iOS and
 * Mac Catalyst, or `swiftui`, which runs on the Mac too.
 *
 * Translates the app's Rust crate to Swift, writes the Swift package the app builds it from, each
 * crate a module of its own, and generates the app's Xcode project around them. The UIKit app is
 * translated for iOS and for Mac Catalyst, the SwiftUI app for the Mac as well, and one package
 * serves every platform: a file the translations write alike is written once, and one they write
 * otherwise once for each, under the condition Swift compiles it on that platform by.
 *
 * usage: deno run -A scripts/transpile.ts <appkit | uikit | swiftui>
 */
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const PLAYGROUND_DIR = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const ROOT_DIR = resolve(PLAYGROUND_DIR, "..", "..");

/** A platform an app is translated for: its configuration, and the condition Swift compiles what
 * is written for it alone by. */
type Platform = { readonly config: string; readonly condition: string };

const MACOS: Platform = { config: "rydshift.macos.toml", condition: "os(macOS)" };
const IOS: Platform = { config: "rydshift.ios.toml", condition: "os(iOS) && !targetEnvironment(macCatalyst)" };
const CATALYST: Platform = { config: "rydshift.maccatalyst.toml", condition: "targetEnvironment(macCatalyst)" };

/** Each app: its crate, and each platform it is translated for. */
const APPS: Readonly<Record<string, { readonly crate: string; readonly platforms: readonly Platform[] }>> = {
	appkit: { crate: "playground_appkit", platforms: [{ ...MACOS, config: "rydshift.toml" }] },
	uikit: { crate: "playground_uikit", platforms: [IOS, CATALYST] },
	swiftui: { crate: "playground_swiftui", platforms: [MACOS, IOS, CATALYST] },
};

const APP = Deno.args[0] ?? "";
const app = APPS[APP];
if (app === undefined) throw new Error(`usage: transpile.ts <${Object.keys(APPS).join(" | ")}>`);
const APP_DIR = join(PLAYGROUND_DIR, APP);
const MANIFEST = join(APP_DIR, "rust/Cargo.toml");
const GENERATED_DIR = join(APP_DIR, "generated");
const CRATE = app.crate;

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
		// Rust's borrow checker proved each access exclusive, so a release build checks none as it
		// runs; a debug build, and the conformance suite, check each, as an oracle of aliasing.
		const settings = `swiftSettings: [.unsafeFlags(["-enforce-exclusivity=unchecked"], .when(configuration: .release))]`;
		return `        .target(name: ${JSON.stringify(target.name)}, dependencies: [${dependencies}], path: ${JSON.stringify(target.path)}, ${settings}),`;
	});
	return `// swift-tools-version: 6.3
// Written by scripts/transpile.ts: the playground crate's translation, and the crates it uses.

import PackageDescription

let package = Package(
    name: "Generated",
    platforms: [.macOS(.v15), .iOS(.v18), .macCatalyst(.v18)],
    products: [.library(name: ${JSON.stringify(CRATE)}, targets: [${JSON.stringify(CRATE)}])],
    dependencies: [.package(path: "../../../../mirror/swift")],
    targets: [
${written.join("\n")}
    ]
)
`;
}

/** Every file under `directory`, by its path from it, with its text. */
async function tree(directory: string): Promise<Map<string, string>> {
	const files = new Map<string, string>();
	const pending = [directory];
	for (let next = pending.pop(); next !== undefined; next = pending.pop()) {
		for await (const entry of Deno.readDir(next)) {
			const path = join(next, entry.name);
			if (entry.isDirectory) pending.push(path);
			else files.set(relative(directory, path), await Deno.readTextFile(path));
		}
	}
	return files;
}

/** Translates the crate with `config` into `out`, its dependencies under `out/deps`. */
async function translate(config: string, out: string): Promise<void> {
	// The launcher, the driver and the Swift back end's plugin built from the tree, which
	// `pixi run apple:transpile:<app>` builds first.
	const built = join(ROOT_DIR, "target/debug");
	await emptied(out);
	await run(join(built, "cargo-rydshift"), ["build", "--manifest-path", MANIFEST, "--out", out], ROOT_DIR, {
		RYDSHIFT_DRIVER: join(built, "rydshift-driver"),
		RYDSHIFT_PLUGIN: join(built, "rydshift-swift"),
		RYDSHIFT_CONFIG: join(APP_DIR, "rust", config),
	});
}

/** The files of `translations`, one of each platform's: what every platform writes alike as it is,
 * and what they write otherwise as the text of each, under the condition of its platforms. */
function merged(translations: readonly { readonly platform: Platform; readonly files: Map<string, string> }[]): Map<string, string> {
	const paths = new Set(translations.flatMap(({ files }) => [...files.keys()]));
	const files = new Map<string, string>();
	for (const path of [...paths].sort()) {
		// The platforms that write each text of the file, in the order the app names them.
		const texts = new Map<string | null, Platform[]>();
		for (const { platform, files: written } of translations) {
			const text = written.get(path) ?? null;
			texts.set(text, [...(texts.get(text) ?? []), platform]);
		}
		const [only] = texts.keys();
		if (texts.size === 1 && only !== null && only !== undefined) {
			files.set(path, only);
			continue;
		}
		const branches = [...texts].filter((entry): entry is [string, Platform[]] => entry[0] !== null);
		const conditioned = branches.map(([text, platforms], index) => {
			const condition = platforms.map((platform) => `(${platform.condition})`).join(" || ");
			return `${index === 0 ? "#if" : "#elseif"} ${condition}\n${text}`;
		});
		files.set(path, `${conditioned.join("")}#endif\n`);
	}
	return files;
}

async function main(): Promise<void> {
	// A module the crate no longer has must not leave its file behind.
	await emptied(GENERATED_DIR);
	/** Where the crate's own modules go: the package's library target. */
	const crateDir = join(GENERATED_DIR, "crate");
	/** Where the crates it uses go, each a target of its own beside it, not inside it. */
	const depsDir = join(GENERATED_DIR, "deps");

	console.log("[1/3] Translating the crate...");
	const translations: { readonly platform: Platform; readonly files: Map<string, string> }[] = [];
	for (const platform of app.platforms) {
		const out = join(ROOT_DIR, "target/apple-playground", APP, platform.config);
		await translate(platform.config, out);
		const files = await tree(out);
		// A program that aborts on a panic links the runtime written for it, which each project's
		// `Runtime` package is not.
		if (files.has("runtime.txt")) {
			throw new Error(`the ${APP} crate aborts on a panic, so it links mirror/swift-aborting, but its project builds over mirror/swift`);
		}
		translations.push({ platform, files });
	}
	for (const [path, text] of merged(translations)) {
		await Deno.mkdir(dirname(join(crateDir, path)), { recursive: true });
		await Deno.writeTextFile(join(crateDir, path), text);
	}

	console.log("[2/3] Writing the package...");
	try {
		await Deno.rename(join(crateDir, "deps"), depsDir);
	} catch (error) {
		if (!(error instanceof Deno.errors.NotFound)) throw error;
	}
	const dependencies: Target[] = [];
	try {
		for await (const entry of Deno.readDir(depsDir)) {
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
	const used = await imports(crateDir);
	targets.push({ name: CRATE, path: "crate", uses: [...used].filter((name) => modules.has(name)).sort() });
	await Deno.writeTextFile(join(GENERATED_DIR, "Package.swift"), manifest(targets));

	console.log("[3/3] Generating the Xcode project...");
	await run("xcodegen", ["generate", "--spec", join(APP_DIR, "project.yml"), "--project", APP_DIR], ROOT_DIR);
}

await main();
