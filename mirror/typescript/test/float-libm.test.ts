import { describe, expect, it } from "vitest";
import { libmF32, libmF64 } from "../src/num/libm/index.ts";
import {
  F32_GOLDEN,
  F32_INPUT_WORDS,
  F64_GOLDEN,
  F64_INPUT_WORDS,
} from "./float-golden.ts";

function verify(
  single: boolean,
  golden: Record<string, readonly string[]>,
  inputWords: readonly number[],
): void {
  const ported = new Set([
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
  ]);
  const libm = single ? libmF32 : libmF64;
  const unary: Record<string, (value: number) => number> = {
    sin: libm.sin,
    cos: libm.cos,
    tan: libm.tan,
    asin: libm.asin,
    acos: libm.acos,
    atan: libm.atan,
    sinh: libm.sinh,
    cosh: libm.cosh,
    tanh: libm.tanh,
    asinh: libm.asinh,
    acosh: libm.acosh,
    atanh: libm.atanh,
    exp: libm.exp,
    exp2: libm.exp2,
    exp_m1: libm.expM1,
    ln: libm.ln,
    ln_1p: libm.ln1p,
    log2: libm.log2,
    log10: libm.log10,
    cbrt: libm.cbrt,
  };
  const binary: Record<string, (left: number, right: number) => number> = {
    atan2: libm.atan2,
    log: libm.log,
    powf: libm.powf,
    powi: libm.powi,
    hypot: libm.hypot,
  };
  const count = 256;
  const values = single
    ? new Float32Array(count * 3)
    : new Float64Array(count * 3);
  const words = new Uint32Array(values.buffer);
  words.set(inputWords);
  const resultF32 = new Float32Array(1);
  const resultF32Words = new Uint32Array(resultF32.buffer);
  const resultF64 = new Float64Array(1);
  const resultF64Bits = new BigUint64Array(resultF64.buffer);
  for (const [name, expectedValues] of Object.entries(golden)) {
    if (!ported.has(name)) continue;
    for (let index = 0; index < count; index += 1) {
      const first = values[index] ?? 0;
      let second = values[index + count] ?? 0;
      const third = values[index + count * 2] ?? 0;
      if (name === "powi") second = inputWords[index] ?? 0;
      let result: number;
      const unaryOperation = unary[name];
      const binaryOperation = binary[name];
      if (unaryOperation !== undefined) {
        result = unaryOperation(first);
      } else if (binaryOperation !== undefined) {
        result = binaryOperation(first, second);
      } else if (name === "mul_add") result = libm.mulAdd(first, second, third);
      else if (name === "sin_cos_sin") result = libm.sinCos(first)[0];
      else result = libm.sinCos(first)[1];
      const expectedBits = expectedValues[index];
      if (expectedBits === "nan") {
        expect(Number.isNaN(result), `${name}[${index}]`).toBe(true);
      } else if (single) {
        resultF32[0] = result;
        expect((resultF32Words[0] ?? 0).toString(16), `${name}[${index}]`).toBe(
          expectedBits,
        );
      } else {
        resultF64[0] = result;
        expect((resultF64Bits[0] ?? 0n).toString(16), `${name}[${index}]`).toBe(
          expectedBits,
        );
      }
    }
  }
}

describe("wasm32 float golden vectors", () => {
  it("f64", () => verify(false, F64_GOLDEN, F64_INPUT_WORDS));
  it("f32", () => verify(true, F32_GOLDEN, F32_INPUT_WORDS));
});
