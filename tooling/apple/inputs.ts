// What the Apple bindings are generated from, pinned: the symbol graphs Swift extracts from one
// Xcode's SDKs, for each platform. What is extracted is kept under `RYDSHIFT_APPLE_INPUTS` (by
// default `target/apple-inputs`), by the Xcode build, so a second run reads it there.
import { type Graph, parseGraph } from "./graph.ts";
import { codeUnitOrder } from "../bindings/order.ts";

/** The Xcode whose SDKs the bindings are of: Xcode 26.5. */
export const XCODE_BUILD = "17F42";

export const PLATFORMS = ["macos", "ios", "catalyst"] as const;
export type Platform = typeof PLATFORMS[number];

/** The modules extracted, each on the platforms that have it. Each module's graph has what it
 * declares, and a graph of what it adds to each module it extends (`Foundation@ObjectiveC`). */
export const EXTRACTED: readonly { readonly module: string; readonly on: readonly Platform[] }[] = [
	{ module: "ObjectiveC", on: PLATFORMS },
	{ module: "CoreFoundation", on: PLATFORMS },
	{ module: "CoreGraphics", on: PLATFORMS },
	{ module: "Foundation", on: PLATFORMS },
	{ module: "SwiftUICore", on: PLATFORMS },
	{ module: "SwiftUI", on: PLATFORMS },
	{ module: "AppKit", on: ["macos"] },
	{ module: "UIKit", on: ["ios", "catalyst"] },
];

/** The modules whose types the bindings are on: an extension of any other module's types (Swift's
 * own, Darwin's) adds to nothing bound. */
export const BOUND_MODULES: ReadonlySet<string> = new Set(EXTRACTED.map((extracted) => extracted.module));

/** A platform's graphs: each module's own, and its extensions of the modules bound. */
export type PlatformGraphs = readonly Graph[];

export type Inputs = { readonly graphs: ReadonlyMap<Platform, PlatformGraphs>; readonly sdks: ReadonlyMap<Platform, Sdk> };

/** How Swift is told to build for a platform: its target, its SDK and where it finds frameworks. */
export type Sdk = { readonly target: string; readonly path: string; readonly flags: readonly string[] };

function cacheDirectory(): string {
	return Deno.env.get("RYDSHIFT_APPLE_INPUTS") ?? new URL("../../target/apple-inputs", import.meta.url).pathname;
}

async function output(command: string, args: readonly string[]): Promise<string> {
	const result = await new Deno.Command(command, { args: [...args], stdout: "piped", stderr: "piped" }).output();
	const decoder = new TextDecoder();
	if (!result.success) throw new Error(`\`${command} ${args.join(" ")}\` failed:\n${decoder.decode(result.stderr)}`);
	return decoder.decode(result.stdout).trim();
}

/** The Xcode `xcrun` runs is the one pinned: another's SDKs declare other APIs. */
async function checkXcode(): Promise<void> {
	const version = await output("xcodebuild", ["-version"]);
	const build = /Build version (\S+)/.exec(version)?.[1];
	if (build !== XCODE_BUILD) {
		throw new Error(`the bindings are generated from Xcode build ${XCODE_BUILD}, and xcodebuild is ${build ?? "of no build"}: select it, or raise the pin and generate again`);
	}
}

/** How Swift builds for `platform`, at the oldest version the runtime supports. */
export async function sdk(platform: Platform): Promise<Sdk> {
	switch (platform) {
		case "macos":
			return { target: "arm64-apple-macos15.0", path: await output("xcrun", ["--sdk", "macosx", "--show-sdk-path"]), flags: [] };
		case "ios":
			return { target: "arm64-apple-ios18.0", path: await output("xcrun", ["--sdk", "iphoneos", "--show-sdk-path"]), flags: [] };
		case "catalyst": {
			// Catalyst's UIKit is the Mac SDK's, under `System/iOSSupport`.
			const path = await output("xcrun", ["--sdk", "macosx", "--show-sdk-path"]);
			return {
				target: "arm64-apple-ios18.0-macabi",
				path,
				flags: ["-Fsystem", `${path}/System/iOSSupport/System/Library/Frameworks`, "-I", `${path}/System/iOSSupport/usr/lib/swift`],
			};
		}
	}
}

async function exists(path: string): Promise<boolean> {
	try {
		await Deno.stat(path);
		return true;
	} catch (error) {
		if (error instanceof Deno.errors.NotFound) return false;
		throw error;
	}
}

/** Extracts `module`'s graphs for `platform` into `directory`, where they are not already. */
async function extract(module: string, platform: Platform, target: Sdk, directory: string): Promise<void> {
	if (await exists(`${directory}/${module}.symbols.json`)) return;
	await Deno.mkdir(directory, { recursive: true });
	await output("xcrun", [
		"swift-symbolgraph-extract",
		"-module-name",
		module,
		"-target",
		target.target,
		"-sdk",
		target.path,
		...target.flags,
		"-minimum-access-level",
		"public",
		"-skip-synthesized-members",
		"-output-dir",
		directory,
		"-module-cache-path",
		`${directory}/../module-cache-${platform}`,
	]);
}

/** Whether the graph in `file` is one the bindings read: a module's own, or what it adds to a
 * module bound. */
export function isRead(file: string): boolean {
	const match = /^([A-Za-z]+)(?:@([A-Za-z_]+))?\.symbols\.json$/.exec(file);
	if (match === null) return false;
	const [, module, extended] = match;
	return module !== undefined && BOUND_MODULES.has(module) && (extended === undefined || BOUND_MODULES.has(extended));
}

export async function loadInputs(): Promise<Inputs> {
	await checkXcode();
	const root = `${cacheDirectory()}/${XCODE_BUILD}`;
	const graphs = new Map<Platform, PlatformGraphs>();
	const sdks = new Map<Platform, Sdk>();
	for (const platform of PLATFORMS) {
		const target = await sdk(platform);
		sdks.set(platform, target);
		const directory = `${root}/${platform}`;
		for (const extracted of EXTRACTED) if (extracted.on.includes(platform)) await extract(extracted.module, platform, target, directory);
		const files: string[] = [];
		for await (const entry of Deno.readDir(directory)) if (entry.isFile && isRead(entry.name)) files.push(entry.name);
		files.sort(codeUnitOrder);
		const read: Graph[] = [];
		for (const file of files) read.push(parseGraph(await Deno.readTextFile(`${directory}/${file}`), file));
		graphs.set(platform, read);
	}
	return { graphs, sdks };
}

/** Where what is worked out once from the inputs is kept: the probes' answers. */
export function cachePath(name: string): string {
	return `${cacheDirectory()}/${XCODE_BUILD}/${name}`;
}
