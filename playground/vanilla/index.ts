/**
 * Vanilla Playground Server
 *
 * Serves a page whose script calls JavaScript generated from the playground's Rust crate.
 */
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { playgroundPort } from "./port.ts";

const PLAYGROUND_DIR = dirname(fileURLToPath(import.meta.url));
const PORT = playgroundPort();

/**
 * The page is cross-origin isolated, so its island's threads can share memory. Everything it
 * loads is its own, so every response says the same.
 */
const ISOLATED = {
	"cross-origin-opener-policy": "same-origin",
	"cross-origin-embedder-policy": "require-corp",
};

/** The files the page loads, by request path. */
const FILES = new Map<string, { path: string; contentType: string }>([
	["/", { path: "public/index.html", contentType: "text/html; charset=utf-8" }],
	["/app.js", { path: "public/app.js", contentType: "text/javascript; charset=utf-8" }],
	["/generated/lib.js", { path: "generated/lib.js", contentType: "text/javascript; charset=utf-8" }],
	// The crate's island, which the generated library loads from beside itself.
	["/generated/vanilla_playground.wasm", { path: "generated/vanilla_playground.wasm", contentType: "application/wasm" }],
]);

Deno.serve({ port: PORT }, async (request) => {
	const { pathname } = new URL(request.url);
	if (pathname === "/api/test") {
		return Response.json({ status: "ok", message: "API is working" });
	}
	// A worker's module, which the program names by its `.ts` path, is answered with its bundle.
	const worker = /^\/generated\/(.+\.worker\.[^/]+)\.ts$/.exec(pathname);
	if (worker !== null) {
		return serve(`generated/workers/${worker[1]}.js`, "text/javascript; charset=utf-8");
	}
	// The runtime starts the workers of an island's threads from beside whichever bundle asks.
	const threads = /^\/generated\/(?:.+\/)?(spawner|thread)\.js$/.exec(pathname);
	if (threads !== null) {
		return serve(`generated/island/${threads[1]}.js`, "text/javascript; charset=utf-8");
	}
	const file = FILES.get(pathname);
	if (file === undefined) {
		return new Response("Not found", { status: 404 });
	}
	return serve(file.path, file.contentType);
});

/** The file at `path` in the playground, as `contentType`. */
async function serve(path: string, contentType: string): Promise<Response> {
	try {
		const body = await Deno.readFile(join(PLAYGROUND_DIR, path));
		return new Response(body, { headers: { "content-type": contentType, ...ISOLATED } });
	} catch (error) {
		console.error(`cannot serve ${path}:`, error);
		return new Response(`cannot read ${path}`, { status: 500 });
	}
}
