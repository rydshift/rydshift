// The runtime's floats as text, text as floats, and the case of every character, against Rust's
// own: every placeholder the oracle checks over float bit patterns biased to the edges of each
// width, parsing over the text Rust writes and text crafted to be hard, and case mapping over
// every code point.
import { Char, F32, F64, Str, ToLowercase, ToUppercase } from "../../../mirror/typescript/src/index.ts";
import { DebugParseFloatError, ParseFloatError } from "../../../mirror/typescript/src/num/float/parse.ts";
import { type FormatSpec } from "../../../mirror/typescript/src/fmt/fmt.ts";
import { kernel, rendered } from "./kernel.ts";
import { compare, finish } from "./compare.ts";

interface Float {
	readonly name: "f32" | "f64";
	readonly bits: number;
	readonly mantissa: number;
	readonly namespace: typeof F32 | typeof F64;
	/** The value whose bits are `bits`. */
	readonly value: (bits: bigint) => number;
	readonly width: number;
	readonly digits: number;
}

const FLOATS: readonly Float[] = [
	{ name: "f32", bits: 32, mantissa: 23, namespace: F32, value: (bits) => F32.fromBits(Number(bits)), width: 20, digits: 9 },
	{ name: "f64", bits: 64, mantissa: 52, namespace: F64, value: (bits) => F64.fromBits(bits), width: 30, digits: 17 },
];

/** Bit patterns at the edges of every exponent and of the mantissa, then some from a fixed seed. */
function patterns(float: Float, count: number): bigint[] {
	const exponents = BigInt(float.bits - float.mantissa - 1);
	const mantissaMask = (1n << BigInt(float.mantissa)) - 1n;
	const values = new Set<bigint>();
	for (let exponent = 0n; exponent < 1n << exponents; exponent += 1n) {
		for (const mantissa of [0n, 1n, 2n, mantissaMask, mantissaMask - 1n, 1n << BigInt(float.mantissa - 1)]) {
			values.add((exponent << BigInt(float.mantissa)) | mantissa);
		}
	}
	let seed = 0x9e37_79b9_7f4a_7c15n;
	while (values.size < count) {
		seed = BigInt.asUintN(64, seed * 6_364_136_223_846_793_005n + 1_442_695_040_888_963_407n);
		values.add(BigInt.asUintN(float.bits - 1, seed >> 3n));
	}
	const signed = [...values].map((bits) => bits | (1n << BigInt(float.bits - 1)));
	return [...values, ...signed];
}

/** The runtime's text for the kernel's `<float>_text` export. */
function formatted(float: Float, value: number): string {
	const namespace = float.namespace;
	const display = namespace.Display;
	const at = (spec: Partial<FormatSpec>) => rendered(value, display, spec);
	return [
		rendered(value, display),
		rendered(value, namespace.Debug),
		rendered(value, namespace.LowerExp),
		rendered(value, namespace.UpperExp),
		at({ precision: 0 }),
		at({ precision: 1 }),
		at({ precision: 3 }),
		at({ precision: float.digits }),
		rendered(value, namespace.LowerExp, { precision: 2 }),
		rendered(value, namespace.LowerExp, { precision: 0 }),
		at({ sign: "+" }),
		at({ width: float.width, align: "right" }),
		at({ width: float.width, align: "left", precision: 4 }),
		at({ width: float.width, zeroPad: true, precision: 3 }),
	].join(" ");
}

for (const float of FLOATS) {
	for (const bits of patterns(float, float.bits === 32 ? 60_000 : 60_000)) {
		const value = float.value(bits);
		compare(`${float.name} ${bits.toString(16)}`, await kernel(`kernel_${float.name}_text`, [float.bits === 32 ? Number(bits) : BigInt.asIntN(64, bits)]), formatted(float, value));
	}
}

/** Rust's `Debug` of a parse result, the value by its bits. */
function parsed(result: { ok: true; value: number } | { ok: false; error: ParseFloatError }, bits: (value: number) => number | bigint): string {
	return result.ok ? `Ok(${bits(result.value)})` : `Err(${rendered(result.error, DebugParseFloatError)})`;
}

const texts = new Set<string>([
	"", "0", "-0", "+0", "1", "-1", "+1.5", ".5", "5.", ".", "-", "+", "e5", "1e", "1e+", "1e-5", "1E5",
	"inf", "-inf", "+inf", "infinity", "Infinity", "INF", "infinit", "nan", "NaN", "-NaN", "nAn", "1_0", "0x10",
	" 1", "1 ", "1e400", "-1e400", "1e-400", "2.4703282292062327e-324", "2.4703282292062328e-324",
	"4.9406564584124654e-324", "1.7976931348623157e308", "1.7976931348623159e308", "3.4028235e38", "3.4028236e38",
	"3.40282357e38", "1.4e-45", "7.0e-46", "7.1e-46", "1.000000059604644775390625", "1.000000059604644775390625001",
	"9007199254740993", "9007199254740993.0000000000001", "0.1", "0.30000000000000004", "123456789012345678901234567890",
	`0.${"0".repeat(400)}1`, `1${"0".repeat(400)}`, `${"9".repeat(800)}`, "00000000000000000000001.5", "1e2147483648", "1e-2147483649",
]);
for (const float of FLOATS) {
	for (const bits of patterns(float, 2_000).slice(0, 4_000)) {
		const value = float.value(bits);
		texts.add(rendered(value, float.namespace.Debug));
		texts.add(rendered(value, float.namespace.LowerExp));
	}
}
for (const text of texts) {
	const single = F32.fromStr(text);
	const double = F64.fromStr(text);
	compare(
		`parse ${JSON.stringify(text.length > 60 ? `${text.slice(0, 60)}...` : text)}`,
		await kernel("kernel_float_parse", [], text),
		`(${parsed(single, F32.toBits)}, ${parsed(double, F64.toBits)})`,
	);
}

for (let code = 0; code <= 0x10_ffff; code += 1) {
	if (code >= 0xd800 && code <= 0xdfff) {
		compare(`char ${code.toString(16)}`, await kernel("kernel_char_case", [code]), "none");
		continue;
	}
	const character = String.fromCodePoint(code);
	const actual = [
		rendered(Char.toLowercase(character), ToLowercase.Display),
		rendered(Char.toUppercase(character), ToUppercase.Display),
		String(Char.isAlphabetic(character)),
		String(Char.isNumeric(character)),
		String(Char.isUppercase(character)),
		String(Char.isLowercase(character)),
		String(Char.isAlphanumeric(character)),
		rendered(character, Char.Debug),
		Str.toLowercase(`A${character}\u03a3`),
		Str.toLowercase(`\u03a3${character}\u03a3${character}`),
		Str.toUppercase(`${character}\u00df`),
		[...Char.escapeDebug(character)].join(""),
		[...Str.escapeDebug(`${character}${character}`)].join(""),
	].join(" ");
	compare(`char ${code.toString(16)}`, await kernel("kernel_char_case", [code]), actual);
}

finish("text");
