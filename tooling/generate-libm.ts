// Copies the pinned toolchain's own `libm` into `tooling/oracles/libm`: the math Rust computes
// where it brings its own, which the runtimes port and the native reference of parity computes
// with. `tooling/cli/tests/libm.rs` holds the copy to the toolchain's. usage: deno run -A
// tooling/generate-libm.ts
/** What builds the crate: its manifest, its build script and its source. */
const COPIED = ["Cargo.toml", "build.rs", "configure.rs", "LICENSE.txt", "src"];

/** Copies the file or directory `from` to `to`, a directory's entries each in turn. */
async function copy(from: string, to: string): Promise<void> {
  const found = await Deno.stat(from);
  if (!found.isDirectory) {
    await Deno.copyFile(from, to);
    return;
  }
  await Deno.mkdir(to, { recursive: true });
  for await (const entry of Deno.readDir(from)) await copy(`${from}/${entry.name}`, `${to}/${entry.name}`);
}

const root = new URL("..", import.meta.url).pathname;
const printed = await new Deno.Command("rustc", { args: ["--print", "sysroot"], cwd: root })
  .output();
if (!printed.success) {
  throw new Error(`rustc --print sysroot failed: ${new TextDecoder().decode(printed.stderr)}`);
}
const sysroot = new TextDecoder().decode(printed.stdout).trim();
const source = `${sysroot}/lib/rustlib/src/rust/library/compiler-builtins/libm`;
const target = `${root}tooling/oracles/libm`;

await Deno.remove(target, { recursive: true }).catch((error) => {
  if (!(error instanceof Deno.errors.NotFound)) throw error;
});
await Deno.mkdir(target, { recursive: true });
for (const name of COPIED) await copy(`${source}/${name}`, `${target}/${name}`);
// The copy stays as the toolchain wrote it, which the workspace's formatting would rewrite.
await Deno.writeTextFile(
  `${target}/rustfmt.toml`,
  "# The toolchain's own libm, kept as it wrote it: `tooling/generate-libm.ts` copies it.\ndisable_all_formatting = true\n",
);
console.log(`copied the libm of ${sysroot} into tooling/oracles/libm`);
