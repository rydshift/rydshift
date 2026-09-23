# Rydshift

Rydshift is a Rust-to-TypeScript/JavaScript transpiler. It parses Rust source code, performs semantic analysis, and generates equivalent TypeScript or JavaScript code. The project aims for high parity between the original Rust execution and the generated JavaScript/TypeScript behavior.

---
description: Use Bun instead of Node.js, npm, pnpm, or vite.
globs: "*.ts, *.tsx, *.html, *.css, *.js, *.jsx, package.json"
alwaysApply: false
---

Default to using Bun instead of Node.js.

- Use `bun <file>` instead of `node <file>` or `ts-node <file>`
- Use `bun test` instead of `jest` or `vitest`
- Use `bun build <file.html|file.ts|file.css>` instead of `webpack` or `esbuild`
- Use `bun install` instead of `npm install` or `yarn install` or `pnpm install`
- Use `bun run <script>` instead of `npm run <script>` or `yarn run <script>` or `pnpm run <script>`
- Bun automatically loads .env, so don't use dotenv.

## APIs

- `Bun.serve()` supports WebSockets, HTTPS, and routes. Don't use `express`.
- `bun:sqlite` for SQLite. Don't use `better-sqlite3`.
- `Bun.redis` for Redis. Don't use `ioredis`.
- `Bun.sql` for Postgres. Don't use `pg` or `postgres.js`.
- `WebSocket` is built-in. Don't use `ws`.
- Prefer `Bun.file` over `node:fs`'s readFile/writeFile
- Bun.$`ls` instead of execa.


## Project Structure

- **`rydshift/`**: The core Rust crate containing the compiler logic.
    - `src/codegen/`: Code generation logic (using `swc`).
    - `src/semantic/`: Semantic analysis (type checking, scoping).
    - `src/lib/`: Contains Rust source files used as test cases for the transpiler.
- **`tooling/`**: Test runner, scripts, and test infrastructure.
    - `src/test_runner.rs`: The custom test runner binary (`test-runner`).
    - `test-harness/`: Infrastructure for verifying parity between Rust and generated JS/TS.
    - `test-harness/ts-runner/`: TypeScript scripts (run with `bun` or `tsx`) that execute the generated code and compare results against Rust.
    - `scripts/`: Unified test scripts (e.g., `test-all.ts`).
- **`playground/sveltekit/`**: A SvelteKit-based frontend, likely for demonstrating the transpiler or providing a web interface.
- **`mirror/`**: Contains shared types or code mirrored between Rust and TypeScript environments.

## Usage

### Building
To build the core compiler:
```bash
cargo build --package rydshift
```

`rust-toolchain.toml` pins the nightly and its `rust-docs-json` component, which rustup installs on the first build. Stdlib type resolution reads `core.json` and `std.json` from that component; `build.rs` bakes the directory into the binary and `RYDSHIFT_RUSTDOC_JSON_DIR` overrides it at runtime. The rustdoc JSON format tracks the nightly, so bumping the pin can require parser changes in `rydshift/src/registry/parser.rs`.

### Compiling Files
To transpile a Rust file to TypeScript or JavaScript:
```bash
cargo run --package rydshift -- <input.rs> <output.ts|output.js>
```
The output format is determined by the file extension (`.ts` or `.js`).

### Testing
The project uses a custom test runner to verify compilation and execution parity.

**Run all tests (compiles test cases in `rydshift/src/lib/` and checks parity):**
```bash
cargo run --bin test-runner --
```
*Note: This requires `bun` (or `node`/`npm`) to be installed and dependencies in `tooling/test-harness/ts-runner` to be available.*

**Test Runner Options:**
- `--js`: Output JavaScript with JSDoc (default is TypeScript).
- `--ts`: Output TypeScript (default).
- `--skip-ts`: Skip TypeScript type checking (faster).
- `--skip-lint`: Skip Biome linting.
- `--no-behavioral`: Compile only, do not run the generated code.
- `--verbose` or `-v`: Enable verbose output.
- `[FILES...]`: Run specific files (e.g., `cargo run --bin test-runner -- if_let_patterns.rs`).

**Example:**
```bash
# Run specific test with verbose output, skipping type checks
cargo run --bin test-runner -- -v --skip-ts if_let_patterns.rs
```

## Development Conventions

- **JS Runtime:** This project prefers **Bun** over Node.js/npm (see `AGENTS.md`). Use `bun install`, `bun run`, etc.
- **Formatting/Linting:**
    - **Rust:** Standard `cargo fmt` and `cargo clippy`.
    - **JS/TS:** Uses **Biome** (`biome`) for formatting and linting generated code.
- **Test Cases:** New test cases are added as Rust modules in `rydshift/src/lib/`.
- **Parity:** The "Gold Standard" is that the generated JS/TS must behave identically to the Rust source.
