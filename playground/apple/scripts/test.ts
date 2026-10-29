#!/usr/bin/env -S deno run -A
/**
 * One of the Apple playground's UI tests: the app built with the Swift toolchain `.swift-version`
 * pins, which swiftly installs where Xcode finds toolchains, and driven by XCUITest on the
 * destination. `scripts/transpile.ts` generates the app's project first.
 *
 * usage: deno run -A scripts/test.ts <macos | ios | catalyst | swiftui-macos | swiftui-ios | swiftui-catalyst>
 */
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const PLAYGROUND_DIR = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const ROOT_DIR = resolve(PLAYGROUND_DIR, "..", "..");

/** The simulator iOS tests run on: `RYDSHIFT_IOS_SIMULATOR`, or the first iPhone available. */
async function simulator(): Promise<string> {
	const named = Deno.env.get("RYDSHIFT_IOS_SIMULATOR");
	if (named !== undefined) return named;
	const listed = await new Deno.Command("xcrun", { args: ["simctl", "list", "devices", "available", "--json"], stdout: "piped" }).output();
	if (!listed.success) throw new Error("`xcrun simctl list` failed, which finds the simulator iOS tests run on");
	const devices: Record<string, { name: string }[]> = JSON.parse(new TextDecoder().decode(listed.stdout)).devices;
	const iphone = Object.entries(devices)
		.filter(([runtime]) => runtime.includes("iOS"))
		.flatMap(([, available]) => available)
		.find((device) => device.name.startsWith("iPhone"));
	if (iphone === undefined) throw new Error("no iPhone simulator is available: install one, or name one with RYDSHIFT_IOS_SIMULATOR");
	return iphone.name;
}

/** Each destination: the app it tests, its project and scheme, and where xcodebuild runs it. */
const DESTINATIONS: Readonly<Record<string, () => Promise<{ app: string; project: string; scheme: string; destination: string }>>> = {
	macos: async () => ({ app: "appkit", project: "AppKitPlayground", scheme: "AppKitPlayground", destination: "platform=macOS" }),
	ios: async () => ({ app: "uikit", project: "UIKitPlayground", scheme: "UIKitPlayground", destination: `platform=iOS Simulator,name=${await simulator()}` }),
	catalyst: async () => ({ app: "uikit", project: "UIKitPlayground", scheme: "UIKitPlayground", destination: "platform=macOS,variant=Mac Catalyst" }),
	"swiftui-macos": async () => ({ app: "swiftui", project: "SwiftUIPlayground", scheme: "SwiftUIPlayground", destination: "platform=macOS" }),
	"swiftui-ios": async () => ({ app: "swiftui", project: "SwiftUIPlayground", scheme: "SwiftUIPlaygroundMobile", destination: `platform=iOS Simulator,name=${await simulator()}` }),
	"swiftui-catalyst": async () => ({ app: "swiftui", project: "SwiftUIPlayground", scheme: "SwiftUIPlaygroundMobile", destination: "platform=macOS,variant=Mac Catalyst" }),
};

const chosen = DESTINATIONS[Deno.args[0] ?? ""];
if (chosen === undefined) throw new Error(`usage: test.ts <${Object.keys(DESTINATIONS).join(" | ")}>`);
const { app, project, scheme, destination } = await chosen();
const version = (await Deno.readTextFile(join(ROOT_DIR, ".swift-version"))).trim();
const args = [
	"test",
	"-toolchain",
	`swift-${version}-RELEASE`,
	"-project",
	join(PLAYGROUND_DIR, app, `${project}.xcodeproj`),
	"-scheme",
	scheme,
	"-destination",
	destination,
	"-derivedDataPath",
	join(ROOT_DIR, "target/apple-playground", app, "derived"),
];
const { code } = await new Deno.Command("xcodebuild", { args, cwd: ROOT_DIR }).spawn().status;
Deno.exit(code);
