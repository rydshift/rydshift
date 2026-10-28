// How a generator of bindings lays out what it writes: items packed into files that stay under
// the tree's line limit, which a module includes (`include!`), so one module holds them all and
// none lists another's names. `cargo fmt` does not follow an include, so each file is formatted
// itself.
import { fileName } from "./names.ts";

/** A rendered item, with the names it defines. */
export type Item = { readonly text: string; readonly defines: readonly string[] };

/** What a file holds at most before the next item starts a new one, leaving room for rustfmt. */
const FILE_LINES = 220;

/** Each item's text, packed into files by line count. */
export function pack(items: readonly Item[]): Item[][] {
	const files: Item[][] = [];
	let current: Item[] = [];
	let lines = 0;
	for (const item of items) {
		// rustfmt puts each parameter of a long signature on a line of its own.
		const count = item.text.split("\n").reduce((lines, line) => lines + (line.length > 96 ? line.split(",").length + 1 : 1), 0);
		if (current.length > 0 && lines + count > FILE_LINES) {
			files.push(current);
			current = [];
			lines = 0;
		}
		current.push(item);
		lines += count;
	}
	if (current.length > 0) files.push(current);
	return files;
}

/** Items packed into files under `directory`, each starting with `header`: their paths. */
export function parts(files: Map<string, string>, directory: string, header: string, items: readonly Item[]): string[] {
	const paths: string[] = [];
	for (const packed of pack(items)) {
		let name = fileName(packed[0]?.defines[0] ?? `part_${paths.length}`);
		while (paths.includes(`${directory}/${name}.rs`)) name += "_";
		const path = `${directory}/${name}.rs`;
		paths.push(path);
		files.set(path, `${header}${packed.map((item) => item.text).join("")}`);
	}
	return paths;
}

/** The `include!` of each of `paths`, as written in a file in `from`. */
export function includes(from: string, paths: readonly string[]): string {
	return paths.map((path) => `include!("${path.slice(from.length + 1)}");\n`).join("");
}

/** What a module's root includes at most before its includes are listed in files of their own. */
const ROOT_INCLUDES = 400;

/** `paths`, files in `directory`, as its root includes them: themselves while they are few, and
 * otherwise listed in files of includes (`includes_1.rs`), each starting with `header`, which the
 * root includes in their place. */
export function grouped(files: Map<string, string>, directory: string, header: string, paths: readonly string[]): string[] {
	if (paths.length <= ROOT_INCLUDES) return [...paths];
	const groups: string[] = [];
	for (let start = 0; start < paths.length; start += ROOT_INCLUDES) {
		const path = `${directory}/includes_${groups.length + 1}.rs`;
		files.set(path, `${header}${includes(directory, paths.slice(start, start + ROOT_INCLUDES))}`);
		groups.push(path);
	}
	return groups;
}

/** Empties a directory of generated files, which this run writes again. */
export async function cleared(directory: string): Promise<void> {
	try {
		await Deno.remove(directory, { recursive: true });
	} catch (error) {
		if (!(error instanceof Deno.errors.NotFound)) throw error;
	}
}

/** Writes each of `files` under `base`. */
export async function write(base: string, files: ReadonlyMap<string, string>): Promise<void> {
	for (const [path, text] of files) {
		const full = `${base}${path}`;
		await Deno.mkdir(full.slice(0, full.lastIndexOf("/")), { recursive: true });
		await Deno.writeTextFile(full, text);
	}
}

/** Formats each Rust file of `paths` under `base` itself: `cargo fmt` follows `mod`, and not what
 * a module includes. */
export async function formatted(base: string, paths: Iterable<string>, root: string): Promise<void> {
	const format = await new Deno.Command("rustfmt", { args: ["--edition", "2024", ...[...paths].map((path) => `${base}${path}`)], cwd: root }).output();
	if (!format.success) throw new Error(`rustfmt failed:\n${new TextDecoder().decode(format.stderr)}`);
}
