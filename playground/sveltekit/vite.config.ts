import { defineConfig } from "vite";
import { sveltekit } from "@sveltejs/kit/vite";
import devtoolsJson from "vite-plugin-devtools-json";
import { spawnSync } from "node:child_process";

function run(command: string, args: string[]) {
    const { status } = spawnSync(command, args, { stdio: "inherit" });
    if (status !== 0) {
        throw new Error(`${command} ${args.join(" ")} exited with code ${status}`);
    }
}

/** Compiles the Rust the pages use into `src/ts-bindings` (see `scripts/transpile.ts`). */
function translate() {
    run("deno", ["run", "-A", "scripts/transpile.ts"]);
}

export default defineConfig({
    plugins: [
        {
            name: "rust-to-ts",
            // Before Svelte's own transforms, which import the generated modules.
            enforce: "pre",
            buildStart() {
                translate();
            },

            // A changed Rust file regenerates the bindings and reloads the page.
            handleHotUpdate({ file }) {
                if (file.endsWith(".rs")) {
                    translate();
                    return [];
                }
            },
        },

        sveltekit(),
        devtoolsJson(),
    ],
});
