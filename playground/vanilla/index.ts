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
	const file = FILES.get(pathname);
	if (file === undefined) {
		return new Response("Not found", { status: 404 });
	}
	try {
		const body = await Deno.readFile(join(PLAYGROUND_DIR, file.path));
		return new Response(body, { headers: { "content-type": file.contentType } });
	} catch (error) {
		console.error(`cannot serve ${file.path}:`, error);
		return new Response(`cannot read ${file.path}`, { status: 500 });
	}
});
