// Bundles a module with Vite against one build of the runtime.
import { resolve } from "node:path";
import { build } from "vite";

export const ROOT = resolve(import.meta.dirname, "../..");
const ENTRY = "virtual:measured-entry";

export interface Bundle {
	code: string;
	/** Rendered bytes per source file, before minifying. */
	sources: Map<string, number>;
	/** The files the code loads beside itself, such as an island, by their name. */
	assets: Map<string, string | Uint8Array>;
}

/** Bundles `entry`, the source text of a module, with `@rydshift/mirror` resolved to `mirror`. */
export async function bundle(entry: string, mirror: string, minify: boolean): Promise<Bundle> {
	const result = await build({
		configFile: false,
		logLevel: "error",
		root: ROOT,
		// An asset the code loads is found beside the bundle, wherever that is written.
		base: "./",
		plugins: [{
			name: "measured-entry",
			resolveId: (id) => (id === ENTRY ? ENTRY : null),
			load: (id) => (id === ENTRY ? entry : null),
		}],
		resolve: { alias: { "@rydshift/mirror": resolve(mirror) } },
		build: { write: false, minify, modulePreload: false, assetsDir: "", rolldownOptions: { input: ENTRY } },
	});
	if (!("output" in result)) throw new Error("vite returned no single output");
	const sources = new Map<string, number>();
	const assets = new Map<string, string | Uint8Array>();
	let code = "";
	for (const part of result.output) {
		if (part.type === "asset") {
			assets.set(part.fileName, part.source);
			continue;
		}
		code += part.code;
		for (const [id, rendered] of Object.entries(part.modules)) {
			sources.set(id, (sources.get(id) ?? 0) + rendered.renderedLength);
		}
	}
	return { code, sources, assets };
}
