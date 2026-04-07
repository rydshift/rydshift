/**
 * Vanilla Playground Server
 *
 * Serves a simple web page that uses transpiled Rust code
 * to demonstrate the rydshift transpiler in a browser environment.
 */
import index from "./public/index.html";

Bun.serve({
	port: 3000,
	routes: {
		"/": index,
		"/api/test": {
			GET: () => {
				return Response.json({ status: "ok", message: "API is working" });
			},
		},
	},
	development: {
		hmr: true,
		console: true,
	},
});

console.log("Server running at http://localhost:3000");
