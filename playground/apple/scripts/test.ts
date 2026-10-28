#!/usr/bin/env -S deno run -A
/**
 * The Apple playground's UI test on the Mac: the app built with the Swift toolchain
 * `.swift-version` pins, which swiftly installs where Xcode finds toolchains, and driven by
 * XCUITest. `scripts/transpile.ts` generates the project first.
 */
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const PLAYGROUND_DIR = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const ROOT_DIR = resolve(PLAYGROUND_DIR, "..", "..");

const version = (await Deno.readTextFile(join(ROOT_DIR, ".swift-version"))).trim();
const args = [
	"test",
	"-toolchain",
	`swift-${version}-RELEASE`,
	"-project",
	join(PLAYGROUND_DIR, "Playground.xcodeproj"),
	"-scheme",
	"AppKitPlayground",
	"-destination",
	"platform=macOS",
	"-derivedDataPath",
	join(ROOT_DIR, "target/apple-playground"),
];
const { code } = await new Deno.Command("xcodebuild", { args, cwd: ROOT_DIR }).spawn().status;
Deno.exit(code);
