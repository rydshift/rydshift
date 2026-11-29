// The runtime's integers against Rust's own: every width's arithmetic, bit operations, casts,
// formatting and parsing, on operands biased to the edges of each width, compared by the text
// Rust's `Debug` writes of each result. A panic on one side must be a panic on the other.
import { F32, F64, I128, I16, I32, I64, I8, U128, U16, U32, U64, U8 } from "../../../mirror/typescript/src/index.ts";
import { DebugParseIntError, ParseIntError } from "../../../mirror/typescript/src/num/integer/errors.ts";
import { Formatter } from "../../../mirror/typescript/src/fmt/fmt.ts";
import { RustPanic } from "../../../mirror/typescript/src/lang/panic.ts";
import { kernel, rendered } from "./kernel.ts";
import { compare, finish } from "./compare.ts";

type Shape =
	| "int"
	| "bool"
	| "f32"
	| "f64"
	| { readonly option: Shape }
	| { readonly tuple: readonly Shape[] }
	| { readonly result: Shape };

/** `value` as Rust's `Debug` writes a value of `shape`. */
function debug(value: unknown, shape: Shape): string {
	if (shape === "int") {
		if (typeof value !== "number" && typeof value !== "bigint") throw new Error(`not an integer: ${String(value)}`);
		return value.toString();
	}
	if (shape === "bool") return String(value);
	if (shape === "f32" || shape === "f64") {
		if (typeof value !== "number") throw new Error(`not a float: ${String(value)}`);
		return rendered(value, shape === "f32" ? F32.Debug : F64.Debug);
	}
	if ("option" in shape) return value === null ? "None" : `Some(${debug(value, shape.option)})`;
	if ("tuple" in shape) {
		if (!Array.isArray(value)) throw new Error(`not a tuple: ${String(value)}`);
		return `(${shape.tuple.map((part, index) => debug(value[index], part)).join(", ")})`;
	}
	if (typeof value !== "object" || value === null || !("ok" in value)) throw new Error(`not a result: ${String(value)}`);
	if (value.ok === true && "value" in value) return `Ok(${debug(value.value, shape.result)})`;
	if ("error" in value && value.error instanceof ParseIntError) return `Err(${rendered(value.error, DebugParseIntError)})`;
	throw new Error(`a result of no known error: ${String(value)}`);
}

interface Width {
	readonly name: string;
	readonly bits: number;
	readonly signed: boolean;
	readonly namespace: Record<string, unknown>;
}

const WIDTHS: readonly Width[] = [
	{ name: "i8", bits: 8, signed: true, namespace: I8 },
	{ name: "u8", bits: 8, signed: false, namespace: U8 },
	{ name: "i16", bits: 16, signed: true, namespace: I16 },
	{ name: "u16", bits: 16, signed: false, namespace: U16 },
	{ name: "i32", bits: 32, signed: true, namespace: I32 },
	{ name: "u32", bits: 32, signed: false, namespace: U32 },
	{ name: "i64", bits: 64, signed: true, namespace: I64 },
	{ name: "u64", bits: 64, signed: false, namespace: U64 },
	{ name: "i128", bits: 128, signed: true, namespace: I128 },
	{ name: "u128", bits: 128, signed: false, namespace: U128 },
];

/** The value as the runtime holds a value of `width`: a number up to 32 bits, a bigint beyond. */
function held(width: Width, value: bigint): number | bigint {
	return width.bits <= 32 ? Number(value) : value;
}

/** The two halves of `value`'s 128 bits, as the kernel reads its operands. */
function halves(value: bigint): bigint[] {
	const raw = BigInt.asUintN(128, value);
	return [BigInt.asIntN(64, raw), BigInt.asIntN(64, raw >> 64n)];
}

/** Values at the edges of `width` and around its powers of two, then some from a fixed seed. */
function operands(width: Width, count: number): bigint[] {
	const minimum = width.signed ? -(1n << BigInt(width.bits - 1)) : 0n;
	const maximum = width.signed ? (1n << BigInt(width.bits - 1)) - 1n : (1n << BigInt(width.bits)) - 1n;
	const values = new Set<bigint>([0n, 1n, 2n, 3n, 7n, 10n, minimum, minimum + 1n, maximum, maximum - 1n]);
	if (width.signed) for (const value of [-1n, -2n, -3n, -7n, -10n]) values.add(value);
	for (let shift = 1n; shift < BigInt(width.bits); shift += 1n) {
		for (const value of [1n << shift, (1n << shift) - 1n, (1n << shift) + 1n]) {
			if (value <= maximum) values.add(value);
			if (width.signed && -value >= minimum) values.add(-value);
		}
	}
	let seed = 0x2545_f491_4f6c_dd1dn;
	while (values.size < count) {
		seed = BigInt.asUintN(128, seed * 6_364_136_223_846_793_005n + 1_442_695_040_888_963_407n);
		values.add(width.signed ? BigInt.asIntN(width.bits, seed >> 7n) : BigInt.asUintN(width.bits, seed >> 7n));
	}
	return [...values];
}

type Arity = "same" | "counted" | "unary";

interface Operation {
	readonly method: string;
	readonly arity: Arity;
	readonly shape: Shape;
	readonly only?: "signed" | "unsigned";
}

const pair = (first: Shape): Shape => ({ tuple: [first, "bool"] });
const OPERATIONS: readonly Operation[] = [
	...["checked_add", "checked_sub", "checked_mul", "checked_div", "checked_rem", "checked_div_euclid", "checked_rem_euclid"].map(
		(method): Operation => ({ method, arity: "same", shape: { option: "int" } }),
	),
	...["wrapping_add", "wrapping_sub", "wrapping_mul", "wrapping_div", "wrapping_rem", "saturating_add", "saturating_sub", "saturating_mul", "saturating_div", "div_euclid", "rem_euclid", "abs_diff", "min", "max"].map(
		(method): Operation => ({ method, arity: "same", shape: "int" }),
	),
	...["overflowing_add", "overflowing_sub", "overflowing_mul", "overflowing_div", "overflowing_rem"].map(
		(method): Operation => ({ method, arity: "same", shape: pair("int") }),
	),
	...["checked_pow", "checked_shl", "checked_shr"].map((method): Operation => ({ method, arity: "counted", shape: { option: "int" } })),
	...["wrapping_pow", "saturating_pow", "wrapping_shl", "wrapping_shr", "rotate_left", "rotate_right"].map(
		(method): Operation => ({ method, arity: "counted", shape: "int" }),
	),
	...["overflowing_pow", "overflowing_shl", "overflowing_shr"].map((method): Operation => ({ method, arity: "counted", shape: pair("int") })),
	...["count_ones", "count_zeros", "leading_zeros", "trailing_zeros", "leading_ones", "trailing_ones", "swap_bytes", "reverse_bits", "wrapping_neg", "isqrt"].map(
		(method): Operation => ({ method, arity: "unary", shape: "int" }),
	),
	...["checked_neg", "checked_ilog2", "checked_ilog10"].map((method): Operation => ({ method, arity: "unary", shape: { option: "int" } })),
	{ method: "overflowing_neg", arity: "unary", shape: pair("int") },
	...["checked_abs", "checked_isqrt"].map((method): Operation => ({ method, arity: "unary", shape: { option: "int" }, only: "signed" })),
	...["wrapping_abs", "unsigned_abs", "signum"].map((method): Operation => ({ method, arity: "unary", shape: "int", only: "signed" })),
	{ method: "overflowing_abs", arity: "unary", shape: pair("int"), only: "signed" },
	{ method: "is_power_of_two", arity: "unary", shape: "bool", only: "unsigned" },
	{ method: "is_multiple_of", arity: "same", shape: "bool", only: "unsigned" },
	{ method: "checked_next_power_of_two", arity: "unary", shape: { option: "int" }, only: "unsigned" },
];

function camel(method: string): string {
	return method.replace(/_([a-z0-9])/g, (_, letter: string) => letter.toUpperCase());
}

function member(width: Width, name: string): (...arguments_: unknown[]) => unknown {
	const candidate = width.namespace[name];
	if (typeof candidate !== "function") throw new Error(`${width.name} has no ${name}`);
	return (...arguments_) => Reflect.apply(candidate, width.namespace, arguments_);
}

function record(width: Width, name: string): { fmt(value: unknown, formatter: Formatter): unknown } {
	const candidate = width.namespace[name];
	if (typeof candidate !== "object" || candidate === null || !("fmt" in candidate) || typeof candidate.fmt !== "function") {
		throw new Error(`${width.name} has no ${name} record`);
	}
	const fmt = candidate.fmt;
	return { fmt: (value, formatter) => Reflect.apply(fmt, candidate, [value, formatter]) };
}

/** What the runtime gives for `run`, as Rust writes it, or `panic`. */
function runtime(run: () => unknown, shape: Shape): string {
	let value: unknown;
	try {
		value = run();
	} catch (error) {
		if (error instanceof RustPanic) return "panic";
		throw error;
	}
	return debug(value, shape);
}

/** The runtime's text for the kernel's `format` export. */
function formatted(width: Width, value: number | bigint): string {
	const display = record(width, "Display");
	return [
		rendered(value, display),
		rendered(value, record(width, "LowerHex")),
		rendered(value, record(width, "UpperHex")),
		rendered(value, record(width, "Octal")),
		rendered(value, record(width, "Binary")),
		rendered(value, record(width, "LowerHex"), { alternate: true }),
		rendered(value, record(width, "LowerExp")),
		rendered(value, display, { sign: "+" }),
		rendered(value, display, { width: 45, align: "right" }),
		rendered(value, display, { width: 45, zeroPad: true }),
	].join(" ");
}

const CAST_TARGETS = [I8, U8, I16, U16, I32, U32, I64, U64, I128, U128];

/** The runtime's casts of `value`, a value of `source`, to every type, as the back end writes them. */
function casts(source: string, value: number | bigint): unknown[] {
	const integers = CAST_TARGETS.map((target) => target.cast(value, source));
	const floats = typeof value === "bigint" ? [F32.fromBigInt(value), F64.fromBigInt(value)] : [Math.fround(value), value];
	return [...integers, ...floats];
}

const CAST_SHAPE: Shape = { tuple: [...CAST_TARGETS.map((): Shape => "int"), "f32", "f64"] };
const FLOAT_CAST_SHAPE: Shape = { tuple: [...CAST_TARGETS.map((): Shape => "int"), "f32"] };
const PARSE_SHAPE: Shape = { tuple: [{ result: "int" }, { result: "int" }, { result: "int" }] };

for (const width of WIDTHS) {
	const values = operands(width, width.bits <= 16 ? 64 : 96);
	const counts = [0n, 1n, 2n, 3n, 7n, 8n, 15n, 16n, 31n, 32n, 33n, 63n, 64n, 65n, 127n, 128n, 129n, 255n, 4_294_967_295n];
	for (const operation of OPERATIONS) {
		if (operation.only === "signed" && !width.signed) continue;
		if (operation.only === "unsigned" && width.signed) continue;
		const name = `kernel_${width.name}_${operation.method}`;
		const run = member(width, camel(operation.method));
		const pairs: [bigint, bigint][] =
			operation.arity === "same"
				? values.flatMap((left) => values.map((right): [bigint, bigint] => [left, right]))
				: operation.arity === "counted"
					? values.flatMap((left) => counts.map((count): [bigint, bigint] => [left, count]))
					: values.map((value): [bigint, bigint] => [value, 0n]);
		for (const [left, right] of pairs) {
			const expected = await kernel(name, operation.arity === "unary" ? halves(left) : [...halves(left), ...halves(right)]);
			const actual = runtime(
				() =>
					operation.arity === "unary"
						? run(held(width, left))
						: run(held(width, left), operation.arity === "same" ? held(width, right) : Number(right)),
				operation.shape,
			);
			compare(`${width.name}.${operation.method}(${left}${operation.arity === "unary" ? "" : `, ${right}`})`, expected, actual);
		}
	}
	const parse = member(width, "fromStrRadix");
	for (const value of values) {
		const runtimeValue = held(width, value);
		compare(`${width.name} format ${value}`, await kernel(`kernel_${width.name}_format`, halves(value)), formatted(width, runtimeValue));
		compare(
			`${width.name} parse ${value}`,
			await kernel(`kernel_${width.name}_parse`, halves(value)),
			runtime(
				() => [
					parse(rendered(runtimeValue, record(width, "LowerHex")), 16),
					parse(rendered(runtimeValue, record(width, "Octal")), 8),
					parse(rendered(runtimeValue, record(width, "Display")), 10),
				],
				PARSE_SHAPE,
			),
		);
		compare(`${width.name} cast ${value}`, await kernel(`kernel_${width.name}_cast`, halves(value)), runtime(() => casts(width.name, runtimeValue), CAST_SHAPE));
	}
}

const floats = [0, -0, 0.5, -0.5, 1.5, -1.5, 127.9, 128, 255.5, 256, -129, 2 ** 31, -(2 ** 31) - 1, 2 ** 32, 2 ** 53 + 2, 2 ** 63, -(2 ** 63), 2 ** 64, 2 ** 127, 2 ** 128, 1e300, -1e300, Number.NaN, Infinity, -Infinity, 1e-310];
for (const value of floats) {
	compare(
		`f64 cast ${value}`,
		await kernel("kernel_f64_cast", [value]),
		runtime(() => [...CAST_TARGETS.map((target) => target.cast(value, "f64")), Math.fround(value)], FLOAT_CAST_SHAPE),
	);
}

finish("integer");
