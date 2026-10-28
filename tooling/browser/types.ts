// IDL types as the Rust types of the bindings, and the TypeScript of the declarations. A type
// the compiler converts as it is (a handle, a string, a number) is that type; one it has no
// conversion for is any value of the platform, `JsValue`.
import type { IdlType } from "./idl.ts";
import { dictionaryFields, type Model } from "./model.ts";
import { typeName } from "../bindings/names.ts";

/**
 * Where a type is written: what a binding is handed or gives, or what a dictionary holds. A
 * dictionary the platform gives holds `field`s, which a value of the platform is converted
 * to; one only handed to the platform holds `handed` values, which are only converted from.
 */
export type Position = "argument" | "result" | "field" | "handed";

/** Whether a value written at `position` goes to the platform and never comes from it. */
function handedOnly(position: Position): boolean {
	return position === "argument" || position === "handed";
}

export type Mapped = {
	readonly rust: string;
	readonly ts: string;
};

/** A union of the platform's types, as an enum of Rust's. */
export type Union = {
	readonly name: string;
	readonly variants: readonly { readonly name: string; readonly type: IdlType; readonly test: string | null; readonly position: Position }[];
};

const STRINGS = new Set(["DOMString", "USVString", "ByteString", "CSSOMString"]);

const NUMBERS: ReadonlyMap<string, string> = new Map([
	["byte", "i8"],
	["octet", "u8"],
	["short", "i16"],
	["unsigned short", "u16"],
	["long", "i32"],
	["unsigned long", "u32"],
	["long long", "i64"],
	["unsigned long long", "u64"],
	["float", "f32"],
	["unrestricted float", "f32"],
	["double", "f64"],
	["unrestricted double", "f64"],
]);

/**
 * Callbacks that must be constructors (`IsConstructor`), which no closure is: what a binding
 * takes and gives of one is any value.
 */
const CONSTRUCTORS = new Set(["CustomElementConstructor"]);

/** What the compiler has no conversion for: any value of the platform. */
const VALUES = new Set([
	"any", "object", "bigint", "symbol", "ArrayBuffer", "SharedArrayBuffer", "DataView", "Int8Array", "Int16Array",
	"Int32Array", "Uint8Array", "Uint16Array", "Uint32Array", "Uint8ClampedArray", "BigInt64Array", "BigUint64Array",
	"Float16Array", "Float32Array", "Float64Array", "ArrayBufferView", "BufferSource", "AllowSharedBufferSource",
]);

/** The buffers a binding takes as bytes, a `Uint8Array`, which each of them takes. */
const HANDED_BYTES = new Set(["ArrayBufferView", "BufferSource", "AllowSharedBufferSource", "Uint8Array"]);

/** The buffers the platform gives that are bytes, whatever view of them it gives. */
const GIVEN_BYTES = new Set(["ArrayBuffer", "ArrayBufferView", "BufferSource", "AllowSharedBufferSource", "Uint8Array", "Uint8ClampedArray", "DataView"]);

/** The TypeScript of a buffer type that the language's library has no name of. */
const BUFFER_TYPES: ReadonlyMap<string, string> = new Map([
	["BufferSource", "ArrayBuffer | ArrayBufferView"],
	["AllowSharedBufferSource", "ArrayBufferLike | ArrayBufferView"],
	["ArrayBufferView", "ArrayBufferView"],
]);

export class TypeMapper {
	readonly unions = new Map<string, Union>();
	/** The dictionaries and enumerations a mapped type names, which are generated with it. */
	readonly reached = new Set<string>();
	/** The dictionaries the platform gives, and what their fields hold: their values come from it. */
	readonly given = new Set<string>();
	/** The enumerations the platform gives a value of. */
	readonly givenEnums = new Set<string>();

	constructor(
		readonly model: Model,
		/** The interfaces that are generated. */
		readonly interfaces: ReadonlySet<string>,
	) {}

	/** Where the fields of the dictionary `name` are written. */
	fieldPosition(name: string): Position {
		return this.given.has(name) ? "field" : "handed";
	}

	/**
	 * Marks every dictionary that a dictionary the platform gives holds, through its fields, as
	 * given too. Done once every binding is mapped and before any dictionary is written.
	 */
	settleGiven(): void {
		let pending = [...this.given];
		while (pending.length > 0) {
			const known = new Set(this.given);
			for (const name of pending) for (const field of dictionaryFields(this.model, name)) this.map(field.type, "field");
			pending = [...this.given].filter((name) => !known.has(name));
		}
	}

	/** The Rust and TypeScript of `type` where it is written, or `null` if it names what is not generated. */
	map(type: IdlType, position: Position): Mapped | null {
		if (type.nullable) {
			const inner = this.map({ ...type, nullable: false }, position);
			if (inner === null) return null;
			if (inner.rust.startsWith("Option<") || inner.rust === "()" || inner.rust === "JsValue" || inner.rust === "&JsValue") return inner;
			return { rust: `Option<${inner.rust}>`, ts: `${inner.ts} | null` };
		}
		if (type.union) return this.union(type, position);
		switch (type.generic) {
			case "sequence":
			case "FrozenArray":
			case "ObservableArray": {
				const [element] = type.parts;
				if (element === undefined) return null;
				const held = handedOnly(position) ? "handed" : "field";
				const mapped = this.map(element, position === "argument" ? "argument" : held);
				if (mapped === null) return null;
				const owned = mapped.rust.startsWith("&") && !mapped.rust.startsWith("&str") ? mapped.rust.slice(1) : mapped.rust;
				// The platform takes a sequence as any iterable, and what it gives is read as one.
				const ts = `Iterable<${mapped.ts}>`;
				return position === "argument" ? { rust: `&[${owned}]`, ts } : { rust: `Vec<${mapped.rust}>`, ts };
			}
			// What the iterator of an iterable gives, copied: its values, or its pairs of a
			// string and a value.
			case "iterator": {
				const [first, second] = type.parts;
				if (first === undefined || position !== "result") return null;
				if (second === undefined) {
					const mapped = this.map(first, "field");
					return mapped === null ? null : { rust: `Vec<${mapped.rust}>`, ts: `IterableIterator<${mapped.ts}>` };
				}
				if (first.name === null || !STRINGS.has(first.name)) return null;
				const mapped = this.map(second, "field");
				return mapped === null ? null : { rust: `Vec<(String, ${mapped.rust})>`, ts: `IterableIterator<[string, ${mapped.ts}]>` };
			}
			case "Promise": {
				const [settled] = type.parts;
				if (settled === undefined || position !== "result") return null;
				const mapped = this.map(settled, "result");
				return mapped === null ? null : { rust: `Promised<${mapped.rust}>`, ts: `Promise<${mapped.ts}>` };
			}
			case "record": {
				const [key, held] = type.parts;
				if (key === undefined || held === undefined) return null;
				const mapped = this.map(held, handedOnly(position) ? "handed" : "field");
				if (mapped === null) return null;
				const ts = `Record<string, ${mapped.ts}>`;
				if (position !== "argument") return { rust: `Vec<(String, ${mapped.rust})>`, ts };
				const element = this.map(held, "argument");
				const owned = element === null || (element.rust.startsWith("&") && !element.rust.startsWith("&str")) ? mapped.rust : element.rust;
				return { rust: `&[(&str, ${owned})]`, ts };
			}
		}
		const name = type.name;
		if (name === null) return null;
		return this.named(name, position);
	}

	private named(name: string, position: Position): Mapped | null {
		// The text of a URL is a `USVString`, which takes a `URL` as the text it converts to.
		if (name === "USVString" && handedOnly(position)) return position === "argument" ? { rust: "&str", ts: "string | URL" } : { rust: "String", ts: "string | URL" };
		if (STRINGS.has(name)) return position === "argument" ? { rust: "&str", ts: "string" } : { rust: "String", ts: "string" };
		if (name === "boolean") return { rust: "bool", ts: "boolean" };
		const number = NUMBERS.get(name);
		if (number !== undefined) return { rust: number, ts: "number" };
		// What gives nothing is `void`, as TypeScript's own library declares the platform.
		if (name === "undefined") return position === "result" ? { rust: "()", ts: "void" } : null;
		if (handedOnly(position) ? HANDED_BYTES.has(name) : GIVEN_BYTES.has(name)) {
			const ts = BUFFER_TYPES.get(name) ?? name;
			return position === "argument" ? { rust: "&[u8]", ts } : { rust: "Vec<u8>", ts };
		}
		if (VALUES.has(name)) return value(position);
		const typedef = this.model.typedefs.get(name);
		// A union the IDL names is the enum of that name: `RenderingContext`.
		if (typedef !== undefined && typedef.union && !typedef.nullable) return this.union(typedef, position, typeName(name));
		if (typedef !== undefined) return this.map(typedef, position);
		if (this.model.callbacks.has(name) || this.model.interfaces.get(name)?.kind === "callback interface") return this.callback(name, position);
		if (this.interfaces.has(name)) {
			return position === "argument" ? { rust: `&${typeName(name)}`, ts: name } : { rust: typeName(name), ts: name };
		}
		if (this.model.dictionaries.has(name)) {
			this.reached.add(name);
			if (!handedOnly(position) && !this.given.has(name)) {
				this.given.add(name);
				const parent = this.model.dictionaries.get(name)?.inherits;
				if (parent !== null && parent !== undefined) this.map({ ...NAMED, name: parent }, position);
			}
			return position === "argument" ? { rust: `&${typeName(name)}`, ts: name } : { rust: typeName(name), ts: name };
		}
		if (this.model.enums.has(name)) {
			this.reached.add(name);
			if (!handedOnly(position)) this.givenEnums.add(name);
			return { rust: typeName(name), ts: name };
		}
		return null;
	}

	/**
	 * A callback. What the platform is handed is any function, as TypeScript's own library
	 * declares it, and a callback interface takes an object with its operation as well. What it gives back is what
	 * was stored: a function only where converting to the callback made sure of one.
	 */
	private callback(name: string, position: Position): Mapped {
		if (CONSTRUCTORS.has(name)) return value(position);
		const declared = this.model.callbacks.get(name);
		if (handedOnly(position)) {
			const operation = this.model.interfaces.get(name)?.members.find(({ member }) => member.kind === "operation")?.member;
			const ts = operation?.kind === "operation" ? `Function | { ${operation.name}(...args: never[]): unknown }` : "Function";
			return position === "argument" ? { rust: "&JsFunction", ts } : { rust: "JsFunction", ts };
		}
		return declared === undefined || declared.storesAnyObject ? value(position) : { rust: "JsFunction", ts: "HostFunction" };
	}

	/** A union's enum: named as the IDL names it, or for its variants, `StringOrElement`. */
	private union(type: IdlType, position: Position, named: string | null = null): Mapped | null {
		const members = flattened(type, this.model);
		const [only, ...others] = members.filter((member) => member.name !== "undefined");
		// `(T or undefined)`, which the platform gives for nothing as a JavaScript `Map` does.
		// Handed, `None` would be `null`, which the platform converts to a value.
		if (only !== undefined && others.length === 0 && members.length > 1) {
			if (handedOnly(position)) return null;
			const inner = this.map(only, position);
			if (inner === null || inner.rust === "JsValue") return inner;
			return { rust: inner.rust.startsWith("Option<") ? inner.rust : `Option<${inner.rust}>`, ts: `${inner.ts} | undefined` };
		}
		const variants: { name: string; type: IdlType; test: string | null; position: Position }[] = [];
		const held = handedOnly(position) ? "handed" : "field";
		for (const member of members) {
			const mapped = this.map({ ...member, nullable: false }, held);
			if (mapped === null) return null;
			// What the platform gives is told apart by what it is; one with what the compiler
			// has no conversion for is any value.
			if (!handedOnly(position) && mapped.rust === "JsValue") return value(position);
			variants.push({ name: variantOf(member), type: member, test: this.test(member), position: held });
		}
		// Told apart where the platform gives one: each variant needs a test.
		if (!handedOnly(position) && variants.some((variant) => variant.test === null)) return value(position);
		const name = named ?? variants.map((variant) => variant.name).join("Or");
		// One the platform gives too holds what it gives: its variants are written as fields.
		const known = this.unions.get(name);
		if (known === undefined || (held === "field" && known.variants.some((variant) => variant.position === "handed"))) this.unions.set(name, { name, variants });
		const ts = members.map((member) => this.map({ ...member, nullable: false }, held)?.ts ?? "unknown").join(" | ");
		const mapped = { rust: name, ts };
		return members.some((member) => member.nullable) ? { rust: `Option<${name}>`, ts: `${ts} | null` } : mapped;
	}

	/** How a value of the platform is told to be of `type`, where it can be. */
	private test(type: IdlType): string | null {
		if (type.generic !== "") return type.generic === "sequence" || type.generic === "FrozenArray" ? "instance_of = \"Array\"" : null;
		const name = type.name;
		if (name === null) return null;
		if (STRINGS.has(name)) return "type_of = \"string\"";
		if (name === "boolean") return "type_of = \"boolean\"";
		if (NUMBERS.has(name)) return "type_of = \"number\"";
		const typedef = this.model.typedefs.get(name);
		if (typedef !== undefined) return this.test(typedef);
		if (this.interfaces.has(name) && this.model.interfaces.get(name)?.withoutObject !== true) return `instance_of = "${name}"`;
		return null;
	}
}

/** A type by its name alone. */
const NAMED: IdlType = { generic: "", nullable: false, union: false, name: null, parts: [], extAttrs: [] };

function value(position: Position): Mapped {
	return position === "argument" ? { rust: "&JsValue", ts: "unknown" } : { rust: "JsValue", ts: "unknown" };
}

/**
 * The members of a union, its typedefs and the unions in it opened up. A buffer typedef stays
 * whole: it is bytes, not one of the views it names.
 */
function flattened(type: IdlType, model: Model): IdlType[] {
	return type.parts.flatMap((part) => {
		if (part.union) return flattened(part, model);
		if (part.name !== null && BUFFER_TYPES.has(part.name)) return [part];
		const typedef = part.name === null ? undefined : model.typedefs.get(part.name);
		if (typedef !== undefined && typedef.union) return flattened(typedef, model).map((member) => ({ ...member, nullable: member.nullable || part.nullable }));
		return [part];
	});
}

/** A variant's name, from its type: `String`, `Element`, `ElementSequence`. */
function variantOf(type: IdlType): string {
	if (type.generic !== "") {
		const [element] = type.parts;
		return `${element === undefined ? "" : variantOf(element)}${typeName(type.generic === "record" ? "Record" : "Sequence")}`;
	}
	const name = type.name ?? "Value";
	if (STRINGS.has(name)) return "String";
	return typeName(name);
}
