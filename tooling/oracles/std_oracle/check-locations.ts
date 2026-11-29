// Holds the standard-library locations the driver writes into a program, from its table and the
// session's own source map, to the native oracle built by the same rustc on this machine.
import { type Location, output, ROOT, runOracle } from "./locations.ts";

// The driver has no rpath: the launcher runs it with its toolchain's libraries on the path.
const LAUNCHER = new URL("target/debug/cargo-rydshift", ROOT);
const DRIVER = new URL("target/debug/rydshift-driver", ROOT);
const PLUGIN = new URL("target/debug/rydshift-swift", ROOT);

/** Every site of the generated table, by its family and field (`iterators.zipClone`). */
function generatedLocations(text: string): Map<string, Location> {
	const locations = new Map<string, Location>();
	const entry = /(\w+):\s*(?:RydshiftMirror\.)?(?:(\w+)Locations\(|Location\(file:\s*"((?:\\.|[^"\\])*)",\s*line:\s*\(?(\d+)(?:\s+as\s+Swift\.UInt32\))?,\s*column:\s*\(?(\d+)(?:\s+as\s+Swift\.UInt32\))?\))/g;
	let family: string | undefined;
	for (const match of text.matchAll(entry)) {
		const [name, familyType, encodedFile, line, column] = match.slice(1);
		if (name === undefined) throw new Error("the generated location table omitted a name");
		if (familyType !== undefined) {
			family = name;
			continue;
		}
		if (family === undefined) throw new Error(`the generated site ${name} is in no family`);
		if (encodedFile === undefined || line === undefined || column === undefined) {
			throw new Error(`the generated location of ${name} omitted a field`);
		}
		const file: unknown = JSON.parse(`"${encodedFile}"`);
		if (typeof file !== "string") throw new Error(`the generated file of ${name} is not text`);
		locations.set(`${family}.${name}`, { file, line: Number(line), column: Number(column) });
	}
	return locations;
}

/** The text of every Swift file under `directory`, a binary's root file being under `bin/`. */
async function swiftOf(directory: string): Promise<string> {
	let swift = "";
	for await (const entry of Deno.readDir(directory)) {
		const path = `${directory}/${entry.name}`;
		if (entry.isDirectory) swift += await swiftOf(path);
		else if (entry.isFile && entry.name.endsWith(".swift")) swift += await Deno.readTextFile(path);
	}
	return swift;
}

const temporary = await Deno.makeTempDir({ prefix: "rydshift-locations-" });
try {
	const source = `${temporary}/locations.rs`;
	const generated = `${temporary}/generated`;
	await Deno.writeTextFile(source, "fn main() {}\n");
	await output(new Deno.Command(LAUNCHER, {
		args: ["compile", "--backend", "swift", "--bin", source, "--out", generated],
		env: { RYDSHIFT_DRIVER: DRIVER.pathname, RYDSHIFT_PLUGIN: PLUGIN.pathname },
		stdout: "piped",
		stderr: "piped",
	}));

	const swift = await swiftOf(generated);
	const oracle = await runOracle();
	const generatedSites = generatedLocations(swift);
	for (const [name, location] of oracle.locations) {
		const found = generatedSites.get(name);
		if (found === undefined) throw new Error(`the generated table has no ${name}`);
		if (found.file !== location.file || found.line !== location.line || found.column !== location.column) {
			throw new Error(`${name}: driver wrote ${found.file}:${found.line}:${found.column}, oracle wrote ${location.file}:${location.line}:${location.column}`);
		}
	}
	for (const name of oracle.unreachable) {
		if (!generatedSites.has(name)) throw new Error(`the generated table has no ${name}`);
	}
	for (const name of generatedSites.keys()) {
		if (!oracle.locations.has(name) && !oracle.unreachable.has(name)) {
			throw new Error(`the oracle neither located ${name} nor lists it as unreachable`);
		}
	}
	console.log(`checked ${oracle.locations.size} standard-library panic locations, ${oracle.unreachable.size} unreachable`);
} finally {
	await Deno.remove(temporary, { recursive: true });
}
