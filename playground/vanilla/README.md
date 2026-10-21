# Vanilla playground

A page wired by Rust. The crate in `rust/` keeps the data and logic, and its `start` finds the
page's controls and listens to them through `rydshift_browser`: listeners, a timer, `fetch`,
`localStorage`, an exception the platform throws, features only some engines ship, a panic
that ends the program, and a sign-up form it checks and lists on submit. Its island is
compiled to WebAssembly. `public/app.js` calls `start`, and runs self-tests that call the
generated functions from JavaScript.

```bash
pixi run deno run -A scripts/transpile.ts   # build the runtime, translate the crate, bundle it
pixi run deno run -A index.ts               # serve the page
pixi run npx playwright test                # the page in Chromium, Firefox and WebKit
```

The server answers on port 3000; `PLAYGROUND_PORT=<port>` moves it and the tests together.
