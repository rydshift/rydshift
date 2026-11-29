import { libmF32, libmF64 } from "../../../mirror/typescript/src/num/libm/index.ts";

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

type Operation = {
  readonly name: string;
  readonly arity: 1 | 2 | 3;
  readonly actual: (...arguments_: number[]) => number;
};

function operations(
  prefix: "kernel_f32" | "kernel_f64",
  libm: typeof libmF32,
): Operation[] {
  const unaryNames = [
    "sin",
    "cos",
    "tan",
    "asin",
    "acos",
    "atan",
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
    "log2",
    "log10",
    "cbrt",
    "sin_cos_sin",
    "sin_cos_cos",
  ];
  const actualUnary = [
    libm.sin,
    libm.cos,
    libm.tan,
    libm.asin,
    libm.acos,
    libm.atan,
    libm.sinh,
    libm.cosh,
    libm.tanh,
    libm.asinh,
    libm.acosh,
    libm.atanh,
    libm.exp,
    libm.exp2,
    libm.expM1,
    libm.ln,
    libm.ln1p,
    libm.log2,
    libm.log10,
    libm.cbrt,
    (value: number) => libm.sinCos(value)[0],
    (value: number) => libm.sinCos(value)[1],
  ];
  const result: Operation[] = [];
  for (let index = 0; index < unaryNames.length; index += 1) {
    const name = unaryNames[index];
    const actual = actualUnary[index];
    if (name !== undefined && actual !== undefined) {
      result.push({ name: `${prefix}_${name}`, arity: 1, actual });
    }
  }
  result.push(
    { name: `${prefix}_atan2`, arity: 2, actual: libm.atan2 },
    { name: `${prefix}_log`, arity: 2, actual: libm.log },
    { name: `${prefix}_powf`, arity: 2, actual: libm.powf },
    { name: `${prefix}_powi`, arity: 2, actual: libm.powi },
    { name: `${prefix}_hypot`, arity: 2, actual: libm.hypot },
    { name: `${prefix}_mul_add`, arity: 3, actual: libm.mulAdd },
  );
  return result;
}

const f64 = new Float64Array(3);
const f64Words = new Uint32Array(f64.buffer);
const f64Bits = new BigUint64Array(f64.buffer);
const f32 = new Float32Array(3);
const f32Words = new Uint32Array(f32.buffer);
let state = 0x9e3779b9;
function nextWord(): number {
  state ^= state << 13;
  state ^= state >>> 17;
  state ^= state << 5;
  return state >>> 0;
}

function equal(left: number, right: number, single: boolean): boolean {
  if (Number.isNaN(left) && Number.isNaN(right)) return true;
  if (single) {
    f32[0] = left;
    f32[1] = right;
    return f32Words[0] === f32Words[1];
  }
  f64[0] = left;
  f64[1] = right;
  return f64Bits[0] === f64Bits[1];
}

const randomSamples = 2_000_000;
const denseSamples = 16_384;
const boundaries = [
  0,
  -0,
  Number.MIN_VALUE,
  -Number.MIN_VALUE,
  Number.MAX_VALUE,
  -Number.MAX_VALUE,
  Infinity,
  -Infinity,
  Number.NaN,
  1,
  -1,
  0.5,
  -0.5,
  1.5,
  -1.5,
  2,
  -2,
  Math.PI / 4,
  -Math.PI / 4,
  Math.PI / 2,
  -Math.PI / 2,
  Math.PI,
  -Math.PI,
  2 ** -54,
  -(2 ** -54),
  2 ** -29,
  -(2 ** -29),
  2 ** -28,
  -(2 ** -28),
  2 ** -27,
  -(2 ** -27),
  2 ** -14,
  -(2 ** -14),
  2 ** 28,
  -(2 ** 28),
  2 ** 500,
  -(2 ** 500),
  709.782712893384,
  -745.1332191019411,
];
let failed = false;
for (
  const operation of [
    ...operations("kernel_f64", libmF64),
    ...operations("kernel_f32", libmF32),
  ]
) {
  if (
    Deno.args.length > 0 &&
    !Deno.args.some((filter) => operation.name.endsWith(`_${filter}`))
  ) continue;
  const single = operation.name.startsWith("kernel_f32");
  const expected = exported(operation.name);
  let differences = 0;
  state = 0x9e3779b9;
  for (let sample = 0; sample < randomSamples; sample += 1) {
    let first: number;
    let second: number;
    let third: number;
    if (single) {
      f32Words[0] = nextWord();
      f32Words[1] = nextWord();
      f32Words[2] = nextWord();
      first = f32[0] ?? 0;
      second = f32[1] ?? 0;
      third = f32[2] ?? 0;
    } else {
      f64Words[0] = nextWord();
      f64Words[1] = nextWord();
      f64Words[2] = nextWord();
      f64Words[3] = nextWord();
      f64Words[4] = nextWord();
      f64Words[5] = nextWord();
      first = f64[0] ?? 0;
      second = f64[1] ?? 0;
      third = f64[2] ?? 0;
    }
    if (operation.name.endsWith("_powi")) second = nextWord() | 0;
    const actualValue = operation.arity === 1
      ? operation.actual(first)
      : operation.arity === 2
      ? operation.actual(first, second)
      : operation.actual(first, second, third);
    const expectedValue = operation.arity === 1
      ? expected(first)
      : operation.arity === 2
      ? expected(first, second)
      : expected(first, second, third);
    if (!equal(actualValue, expectedValue, single)) differences += 1;
  }
  for (let sample = 0; sample < denseSamples; sample += 1) {
    const first = (sample - denseSamples / 2) / 256;
    const second = ((sample * 8191) % denseSamples - denseSamples / 2) / 256;
    const third = ((sample * 4093) % denseSamples - denseSamples / 2) / 256;
    const actualValue = operation.arity === 1
      ? operation.actual(first)
      : operation.arity === 2
      ? operation.actual(first, second)
      : operation.actual(first, second, third);
    const expectedValue = operation.arity === 1
      ? expected(first)
      : operation.arity === 2
      ? expected(first, second)
      : expected(first, second, third);
    if (!equal(actualValue, expectedValue, single)) differences += 1;
  }
  for (let index = 0; index < boundaries.length; index += 1) {
    const firstRaw = boundaries[index] ?? 0;
    const secondRaw = boundaries[(index * 7 + 3) % boundaries.length] ?? 0;
    const thirdRaw = boundaries[(index * 13 + 5) % boundaries.length] ?? 0;
    const first = single ? Math.fround(firstRaw) : firstRaw;
    let second = single ? Math.fround(secondRaw) : secondRaw;
    const third = single ? Math.fround(thirdRaw) : thirdRaw;
    if (operation.name.endsWith("_powi")) second = (index * 0x9e3779b9) | 0;
    const actualValue = operation.arity === 1
      ? operation.actual(first)
      : operation.arity === 2
      ? operation.actual(first, second)
      : operation.actual(first, second, third);
    const expectedValue = operation.arity === 1
      ? expected(first)
      : operation.arity === 2
      ? expected(first, second)
      : expected(first, second, third);
    if (!equal(actualValue, expectedValue, single)) differences += 1;
  }
  const total = randomSamples + denseSamples + boundaries.length;
  console.log(`${operation.name}: ${total} inputs, ${differences} differences`);
  failed ||= differences !== 0;
}
if (failed) Deno.exit(1);
