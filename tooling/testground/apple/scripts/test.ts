#!/usr/bin/env -S deno run -A
/**
 * One of the Apple testground's UI tests: the app built with the Swift toolchain `.swift-version`
 * pins, which swiftly installs where Xcode finds toolchains, and driven by XCUITest on the
 * destination. `scripts/transpile.ts` generates the app's project first.
 *
 * usage: deno run -A scripts/test.ts <macos | ios | catalyst | swiftui-macos | swiftui-ios | swiftui-catalyst>
 */
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const APPLE_DIR = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const ROOT_DIR = resolve(APPLE_DIR, "..", "..", "..");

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

/**
 * The arguments that build with the toolchain of Swift `version`, which swiftly installs for the user or
 * for every user. Xcode knows a toolchain by its identifier alone, and builds with its own where it
 * knows none by a name. swift.org's has no libraries of Mac Catalyst's to link, so an app of its is
 * compiled by the toolchain and linked by Xcode, against the SDK's.
 */
async function toolchain(version: string, catalyst: boolean): Promise<string[]> {
	const directories = [join(Deno.env.get("HOME") ?? "", "Library/Developer/Toolchains"), "/Library/Developer/Toolchains"];
	for (const directory of directories) {
		const found = join(directory, `swift-${version}-RELEASE.xctoolchain`);
		const read = await new Deno.Command("/usr/bin/plutil", {
			args: ["-extract", "CFBundleIdentifier", "raw", join(found, "Info.plist")],
			stdout: "piped",
			stderr: "null",
		}).output();
		if (!read.success) continue;
		if (catalyst) return [`SWIFT_EXEC=${join(found, "usr/bin/swiftc")}`, "LIBRARY_SEARCH_PATHS=$(SDKROOT)/usr/lib/swift"];
		return ["-toolchain", new TextDecoder().decode(read.stdout).trim()];
	}
	throw new Error(`Swift ${version}, which .swift-version pins, is not installed where Xcode finds toolchains: \`swiftly install ${version}\``);
}

/** Where xcodebuild runs an app of Mac Catalyst's. */
const CATALYST = "platform=macOS,variant=Mac Catalyst";

/** Each destination: the app it tests, its project and scheme, and where xcodebuild runs it. */
const DESTINATIONS: Readonly<Record<string, () => Promise<{ app: string; project: string; scheme: string; destination: string }>>> = {
	macos: async () => ({ app: "appkit", project: "AppKitTestground", scheme: "AppKitTestground", destination: "platform=macOS" }),
	ios: async () => ({ app: "uikit", project: "UIKitTestground", scheme: "UIKitTestground", destination: `platform=iOS Simulator,name=${await simulator()}` }),
	catalyst: async () => ({ app: "uikit", project: "UIKitTestground", scheme: "UIKitTestground", destination: CATALYST }),
	"swiftui-macos": async () => ({ app: "swiftui", project: "SwiftUITestground", scheme: "SwiftUITestground", destination: "platform=macOS" }),
	"swiftui-ios": async () => ({ app: "swiftui", project: "SwiftUITestground", scheme: "SwiftUITestgroundMobile", destination: `platform=iOS Simulator,name=${await simulator()}` }),
	"swiftui-catalyst": async () => ({ app: "swiftui", project: "SwiftUITestground", scheme: "SwiftUITestgroundMobile", destination: CATALYST }),
};

const chosen = DESTINATIONS[Deno.args[0] ?? ""];
if (chosen === undefined) throw new Error(`usage: test.ts <${Object.keys(DESTINATIONS).join(" | ")}>`);
const { app, project, scheme, destination } = await chosen();
const version = (await Deno.readTextFile(join(ROOT_DIR, ".swift-version"))).trim();
const args = [
	"test",
	...(await toolchain(version, destination === CATALYST)),
	"-project",
	join(APPLE_DIR, app, `${project}.xcodeproj`),
	"-scheme",
	scheme,
	"-destination",
	destination,
	"-derivedDataPath",
	join(ROOT_DIR, "target/apple-testground", app, "derived"),
];
// Xcode reads its environment as build settings, and pixi's names a compiler of its own (`CC`, `SDKROOT`,
// `MACOSX_DEPLOYMENT_TARGET`), so it is given only the session's.
const session = ["HOME", "USER", "LOGNAME", "SHELL", "TMPDIR", "LANG", "DEVELOPER_DIR"];
const env: Record<string, string> = { PATH: "/usr/bin:/bin:/usr/sbin:/sbin" };
for (const name of session) {
	const value = Deno.env.get(name);
	if (value !== undefined) env[name] = value;
}
const { code } = await new Deno.Command("xcodebuild", { args, cwd: ROOT_DIR, clearEnv: true, env }).spawn().status;
Deno.exit(code);
