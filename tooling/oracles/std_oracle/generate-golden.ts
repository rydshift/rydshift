const wasmUrl = new URL(
  "../../../target/wasm32-unknown-unknown/release/std_oracle.wasm",
  import.meta.url,
);
const module = await WebAssembly.instantiate(await Deno.readFile(wasmUrl));

function exported(name: string): (...arguments_: number[]) => number {
  const candidate = module.instance.exports[name];
  if (typeof candidate !== "function") {
    throw new Error(`missing export ${name}`);
  }
  return (...arguments_) => Number(candidate(...arguments_));
}

const names = [
  "sin",
  "cos",
  "tan",
  "asin",
  "acos",
  "atan",
  "atan2",
  "sinh",
  "cosh",
  "tanh",
  "asinh",
  "acosh",
  "atanh",
  "exp",
  "exp2",
  "exp_m1",
  "ln",
  "ln_1p",
  "log",
  "log2",
  "log10",
  "powf",
  "powi",
  "cbrt",
  "hypot",
  "mul_add",
  "sin_cos_sin",
  "sin_cos_cos",
];
const binary = new Set(["atan2", "log", "powf", "powi", "hypot"]);
const ternary = new Set(["mul_add"]);
const sampleCount = 256;
let state = 0x243f6a88;
function nextWord(): number {
  state ^= state << 13;
  state ^= state >>> 17;
  state ^= state << 5;
  return state >>> 0;
}

const f64 = new Float64Array(sampleCount * 3);
const f64Words = new Uint32Array(f64.buffer);
const f64Bits = new BigUint64Array(f64.buffer);
const f32 = new Float32Array(sampleCount * 3);
const f32Words = new Uint32Array(f32.buffer);
const resultF64 = new Float64Array(1);
const resultF64Bits = new BigUint64Array(resultF64.buffer);
const resultF32 = new Float32Array(1);
const resultF32Words = new Uint32Array(resultF32.buffer);
for (let index = 0; index < f64Words.length; index += 1) {
  f64Words[index] = nextWord();
}
for (let index = 0; index < f32Words.length; index += 1) {
  f32Words[index] = nextWord();
}

function expected(single: boolean, name: string): string[] {
  const operation = exported(`kernel_f${single ? "32" : "64"}_${name}`);
  const values: string[] = [];
  for (let index = 0; index < sampleCount; index += 1) {
    const array = single ? f32 : f64;
    const first = array[index] ?? 0;
    const secondIndex = index + sampleCount;
    const thirdIndex = index + sampleCount * 2;
    let second = array[secondIndex] ?? 0;
    const third = array[thirdIndex] ?? 0;
    if (name === "powi") {
      second = (single ? f32Words[index] : f64Words[index]) ?? 0;
    }
    const result = ternary.has(name)
      ? operation(first, second, third)
      : binary.has(name)
      ? operation(first, second)
      : operation(first);
    if (Number.isNaN(result)) values.push("nan");
    else if (single) {
      resultF32[0] = result;
      values.push((resultF32Words[0] ?? 0).toString(16));
    } else {
      resultF64[0] = result;
      values.push((resultF64Bits[0] ?? 0n).toString(16));
    }
  }
  return values;
}

function quote(values: readonly string[]): string {
  return values.map((value) => `"${value}"`).join(",");
}

const lines = [
  "// Generated from the wasm32 Rust oracle by tooling/oracles/std_oracle/generate-golden.ts.",
  `export const F64_INPUT_WORDS = [${Array.from(f64Words).join(",")}];`,
  `export const F32_INPUT_WORDS = [${Array.from(f32Words).join(",")}];`,
  "export const F64_GOLDEN: Record<string, readonly string[]> = {",
];
for (const name of names) {
  lines.push(`  "${name}":[${quote(expected(false, name))}],`);
}
lines.push(
  "};",
  "export const F32_GOLDEN: Record<string, readonly string[]> = {",
);
for (const name of names) {
  lines.push(`  "${name}":[${quote(expected(true, name))}],`);
}
lines.push("};", "");
await Deno.writeTextFile(
  new URL("../../../mirror/typescript/test/float-golden.ts", import.meta.url),
  lines.join("\n"),
);
