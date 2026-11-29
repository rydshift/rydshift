// What the location scripts share: the oracle's output, read, and where the toolchain keeps the
// standard library's source.
export const ROOT = new URL("../../../", import.meta.url);
const ORACLE = new URL("target/oracle/location_oracle", ROOT);

export type Location = { file: string; line: number; column: number };

/** What the oracle wrote: where each site it reached panicked, and the sites no run can reach. */
export type Oracle = { locations: Map<string, Location>; unreachable: Set<string> };

export async function output(command: Deno.Command): Promise<string> {
	const result = await command.output();
	if (!result.success) {
		await Deno.stderr.write(result.stderr);
		throw new Error(`command failed with ${result.code}`);
	}
	return new TextDecoder().decode(result.stdout);
}

export async function runOracle(): Promise<Oracle> {
	const text = await output(new Deno.Command(ORACLE, { stdout: "piped", stderr: "piped" }));
	const locations = new Map<string, Location>();
	const unreachable = new Set<string>();
	for (const row of text.trimEnd().split("\n")) {
		const fields = row.split("\t");
		const [name, file, line, column] = fields;
		if (fields.length === 2 && name !== undefined && file === "unreachable") {
			unreachable.add(name);
			continue;
		}
		if (fields.length !== 4) throw new Error(`the location oracle wrote an invalid row: ${row}`);
		if (name === undefined || file === undefined || line === undefined || column === undefined) {
			throw new Error(`the location oracle omitted a field: ${row}`);
		}
		locations.set(name, { file, line: Number(line), column: Number(column) });
	}
	return { locations, unreachable };
}

/** The directory the toolchain's `rust-src` keeps the standard library's source in. */
export async function sourceBase(): Promise<string> {
	const sysroot = (await output(new Deno.Command("rustc", { args: ["--print", "sysroot"], stdout: "piped", stderr: "piped" }))).trim();
	return `${sysroot}/lib/rustlib/src/rust/`;
}

/** The full commit of the toolchain's rustc. */
export async function commit(): Promise<string> {
	const text = await output(new Deno.Command("rustc", { args: ["-vV"], stdout: "piped", stderr: "piped" }));
	const line = text.split("\n").find((candidate) => candidate.startsWith("commit-hash: "));
	if (line === undefined) throw new Error("rustc -vV names no commit");
	return line.slice("commit-hash: ".length).trim();
}
