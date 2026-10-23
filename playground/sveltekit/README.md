# SvelteKit playground

A Svelte component hands its element to Rust. The crate in `rust/` builds a tally inside it
through `rydshift_browser`, listens to its button and input, and takes it down when the component
goes (`src/routes/+page.svelte`, an `{@attach}`).

`scripts/transpile.ts` compiles the crate into `src/ts-bindings`, which the page imports. `build`
and `dev` run it first, and in development the Vite plugin in `vite.config.ts` runs it again when a
`.rs` file changes.

```bash
pixi run npm run test       # translate, then the unit tests against jsdom
pixi run npm run test:e2e   # build, then the page in Chromium, Firefox and WebKit
```
