// A Swift type as its fragments spell it, and the Rust a binding takes or gives for it: each
// with the Swift type a translation holds there, which is what the probe checks Swift takes.
import type { Fragment } from "./graph.ts";
import { knownPrecise } from "./known.ts";

export type SwiftType =
	| { readonly kind: "named"; readonly precise: string | null; readonly spelling: string; readonly arguments: readonly SwiftType[] }
	| { readonly kind: "optional"; readonly inner: SwiftType }
	| { readonly kind: "array"; readonly element: SwiftType }
	| { readonly kind: "tuple"; readonly parts: readonly SwiftType[] }
	| { readonly kind: "unsupported"; readonly reason: string };

type Token =
	| { readonly kind: "name"; readonly precise: string | null; readonly spelling: string }
	| { readonly kind: "word"; readonly spelling: string }
	| { readonly kind: "mark"; readonly spelling: string };

const MARKS = ["->", "...", "[", "]", "(", ")", "<", ">", "?", "!", ",", ":", ".", "&", "="];

function tokens(fragments: readonly Fragment[]): Token[] {
	const read: Token[] = [];
	for (const fragment of fragments) {
		switch (fragment.kind) {
			case "typeIdentifier":
				read.push({ kind: "name", precise: fragment.precise, spelling: fragment.spelling });
				break;
			case "text": {
				let rest = fragment.spelling;
				while (rest.length > 0) {
					const space = /^\s+/.exec(rest);
					if (space !== null) {
						rest = rest.slice(space[0].length);
						continue;
					}
					const mark = MARKS.find((candidate) => rest.startsWith(candidate));
					if (mark === undefined) {
						// A name the graph spells as text (`AnyObject`) runs to the next mark.
						const word = /^[^\s\[\]()<>?!,:.&=-]+/.exec(rest)?.[0] ?? rest;
						read.push({ kind: "word", spelling: word });
						rest = rest.slice(word.length);
						continue;
					}
					read.push({ kind: "mark", spelling: mark });
					rest = rest.slice(mark.length);
				}
				break;
			}
			default:
				read.push({ kind: "word", spelling: fragment.spelling });
		}
	}
	return read;
}

function unsupported(reason: string): SwiftType {
	return { kind: "unsupported", reason };
}

/** What the words before a type say it is, where it is not one a binding can cross. */
const WORDS: Readonly<Record<string, string>> = {
	inout: "a parameter Swift writes back to (`inout`)",
	some: "an opaque type (`some`)",
	any: "an existential (`any`)",
	"@escaping": "a closure",
	"@Sendable": "a closure",
	"@autoclosure": "a closure",
	borrowing: "a borrowed parameter",
	consuming: "a consumed parameter",
	sending: "a sent parameter",
};

class Parser {
	position = 0;
	constructor(readonly read: readonly Token[]) {}

	peek(): Token | undefined {
		return this.read[this.position];
	}

	mark(spelling: string): boolean {
		const token = this.peek();
		if (token?.kind === "mark" && token.spelling === spelling) {
			this.position += 1;
			return true;
		}
		return false;
	}

	type(): SwiftType {
		const token = this.peek();
		if (token === undefined) return unsupported("no type");
		if (token.kind === "word") {
			this.position += 1;
			const reason = WORDS[token.spelling];
			return unsupported(reason ?? `\`${token.spelling}\``);
		}
		let type = this.primary();
		for (;;) {
			if (this.mark("?") || this.mark("!")) type = type.kind === "optional" ? unsupported("an optional of an optional") : { kind: "optional", inner: type };
			else if (this.mark("&")) return unsupported("a composition of protocols");
			else if (this.mark("->")) return unsupported("a closure");
			else if (this.mark("...")) return unsupported("a variadic parameter");
			else return type;
		}
	}

	primary(): SwiftType {
		const token = this.peek();
		if (token === undefined) return unsupported("no type");
		if (this.mark("[")) {
			const element = this.type();
			if (element.kind === "unsupported") return element;
			if (this.mark(":")) {
				this.type();
				this.mark("]");
				return unsupported("a dictionary");
			}
			if (!this.mark("]")) return unsupported("an array Swift spells otherwise");
			return { kind: "array", element };
		}
		if (this.mark("(")) {
			const parts: SwiftType[] = [];
			while (!this.mark(")")) {
				if (this.peek() === undefined) return unsupported("an unclosed tuple");
				parts.push(this.type());
				this.mark(",");
			}
			if (this.peek()?.kind === "word" || (this.peek()?.kind === "mark" && this.peek()?.spelling === "->")) return unsupported("a closure");
			return parts.length === 1 && parts[0] !== undefined ? parts[0] : { kind: "tuple", parts };
		}
		if (token.kind !== "name") {
			this.position += 1;
			return unsupported(`\`${token.spelling}\``);
		}
		this.position += 1;
		let named: Token = token;
		// A nested type is its last name: `NSString.CompareOptions`.
		while (this.mark(".")) {
			const next = this.peek();
			if (next?.kind !== "name") return unsupported("a path Swift spells otherwise");
			this.position += 1;
			named = next;
		}
		const arguments_: SwiftType[] = [];
		if (this.mark("<")) {
			while (!this.mark(">")) {
				if (this.peek() === undefined) return unsupported("an unclosed generic type");
				const argument = this.type();
				if (argument.kind === "unsupported") return argument;
				arguments_.push(argument);
				this.mark(",");
			}
			// A type nested in a generic one, `Array<Int>.Index`, is its last name.
			if (this.mark(".")) return this.primary();
		}
		return { kind: "named", precise: named.precise, spelling: named.spelling, arguments: arguments_ };
	}
}

/** The type `fragments` spell, with nothing after it. */
export function parseType(fragments: readonly Fragment[]): SwiftType {
	const parser = new Parser(tokens(fragments));
	const type = parser.type();
	if (type.kind === "unsupported") return type;
	return parser.peek() === undefined ? type : unsupported("a type Swift spells with more after it");
}

/** The type of a parameter: what its fragments spell after its name. */
export function parameterType(fragments: readonly Fragment[]): SwiftType {
	const colon = fragments.findIndex((fragment) => fragment.kind === "text" && fragment.spelling.includes(":"));
	if (colon === -1) return unsupported("a parameter with no type");
	const after = fragments[colon]?.spelling.split(":").slice(1).join(":") ?? "";
	return parseType([{ kind: "text", spelling: after, precise: null }, ...fragments.slice(colon + 1)]);
}

/** Where a type is written, which says how a value of it crosses. */
export type Position = "parameter" | "output";

/** A Rust type and the Swift type a translation holds for it. */
export type Mapped = { readonly rust: string; readonly swift: string };

export type Mapping = Mapped | { readonly skipped: string };

/** What a binding names of the bound types: a handle, which is borrowed where it is handed, or a
 * value, which crosses as itself. */
export type Bound = { readonly rust: string; readonly swift: string; readonly handle: boolean };

/** Swift's own types, by their identifiers, that cross as a Rust type of the same values. */
const SCALARS: ReadonlyMap<string, Mapped> = new Map([
	["s:Sb", { rust: "bool", swift: "Swift.Bool" }],
	["s:Si", { rust: "isize", swift: "Swift.Int" }],
	["s:s4Int8V", { rust: "i8", swift: "Swift.Int8" }],
	["s:s5Int16V", { rust: "i16", swift: "Swift.Int16" }],
	["s:s5Int32V", { rust: "i32", swift: "Swift.Int32" }],
	["s:s5Int64V", { rust: "i64", swift: "Swift.Int64" }],
	["s:s5UInt8V", { rust: "u8", swift: "Swift.UInt8" }],
	["s:s6UInt16V", { rust: "u16", swift: "Swift.UInt16" }],
	["s:s6UInt32V", { rust: "u32", swift: "Swift.UInt32" }],
	["s:s6UInt64V", { rust: "u64", swift: "Swift.UInt64" }],
	["s:Sd", { rust: "f64", swift: "Swift.Double" }],
	["s:Sf", { rust: "f32", swift: "Swift.Float" }],
	// `Array<Element>.Index`, Swift's own alias of `Int`, in a module the graphs do not extract.
	["s:Sa5Indexa", { rust: "isize", swift: "Swift.Int" }],
]);

/** `CGFloat`, which Swift converts to and from `Double` where a value of one is written. */
export const CG_FLOAT = "s:14CoreFoundation7CGFloatV";
const STRING = "s:SS";
const DATA = "s:10Foundation4DataV";
const UINT = "s:Su";
const UINT8 = "s:s5UInt8V";

/** How `type` crosses at `position`; `nested` where it is inside an optional or an array. */
export function mapType(type: SwiftType, position: Position, bound: (precise: string) => Bound | null, nested = false): Mapping {
	switch (type.kind) {
		case "unsupported":
			return { skipped: type.reason };
		case "tuple":
			return { skipped: type.parts.length === 0 ? "`()` as a value" : "a tuple" };
		case "optional": {
			const inner = mapType(type.inner, position, bound, true);
			if ("skipped" in inner) return inner;
			return { rust: `Option<${inner.rust}>`, swift: `Swift.Optional<${inner.swift}>` };
		}
		case "array": {
			if (type.element.kind === "named" && type.element.precise === UINT8) return { skipped: "an array of `UInt8`, which `[u8]` crosses as `Data`" };
			const element = mapType(type.element, position, bound, true);
			if ("skipped" in element) return element;
			return { rust: position === "parameter" ? `&[${element.rust}]` : `Vec<${element.rust}>`, swift: `Swift.Array<${element.swift}>` };
		}
		case "named": {
			if (type.arguments.length > 0) return { skipped: `the generic type \`${type.spelling}\`` };
			// A type the graphs name with no identifier is one the generator knows by its name.
			const precise = type.precise ?? knownPrecise(type.spelling);
			const scalar = SCALARS.get(precise);
			if (scalar !== undefined) return scalar;
			if (precise === CG_FLOAT) {
				return nested ? { skipped: "a `CGFloat` inside an optional or an array, which Swift does not convert" } : { rust: "f64", swift: "Swift.Double" };
			}
			if (precise === STRING) return { rust: position === "parameter" ? "&str" : "String", swift: "Swift.String" };
			if (precise === DATA) return { rust: position === "parameter" ? "&[u8]" : "Vec<u8>", swift: "Foundation.Data" };
			if (precise === UINT) return { skipped: "a `UInt`, which no Rust integer crosses as" };
			const found = bound(precise);
			if (found === null) return { skipped: `\`${type.spelling}\`, which is not bound` };
			return { rust: found.handle && position === "parameter" ? `&${found.rust}` : found.rust, swift: found.swift };
		}
	}
}
