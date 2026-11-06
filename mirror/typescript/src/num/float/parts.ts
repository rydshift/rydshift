// A float's parts as `flt2dec` renders them (`core::num::flt2dec`), which
// `Formatter::pad_formatted_parts` writes one `write_str` each (`fmt/numfmt.ts`).
import type { Part } from "../../fmt/numfmt.ts";

/**
 * `digits_to_dec_str`: the value 0.`digits` × 10^`exp`, with at least `fractionDigits` digits
 * after the point, zeros where `digits` has none.
 */
export function decimalParts(digits: string, exp: number, fractionDigits: number): Part[] {
	if (exp <= 0) {
		const parts: Part[] = ["0.", { zeros: -exp }, digits];
		if (fractionDigits > digits.length && fractionDigits - digits.length > -exp) {
			parts.push({ zeros: fractionDigits - digits.length + exp });
		}
		return parts;
	}
	if (exp < digits.length) {
		const parts: Part[] = [digits.slice(0, exp), ".", digits.slice(exp)];
		if (fractionDigits > digits.length - exp) parts.push({ zeros: fractionDigits - (digits.length - exp) });
		return parts;
	}
	const parts: Part[] = [digits, { zeros: exp - digits.length }];
	if (fractionDigits > 0) parts.push(".", { zeros: fractionDigits });
	return parts;
}

/**
 * `digits_to_exp_str`: the value 0.`digits` × 10^`exp` as `d.ddd` and an exponent, with at least
 * `minDigits` digits, zeros where `digits` has none.
 */
export function exponentParts(digits: string, exp: number, minDigits: number, upper: boolean): Part[] {
	const parts: Part[] = [digits.slice(0, 1)];
	if (digits.length > 1 || minDigits > 1) {
		parts.push(".", digits.slice(1));
		if (minDigits > digits.length) parts.push({ zeros: minDigits - digits.length });
	}
	const shown = exp - 1;
	const letter = upper ? "E" : "e";
	parts.push(shown < 0 ? `${letter}-` : letter, String(Math.abs(shown)));
	return parts;
}

/** A zero's parts with `fractionDigits` digits after the point. */
export function zeroDecimalParts(fractionDigits: number): Part[] {
	return fractionDigits > 0 ? ["0.", { zeros: fractionDigits }] : ["0"];
}

/** A zero's parts in exponent notation, with `digits` digits, as `to_exact_exp_str` writes it. */
export function zeroExponentParts(digits: number, upper: boolean): Part[] {
	return digits > 1 ? ["0.", { zeros: digits - 1 }, upper ? "E0" : "e0"] : [upper ? "0E0" : "0e0"];
}

/**
 * `estimate_max_buf_len`: the most significant digits an exact rendering of a float of the
 * binary exponent `exp` (as `flt2dec::decode` gives it) has.
 */
export function maxDigits(exp: number): number {
	return 21 + (Math.abs((exp < 0 ? -12 : 5) * exp) >>> 4);
}

/**
 * The binary exponent `flt2dec::decode` gives a finite, nonzero float of the bits `bits`: the
 * integer exponent of a subnormal one; of a normal one, one less for its halfway neighbours, or
 * two less where its mantissa is the smallest normal one's, as every power of two's is.
 */
export function decodedExponent(bits: bigint, single: boolean): number {
	const fractionBits = single ? 23n : 52n;
	const exponentField = Number((bits >> fractionBits) & (single ? 0xffn : 0x7ffn));
	const bias = single ? 127 + 23 : 1023 + 52;
	if (exponentField === 0) return -bias;
	const fraction = bits & ((1n << fractionBits) - 1n);
	return exponentField - bias - (fraction === 0n ? 2 : 1);
}

/**
 * The significant digits of a float's shortest rendering `text` (as `Number.prototype.toString`
 * writes it, unsigned), and the exponent of 0.digits × 10^exp, with no zero ending the digits.
 */
export function shortestDigits(text: string): { readonly digits: string; readonly exp: number } {
	const [mantissa = "", exponentText = "0"] = text.split(/[eE]/);
	const point = mantissa.indexOf(".");
	const whole = point < 0 ? mantissa : mantissa.slice(0, point) + mantissa.slice(point + 1);
	const position = point < 0 ? mantissa.length : point;
	let first = 0;
	while (first < whole.length && whole[first] === "0") first += 1;
	const digits = whole.slice(first).replace(/0+$/, "");
	return { digits, exp: position - first + Number(exponentText) };
}
