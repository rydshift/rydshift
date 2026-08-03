---
description: Use Deno instead of Node.js, npm, pnpm, or vite.
globs: "*.ts, *.tsx, *.html, *.css, *.js, *.jsx, package.json"
alwaysApply: false
---

Default to using Deno instead of Node.js.

- Use `deno run -A <file>` instead of `node <file>` or `ts-node <file>`
- Use `deno test -A` instead of `jest` or `vitest`
- Use `deno install` instead of `npm install` or `yarn install` or `pnpm install`
- Use `deno task <script>` instead of `npm run <script>` or `yarn run <script>`
- Deno loads env files with `--env-file`, so don't use dotenv.

## APIs

- `Deno.serve()` supports WebSockets, HTTPS, and routes. Don't use `express`.
- `node:sqlite` for SQLite. Don't use `better-sqlite3`.
- `WebSocket` is built-in. Don't use `ws`.
- Prefer `Deno.readTextFile` / `Deno.writeTextFile` over `node:fs`'s readFile/writeFile
- `new Deno.Command()` instead of execa.

## Testing

Use `deno test -A` to run tests. `describe`/`it` come from `@std/testing/bdd`,
`expect` from `@std/expect` — both mapped in the root `deno.json`.

```ts#index.test.ts
import { it as test } from "@std/testing/bdd";
import { expect } from "@std/expect";

test("hello world", () => {
  expect(1).toBe(1);
});
```

## Frontend

Serve with `Deno.serve()`. Deno has no built-in HTML-import bundler, so use
Vite when a build step is needed (as `playground/sveltekit` does).

Server:

```ts#index.ts
Deno.serve({ port: 3000 }, async (req) => {
  const url = new URL(req.url);

  if (url.pathname.startsWith("/api/users/")) {
    const id = url.pathname.split("/").pop();
    return new Response(JSON.stringify({ id }));
  }

  // optional websocket support
  if (req.headers.get("upgrade") === "websocket") {
    const { socket, response } = Deno.upgradeWebSocket(req);
    socket.onopen = () => socket.send("Hello, world!");
    socket.onmessage = (e) => socket.send(e.data);
    return response;
  }

  return new Response(await Deno.readTextFile("./index.html"), {
    headers: { "content-type": "text/html" },
  });
});
```

Then, run index.ts

```sh
deno run -A --watch ./index.ts
```

For more information, see the Deno docs at https://docs.deno.com.
