// Builds the island probe, a crate with islands written by hand, as the TypeScript back end's
// islands are built: for its target of 64-bit memory, against what the driver makes for it.

const TRIPLE = "wasm64-wasip1";
const root = new URL("..", import.meta.url).pathname;
const debug = `${root}target/debug`;
const listing = `${root}target/island-toolchain.json`;

interface Provided {
	triple: string;
	specification: string;
	native: string;
	sysroot: string;
}

function ran(command: string, args: string[], env: Record<string, string>): undefined {
	const { code } = new Deno.Command(command, { args, env, stdout: "inherit", stderr: "inherit" }).outputSync();
	if (code !== 0) throw new Error(`\`${command} ${args.join(" ")}\` failed with ${code}`);
}

function text(value: unknown, what: string): string {
	if (typeof value !== "string") throw new Error(`the island toolchain's listing gives no ${what}`);
	return value;
}

/** What the listing says of the target `triple`, with the sysroot of a program that unwinds. */
function provided(listed: unknown, triple: string): Provided {
	if (!Array.isArray(listed)) throw new Error("the island toolchain's listing is not a list");
	for (const entry of listed) {
		if (typeof entry !== "object" || entry === null) continue;
		const fields = new Map(Object.entries(entry));
		if (fields.get("triple") !== triple) continue;
		const sysroots = fields.get("sysroots");
		if (typeof sysroots !== "object" || sysroots === null) throw new Error("the island toolchain's listing gives no sysroots");
		return {
			triple,
			specification: text(fields.get("specification"), "specification"),
			native: text(fields.get("native"), "C library"),
			sysroot: text(new Map(Object.entries(sysroots)).get("throw"), "sysroot that unwinds"),
		};
	}
	throw new Error(`the island toolchain's listing has no ${triple}`);
}

ran(`${debug}/cargo-rydshift`, ["island-toolchain", "--backend", "typescript", "--out", listing], {
	RYDSHIFT_DRIVER: `${debug}/rydshift-driver`,
	RYDSHIFT_PLUGIN_DIR: debug,
});
const target = provided(JSON.parse(Deno.readTextFileSync(listing)), TRIPLE);
ran("cargo", ["build", "-p", "island_probe", "-Zjson-target-spec", "--target", target.specification], {
	// The driver's standard library keeps maps of `RandomState` in insertion order, whose codec the
	// island's crates are compiled with, as the island's session compiles them.
	CARGO_ENCODED_RUSTFLAGS: ["--sysroot", target.sysroot, "-Cpanic=unwind", `-Lnative=${target.native}`, "--cfg", "rydshift_tables"].join("\u001f"),
	CARGO_PROFILE_DEV_CODEGEN_BACKEND: "llvm",
});
