// vite.config.ts — project root (sibling of package.json, tsconfig.json, …)
import { defineConfig } from "vite";
import { sveltekit } from "@sveltejs/kit/vite";
import devtoolsJson from "vite-plugin-devtools-json";
import { spawnSync } from "node:child_process";

/* small helper so we don’t repeat the spawn boilerplate */
function run(cmd: string, args: string[]) {
    const { status } = spawnSync(cmd, args, { stdio: "inherit" });
    if (status !== 0) {
        throw new Error(`${cmd} ${args.join(" ")} exited with code ${status}`);
    }
}

/**
 * Name of the crate that holds the Rust code you embed in Svelte pages.
 * (= rydshift/mirror/Cargo.toml → `[package] name = "mirror"`)
 */
const RUST_APP_CRATE = "mirror";

/**
 * Name of the *binary* crate that does Rust→TS generation.
 * (= rydshift/rust2ts/Cargo.toml → `[[bin]] name = "cargo-rust2ts"`)
 * Calling `cargo rust2ts` will automatically execute that binary.
 */
const TRANSPILER_SUBCOMMAND = "rust2ts";

/**
 * Where the generated `.ts` definitions should live.  Anything under `src/`
 * is fine as long as the folder is listed in `tsconfig.json -> include`.
 */
const OUT_DIR = "src/ts-bindings";

export default defineConfig({
    plugins: [
        {
            name: "rust-to-ts",
            enforce: "pre", // run before Svelte’s own transforms
            buildStart() {
                /* fast type-check of the embedded Rust code */
                run("cargo", ["check", "-p", RUST_APP_CRATE]);

                /* generate fresh TypeScript bindings */
                run("cargo", [
                    TRANSPILER_SUBCOMMAND,
                    "--crate",
                    RUST_APP_CRATE,
                    "-o",
                    OUT_DIR,
                ]);
            },

            /* whenever *any* .rs file changes, re-run the generator & full-reload */
            handleHotUpdate({ file }) {
                if (file.endsWith(".rs")) {
                    run("cargo", [
                        TRANSPILER_SUBCOMMAND,
                        "--crate",
                        RUST_APP_CRATE,
                        "-o",
                        OUT_DIR,
                    ]);
                    return []; // tell Vite we handled it – triggers full reload
                }
            },
        },

        /* normal Vite / SvelteKit plugins */
        sveltekit(),
        devtoolsJson(),
    ],
});
