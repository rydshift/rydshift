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

type BenchOperation = {
  readonly name: string;
  readonly port: (first: number, second: number, third: number) => number;
  readonly builtIn: (first: number, second: number, third: number) => number;
};

function operations(single: boolean): BenchOperation[] {
  const libm = single ? libmF32 : libmF64;
  const rounded = single ? Math.fround : (value: number) => value;
  const unary = (
    name: string,
    port: (value: number) => number,
    builtIn: (value: number) => number,
  ): BenchOperation => ({
    name,
    port: (first) => port(first),
    builtIn: (first) => rounded(builtIn(first)),
  });
  return [
    unary("sin", libm.sin, Math.sin),
    unary("cos", libm.cos, Math.cos),
    unary("tan", libm.tan, Math.tan),
    unary("asin", libm.asin, Math.asin),
    unary("acos", libm.acos, Math.acos),
    unary("atan", libm.atan, Math.atan),
    {
      name: "atan2",
      port: (first, second) => libm.atan2(first, second),
      builtIn: (first, second) => rounded(Math.atan2(first, second)),
    },
    unary("sinh", libm.sinh, Math.sinh),
    unary("cosh", libm.cosh, Math.cosh),
    unary("tanh", libm.tanh, Math.tanh),
    unary("asinh", libm.asinh, Math.asinh),
    unary("acosh", libm.acosh, Math.acosh),
    unary("atanh", libm.atanh, Math.atanh),
    unary("exp", libm.exp, Math.exp),
    unary("exp2", libm.exp2, (value) => 2 ** value),
    unary("exp_m1", libm.expM1, Math.expm1),
    unary("ln", libm.ln, Math.log),
    unary("ln_1p", libm.ln1p, Math.log1p),
    {
      name: "log",
      port: (first, second) => libm.log(first, second),
      builtIn: (first, second) => rounded(Math.log(first) / Math.log(second)),
    },
    unary("log2", libm.log2, Math.log2),
    unary("log10", libm.log10, Math.log10),
    {
      name: "powf",
      port: (first, second) => libm.powf(first, second),
      builtIn: (first, second) => rounded(Math.pow(first, second)),
    },
    {
      name: "powi",
      port: (first, second) => libm.powi(first, second | 0),
      builtIn: (first, second) => rounded(Math.pow(first, second | 0)),
    },
    unary("cbrt", libm.cbrt, Math.cbrt),
    {
      name: "hypot",
      port: (first, second) => libm.hypot(first, second),
      builtIn: (first, second) => rounded(Math.hypot(first, second)),
    },
    {
      name: "mul_add",
      port: libm.mulAdd,
      builtIn: (first, second, third) => rounded(first * second + third),
    },
    unary("sin_cos_sin", (value) => libm.sinCos(value)[0], Math.sin),
    unary("sin_cos_cos", (value) => libm.sinCos(value)[1], Math.cos),
  ];
}

const rounds = 100_000;
function best(
  operation: (first: number, second: number, third: number) => number,
): number {
  let fastest = Infinity;
  let sink = 0;
  for (let attempt = 0; attempt < 3; attempt += 1) {
    const start = performance.now();
    for (let index = 0; index < rounds; index += 1) {
      const first = (index % 2001 - 1000) / 1000;
      sink += operation(first, 1.0001, 0.125);
    }
    fastest = Math.min(fastest, performance.now() - start);
  }
  if (sink === 0xdeadbeef) console.log(sink);
  return fastest * 1e6 / rounds;
}

console.log("| function | port ns | built-in Math ns | kernel ns |");
console.log("|---|---:|---:|---:|");
for (const single of [false, true]) {
  const prefix = `kernel_f${single ? "32" : "64"}`;
  for (const operation of operations(single)) {
    const kernel = exported(`${prefix}_${operation.name}`);
    const kernelCall = (first: number, second: number, third: number) =>
      operation.name === "mul_add"
        ? kernel(first, second, third)
        : ["atan2", "log", "powf", "powi", "hypot"].includes(operation.name)
        ? kernel(first, operation.name === "powi" ? second | 0 : second)
        : kernel(first);
    console.log(
      `| f${single ? "32" : "64"}.${operation.name} | ${
        best(operation.port).toFixed(1)
      } | ${best(operation.builtIn).toFixed(1)} | ${
        best(kernelCall).toFixed(1)
      } |`,
    );
  }
}
