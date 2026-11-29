// Writes the runtimes' Unicode tables from Rust's own answers for every code point, so each
// runtime classifies and maps characters as the Rust it translates does, whatever Unicode the
// language running it knows.
import { kernel } from "./kernel.ts";

const OUTPUT = new URL("../../../mirror/typescript/src/char/unicode.ts", import.meta.url);
const SWIFT_OUTPUT = new URL("../../../mirror/swift/Sources/RydshiftMirror/char/UnicodeTables.swift", import.meta.url);

interface Flags {
	readonly alphabetic: boolean;
	readonly numeric: boolean;
	readonly uppercase: boolean;
	readonly lowercase: boolean;
	readonly escaped: boolean;
	readonly sigmaCased: boolean;
	readonly sigmaIgnorableOrCased: boolean;
}

interface Properties {
	readonly lower: number[];
	readonly upper: number[];
	readonly flags: Flags;
}

/** A set of code points as sorted ranges, the first and the last of each. */
class Ranges {
	readonly bounds: number[] = [];
	add(code: number): void {
		const last = this.bounds.length - 1;
		if (last >= 0 && this.bounds[last] === code - 1) this.bounds[last] = code;
		else this.bounds.push(code, code);
	}
}

/** Case mappings to one other code point, as runs of four: first, last, step and what is added. */
class Runs {
	readonly runs: number[] = [];
	readonly expansions: number[] = [];
	add(code: number, mapped: number[]): void {
		if (mapped.length !== 1) {
			this.expansions.push(code, mapped.length, ...mapped);
			return;
		}
		const delta = (mapped[0] ?? code) - code;
		if (delta === 0) return;
		const at = this.runs.length - 4;
		if (at >= 0) {
			const [first = 0, last = 0, step = 0, added = 0] = this.runs.slice(at);
			const gap = code - last;
			if (added === delta && (gap === step || (first === last && (gap === 1 || gap === 2)))) {
				this.runs[at + 1] = code;
				this.runs[at + 2] = gap;
				return;
			}
		}
		this.runs.push(code, code, 1, delta);
	}
}

function parse(line: string): Properties | null {
	if (line === "none") return null;
	const [lower = "", upper = "", bits = ""] = line.split(" ");
	const points = (text: string) => text.split(",").map((point) => Number.parseInt(point, 16));
	const flag = (position: number) => bits[position] === "1";
	return {
		lower: points(lower),
		upper: points(upper),
		flags: {
			alphabetic: flag(0),
			numeric: flag(1),
			uppercase: flag(2),
			lowercase: flag(3),
			escaped: flag(4),
			sigmaCased: flag(5),
			sigmaIgnorableOrCased: flag(6),
		},
	};
}

const alphabetic = new Ranges();
const numeric = new Ranges();
const uppercase = new Ranges();
const lowercase = new Ranges();
const escaped = new Ranges();
const cased = new Ranges();
const ignorable = new Ranges();
const toLower = new Runs();
const toUpper = new Runs();

for (let code = 0; code <= 0x10_ffff; code += 1) {
	const properties = parse(await kernel("kernel_char_properties", [code]));
	if (properties === null) continue;
	const { flags } = properties;
	if (flags.alphabetic) alphabetic.add(code);
	if (flags.numeric) numeric.add(code);
	if (flags.uppercase) uppercase.add(code);
	if (flags.lowercase) lowercase.add(code);
	if (flags.escaped) escaped.add(code);
	if (flags.sigmaCased) cased.add(code);
	if (flags.sigmaIgnorableOrCased && !flags.sigmaCased) ignorable.add(code);
	toLower.add(code, properties.lower);
	toUpper.add(code, properties.upper);
}

/** Ranges as the gap from the last range's end to each first, and each one's span. */
function encodedRanges(bounds: readonly number[]): number[] {
	const encoded: number[] = [];
	let previous = 0;
	for (let index = 0; index < bounds.length; index += 2) {
		const first = bounds[index] ?? 0;
		const last = bounds[index + 1] ?? 0;
		encoded.push(first - previous, last - first);
		previous = last;
	}
	return encoded;
}

/** Runs as the gap from the last run's end to each first, its span, step and what it adds. */
function encodedRuns(runs: readonly number[]): number[] {
	const encoded: number[] = [];
	let previous = 0;
	for (let index = 0; index < runs.length; index += 4) {
		const [first = 0, last = 0, step = 1, added = 0] = runs.slice(index, index + 4);
		encoded.push(first - previous, last - first, step, added);
		previous = last;
	}
	return encoded;
}

/** A table as each runtime holds it: its name, what it holds, how its text is decoded, and it. */
interface Table {
	readonly name: string;
	readonly comment: string;
	readonly decoder: "rangesFrom" | "runsFrom" | "expansionsFrom";
	readonly values: readonly number[];
}

const RANGES = "Code points, as sorted ranges: the first and the last of each.";
const RUNS = "Case mappings to one other code point, in runs of four: first, last, step, and what is added.";
const EXPANSIONS = "Case mappings to several code points: the code point, how many, and them.";
const tables: readonly Table[] = [
	{ name: "ALPHABETIC", comment: RANGES, decoder: "rangesFrom", values: encodedRanges(alphabetic.bounds) },
	{ name: "NUMERIC", comment: RANGES, decoder: "rangesFrom", values: encodedRanges(numeric.bounds) },
	{ name: "UPPERCASE", comment: RANGES, decoder: "rangesFrom", values: encodedRanges(uppercase.bounds) },
	{ name: "LOWERCASE", comment: RANGES, decoder: "rangesFrom", values: encodedRanges(lowercase.bounds) },
	{ name: "ESCAPED", comment: `${RANGES} \`Debug\` writes each as an escape.`, decoder: "rangesFrom", values: encodedRanges(escaped.bounds) },
	{ name: "CASED", comment: `${RANGES} A final sigma follows one, past any that are skipped.`, decoder: "rangesFrom", values: encodedRanges(cased.bounds) },
	{ name: "CASE_IGNORABLE", comment: `${RANGES} The final sigma's rule skips each.`, decoder: "rangesFrom", values: encodedRanges(ignorable.bounds) },
	{ name: "TO_LOWERCASE_RUNS", comment: RUNS, decoder: "runsFrom", values: encodedRuns(toLower.runs) },
	{ name: "TO_LOWERCASE_EXPANSIONS", comment: EXPANSIONS, decoder: "expansionsFrom", values: toLower.expansions },
	{ name: "TO_UPPERCASE_RUNS", comment: RUNS, decoder: "runsFrom", values: encodedRuns(toUpper.runs) },
	{ name: "TO_UPPERCASE_EXPANSIONS", comment: EXPANSIONS, decoder: "expansionsFrom", values: toUpper.expansions },
];

/** A table's numbers as the text both runtimes decode: each in base 36, between commas. */
function text(values: readonly number[]): string {
	return values.map((value) => value.toString(36)).join(",");
}

const HEADER = [
	"// Generated by `pixi run generate:unicode` from the answers of Rust's standard library for every",
	"// code point. Change the generator, `tooling/oracles/std_oracle/generate-unicode.ts`, and regenerate.",
];

const typescript = [
	...HEADER,
	'import { expansionsFrom, rangesFrom, runsFrom } from "./properties.ts";',
	"",
	...tables.map(({ name, comment, decoder, values }) =>
		`/** ${comment} */\nexport const ${name}: readonly number[] = /* @__PURE__ */ ${decoder}("${text(values)}");\n`
	),
].join("\n");
await Deno.writeTextFile(OUTPUT, typescript);
console.log(`wrote ${OUTPUT.pathname}`);

const swift = [
	...HEADER,
	"",
	"enum UnicodeTables {",
	...tables.map(({ name, comment, decoder, values }) =>
		`    /// ${comment}\n    static let ${name}: [Int32] = UnicodeTable.${decoder}("${text(values)}")\n`
	),
	"}",
	"",
].join("\n");
await Deno.writeTextFile(SWIFT_OUTPUT, swift);
console.log(`wrote ${SWIFT_OUTPUT.pathname}`);
