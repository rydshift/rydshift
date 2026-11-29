# The web testground

A page built and driven by Rust through `rydshift::web`, and Playwright specs that drive it in
Chromium, Firefox and WebKit. It holds what only a browser shows: listeners, a timer, `fetch`,
`localStorage` across a reload, an exception the platform throws, features only some engines
ship, a panic that ends the program, workers and the values sent to them, a sign-up form, and
an island with its threads and the float kernels, loaded from a page that is cross-origin
isolated so they can share memory.

It is built as a user's project would be: `scripts/transpile.ts` installs the runtime from the
tarball `npm pack` makes of it, not the workspace's link, and bundles the output with it.

```bash
pixi run deno run -A tooling/testground/web/scripts/transpile.ts   # translate, install, bundle
./target/debug/test-runner --backend typescript project/web         # build and run the specs
```

The server answers on port 3000; `TESTGROUND_WEB_PORT=<port>` moves it and the specs together.
The test runner gives it a free port of its own.
