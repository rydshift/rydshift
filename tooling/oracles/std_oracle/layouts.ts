// Replays rustc's layouts of the types `layout_oracle` writes: each line's recipe composed by the
// runtime (`slice/sort/rust-layout.ts` and what composes it) must give rustc's size and
// alignment, and the sizes of an option and of an option of an option of the type, which follow
// from its niche.
import { enumeration } from "../../../mirror/typescript/src/slice/sort/enumeration.ts";
import {
	arrayLayout,
	type LayoutInteger,
	type LayoutRepr,
	nicheMax,
	REPR_RUST,
	type RustLayout,
} from "../../../mirror/typescript/src/slice/sort/rust-layout.ts";
import { univariant } from "../../../mirror/typescript/src/slice/sort/univariant.ts";

const WORD_MAX = (1n << 64n) - 1n;

/** A primitive's layout, by the recipe's name for it. */
const LEAVES: Record<string, RustLayout> = {
	u8: { size: 1, align: 1 },
	i8: { size: 1, align: 1 },
	u16: { size: 2, align: 2 },
	i16: { size: 2, align: 2 },
	u32: { size: 4, align: 4 },
	i32: { size: 4, align: 4 },
	u64: { size: 8, align: 8 },
	i64: { size: 8, align: 8 },
	u128: { size: 16, align: 16 },
	i128: { size: 16, align: 16 },
	usize: { size: 8, align: 8 },
	isize: { size: 8, align: 8 },
	f32: { size: 4, align: 4 },
	f64: { size: 8, align: 8 },
	bool: { size: 1, align: 1, niche: { offset: 0, bytes: 1, start: 0n, end: 1n } },
	char: { size: 4, align: 4, niche: { offset: 0, bytes: 4, start: 0n, end: 0x10_ffffn } },
	unit: { size: 0, align: 1 },
	ref: { size: 8, align: 8, niche: { offset: 0, bytes: 8, start: 1n, end: WORD_MAX } },
	box: { size: 8, align: 8, niche: { offset: 0, bytes: 8, start: 1n, end: WORD_MAX } },
	nz8: { size: 1, align: 1, niche: { offset: 0, bytes: 1, start: 1n, end: 0xffn } },
	nz32: { size: 4, align: 4, niche: { offset: 0, bytes: 4, start: 1n, end: 0xffff_ffffn } },
	nz64: { size: 8, align: 8, niche: { offset: 0, bytes: 8, start: 1n, end: WORD_MAX } },
	never: { size: 0, align: 1, uninhabited: true },
};

const INTEGERS: Record<number, LayoutInteger> = { 1: 1, 2: 2, 4: 4, 8: 8, 16: 16 };

/** A recipe read from its text, one character at a time. */
class Recipe {
	position = 0;
	constructor(readonly text: string) {}

	peek(): string | undefined {
		return this.text[this.position];
	}

	expect(character: string): boolean {
		if (this.peek() !== character) return false;
		this.position += 1;
		return true;
	}

	/** The characters up to any of `stops`. */
	word(stops: string): string {
		const start = this.position;
		while (this.position < this.text.length && !stops.includes(this.text[this.position] ?? "")) this.position += 1;
		return this.text.slice(start, this.position);
	}

	/** The types of a list up to `close`, separated by commas. */
	list(close: string): RustLayout[] | undefined {
		const parts: RustLayout[] = [];
		if (this.expect(close)) return parts;
		for (;;) {
			const part = this.layout();
			if (part === undefined) return undefined;
			parts.push(part);
			if (this.expect(close)) return parts;
			if (!this.expect(",")) return undefined;
		}
	}

	/** A `repr` from its flags: `c`, `p<pack>`, `a<align>`, `i:<integer>`. */
	repr(flags: string): LayoutRepr | undefined {
		let repr: LayoutRepr = {};
		for (const flag of flags === "" ? [] : flags.split("+")) {
			if (flag === "c") repr = { ...repr, c: true };
			else if (flag.startsWith("p")) repr = { ...repr, pack: Number(flag.slice(1)) };
			else if (flag.startsWith("a")) repr = { ...repr, align: Number(flag.slice(1)) };
			else if (flag.startsWith("i:")) {
				const name = flag.slice(2);
				const integer = INTEGERS[Number(name.slice(1)) / 8];
				if (integer === undefined) return undefined;
				repr = { ...repr, int: { integer, signed: name.startsWith("i") } };
			} else return undefined;
		}
		return repr;
	}

	layout(): RustLayout | undefined {
		if (this.expect("(")) {
			const parts = this.list(")");
			return parts === undefined ? undefined : univariant(parts, REPR_RUST, parts.length > 0);
		}
		if (this.expect("[")) {
			const element = this.layout();
			if (element === undefined || !this.expect(";")) return undefined;
			const count = Number(this.word("]"));
			return this.expect("]") ? arrayLayout(element, count) : undefined;
		}
		if (this.expect("S")) {
			if (!this.expect("{")) return undefined;
			const repr = this.repr(this.word("|"));
			if (repr === undefined || !this.expect("|")) return undefined;
			const fields = this.list("}");
			return fields === undefined ? undefined : univariant(fields, repr, false);
		}
		if (this.expect("E")) return this.enumeration();
		return LEAVES[this.word(",)];}")];
	}

	enumeration(): RustLayout | undefined {
		if (!this.expect("{")) return undefined;
		const repr = this.repr(this.word("|"));
		if (repr === undefined || !this.expect("|")) return undefined;
		const variants: RustLayout[][] = [];
		const discriminants: bigint[] = [];
		const mask = nicheMax(repr.int?.integer ?? 8);
		for (;;) {
			let discriminant = BigInt(variants.length);
			if (this.expect("=")) {
				discriminant = BigInt(this.word(":"));
				if (!this.expect(":")) return undefined;
			}
			discriminants.push(discriminant & mask);
			const fields: RustLayout[] = [];
			if (this.peek() !== ";" && this.peek() !== "}") {
				for (;;) {
					const field = this.layout();
					if (field === undefined) return undefined;
					fields.push(field);
					if (!this.expect(",")) break;
				}
			}
			variants.push(fields);
			if (this.expect("}")) break;
			if (!this.expect(";")) return undefined;
		}
		return enumeration(variants, discriminants, repr);
	}
}

/** An option of `layout`, as `Option` is an enum of a variant of nothing and one of it. */
function option(layout: RustLayout): RustLayout {
	return enumeration([[], [layout]], [0n, 1n], REPR_RUST);
}

const oracle = new URL("../../../target/release/layout_oracle", import.meta.url);
const output = await new Deno.Command(oracle, { stdout: "piped", stderr: "inherit" }).output();
if (!output.success) throw new Error(`the layout oracle failed with ${output.code}`);
let cases = 0;
let failures = 0;
for (const line of new TextDecoder().decode(output.stdout).split("\n")) {
	if (line === "") continue;
	const [text = "", ...numbers] = line.split("\t");
	const expected = numbers.map(Number);
	if (expected.length !== 4 || expected.some(Number.isNaN)) throw new Error(`unreadable line: ${line}`);
	cases += 1;
	const recipe = new Recipe(text);
	const composed = recipe.layout();
	if (composed === undefined || recipe.position !== text.length) {
		failures += 1;
		console.log(`unparsed recipe: ${text}`);
		continue;
	}
	const optioned = option(composed);
	const actual = [composed.size, composed.align, optioned.size, option(optioned).size];
	if (actual.join(",") !== expected.join(",")) {
		failures += 1;
		if (failures <= 20) console.log(`${text}: rustc [${expected.join(", ")}], runtime [${actual.join(", ")}]`);
	}
}
console.log(`layouts: ${cases - failures} of ${cases} agree`);
if (failures > 0) Deno.exit(1);
