const rustupHome = Deno.env.get("RUSTUP_HOME");
if (rustupHome === undefined) throw new Error("RUSTUP_HOME is not set");
const sourcePath =
  `${rustupHome}/toolchains/nightly-2026-09-22-x86_64-apple-darwin/lib/rustlib/src/rust/library/compiler-builtins/libm/src/math/exp2.rs`;
const source = await Deno.readTextFile(sourcePath);
const table = source.match(/static TBL:[\s\S]*?= \[([\s\S]*?)\];/)?.[1];
if (table === undefined) throw new Error("exp2 table not found");
const words: number[] = [];
for (const match of table.matchAll(/0x([0-9a-f]+)/g)) {
  const bits = BigInt(`0x${match[1]}`);
  words.push(Number(bits >> 32n), Number(bits & 0xffff_ffffn));
}
const lines: string[] = [];
for (let offset = 0; offset < words.length; offset += 12) {
  lines.push(`  ${words.slice(offset, offset + 12).join(", ")},`);
}
await Deno.writeTextFile(
  new URL("../mirror/typescript/src/num/libm/exp2-table.ts", import.meta.url),
  `// Generated from compiler-builtins libm exp2.rs.\n// deno-fmt-ignore\nexport const EXP2_WORDS = new Uint32Array([\n${
    lines.join("\n")
  }\n]);\n`,
);
