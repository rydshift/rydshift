import { fdiv, fmul } from "./bits.ts";

export function powi(input: number, exponentInput: number): number {
  let value = input;
  const exponent = exponentInput | 0;
  const reciprocal = exponent < 0;
  let power = exponent < 0 ? (-exponent) >>> 0 : exponent >>> 0;
  let product = 1;
  while (true) {
    if ((power & 1) !== 0) product *= value;
    power >>>= 1;
    if (power === 0) break;
    value *= value;
  }
  return reciprocal ? 1 / product : product;
}

export function powif(input: number, exponentInput: number): number {
  let value = Math.fround(input);
  const exponent = exponentInput | 0;
  const reciprocal = exponent < 0;
  let power = exponent < 0 ? (-exponent) >>> 0 : exponent >>> 0;
  let product = 1;
  while (true) {
    if ((power & 1) !== 0) product = fmul(product, value);
    power >>>= 1;
    if (power === 0) break;
    value = fmul(value, value);
  }
  return reciprocal ? fdiv(1, product) : product;
}
