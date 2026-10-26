// The size of each fixture module's program once Vite has bundled it against a runtime.
// usage: node bundle-size.ts [--mirror <index.ts>] [--fixtures <dir>] [--sources] <module> ...
// `--sources` also lists what each source file contributes before minifying.
import { relative, resolve } from "node:path";
import { parseArgs } from "node:util";
import { gzipSync } from "node:zlib";
import { bundle, ROOT } from "./bundle.ts";

const { values, positionals } = parseArgs({
	allowPositionals: true,
	options: {
		mirror: { type: "string", default: resolve(ROOT, "mirror/typescript/src/index.ts") },
		fixtures: { type: "string", default: resolve(ROOT, "target/conformance/typescript/fixtures") },
		sources: { type: "boolean", default: false },
	},
});
if (positionals.length === 0) {
	throw new Error("usage: node bundle-size.ts [--mirror <index.ts>] [--fixtures <dir>] [--sources] <module> ...");
}

/** An entry that runs one fixture module's `main`, so everything it reaches is kept. */
function entryOf(module: string): string {
	return `import { main } from ${JSON.stringify(resolve(values.fixtures, `${module}.ts`))};\nmain();\n`;
}

console.log(`${"module".padEnd(28)}${"minified".padStart(10)}${"gzip".padStart(10)}`);
for (const module of positionals) {
	const { code } = await bundle(entryOf(module), values.mirror, true);
	const minified = Buffer.byteLength(code);
	const gzip = gzipSync(code).length;
	console.log(`${module.padEnd(28)}${String(minified).padStart(10)}${String(gzip).padStart(10)}`);
	if (!values.sources) continue;
	const { sources } = await bundle(entryOf(module), values.mirror, false);
	const largestFirst = [...sources].filter(([, bytes]) => bytes > 0).sort((left, right) => right[1] - left[1]);
	for (const [id, bytes] of largestFirst) {
		console.log(`${String(bytes).padStart(12)}  ${relative(ROOT, id)}`);
	}
}
