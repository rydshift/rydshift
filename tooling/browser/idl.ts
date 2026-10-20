// webidl2's syntax tree, read from what it parsed (untyped, from JavaScript) into types, once:
// a shape this does not expect is an error naming where it is, never a guess.

export type IdlType = {
	/**
	 * `sequence`, `FrozenArray`, `ObservableArray`, `Promise`, `record`, or none; and
	 * `iterator`, which no IDL writes: what an iterable's `values()` and `entries()` give.
	 */
	readonly generic: string;
	readonly nullable: boolean;
	readonly union: boolean;
	/** The type's name, where it is not generic or a union. */
	readonly name: string | null;
	/** The arguments of a generic, or the members of a union. */
	readonly parts: readonly IdlType[];
	readonly extAttrs: readonly ExtAttr[];
};

export type ExtAttr = {
	readonly name: string;
	/** What follows `=`: one name, or a list of names. */
	readonly values: readonly string[];
};

export type Argument = {
	readonly name: string;
	readonly type: IdlType;
	readonly optional: boolean;
	readonly variadic: boolean;
};

export type Member =
	| { readonly kind: "attribute"; readonly name: string; readonly type: IdlType; readonly readonly: boolean; readonly isStatic: boolean; readonly extAttrs: readonly ExtAttr[] }
	| { readonly kind: "operation"; readonly name: string; readonly type: IdlType; readonly arguments: readonly Argument[]; readonly isStatic: boolean; readonly special: string; readonly extAttrs: readonly ExtAttr[] }
	| { readonly kind: "constructor"; readonly arguments: readonly Argument[]; readonly extAttrs: readonly ExtAttr[] }
	| { readonly kind: "const"; readonly name: string; readonly type: IdlType; readonly value: string }
	| { readonly kind: "iterable" | "maplike" | "setlike" | "async iterable"; readonly types: readonly IdlType[]; readonly readonly: boolean };

export type Field = {
	readonly name: string;
	readonly type: IdlType;
	readonly required: boolean;
};

export type Definition =
	| { readonly kind: "interface" | "interface mixin" | "namespace" | "callback interface"; readonly name: string; readonly inherits: string | null; readonly partial: boolean; readonly members: readonly Member[]; readonly extAttrs: readonly ExtAttr[] }
	| { readonly kind: "dictionary"; readonly name: string; readonly inherits: string | null; readonly partial: boolean; readonly fields: readonly Field[] }
	| { readonly kind: "enum"; readonly name: string; readonly values: readonly string[] }
	| { readonly kind: "typedef"; readonly name: string; readonly type: IdlType }
	| { readonly kind: "callback"; readonly name: string; readonly type: IdlType; readonly arguments: readonly Argument[]; readonly extAttrs: readonly ExtAttr[] }
	| { readonly kind: "includes"; readonly target: string; readonly includes: string };

/** A node of webidl2's tree, read by key: its fields are its own and its classes' getters. */
type Node = { readonly get: (key: string) => unknown };

function node(value: unknown, where: string): Node {
	if (typeof value !== "object" || value === null || Array.isArray(value)) throw new Error(`${where}: expected an object`);
	return { get: (key) => Reflect.get(value, key) };
}

function text(value: unknown, where: string): string {
	if (typeof value !== "string") throw new Error(`${where}: expected a string`);
	return value;
}

/** `value` if it is text, `fallback` otherwise. */
function textOr(value: unknown, fallback: string): string {
	return typeof value === "string" ? value : fallback;
}

function optionalText(value: unknown, where: string): string | null {
	return value === null || value === undefined ? null : text(value, where);
}

function list(value: unknown, where: string): readonly unknown[] {
	if (value === undefined || value === null) return [];
	if (!Array.isArray(value)) throw new Error(`${where}: expected a list`);
	return value;
}

function flag(value: unknown): boolean {
	return value === true || (typeof value === "string" && value.length > 0);
}

function extAttrs(value: unknown, where: string): ExtAttr[] {
	return list(value, where).map((entry) => {
		const attribute = node(entry, where);
		const name = text(attribute.get("name"), `${where}: an extended attribute`);
		const rhs = attribute.get("rhs") === null || attribute.get("rhs") === undefined ? null : node(attribute.get("rhs"), `${where} [${name}]`);
		// `[Exposed=*]`: a wildcard, which has no value of its own.
		const values = rhs === null
			? []
			: rhs.get("type") === "*"
			? ["*"]
			: typeof rhs.get("value") === "string"
				? [text(rhs.get("value"), where)]
				: list(rhs.get("value"), `${where} [${name}]`).map((item) => text(node(item, where).get("value"), where));
		return { name, values };
	});
}

export function idlType(value: unknown, where: string): IdlType {
	const type = node(value, where);
	const inner = type.get("idlType");
	const parts = typeof inner === "string" ? [] : list(inner, where).map((part) => idlType(part, where));
	return {
		generic: textOr(type.get("generic"), ""),
		nullable: flag(type.get("nullable")),
		union: flag(type.get("union")),
		name: typeof inner === "string" ? inner : null,
		parts,
		extAttrs: extAttrs(type.get("extAttrs"), where),
	};
}

function argument(value: unknown, where: string): Argument {
	const entry = node(value, where);
	return {
		name: text(entry.get("name"), where),
		type: idlType(entry.get("idlType"), where),
		optional: flag(entry.get("optional")),
		variadic: flag(entry.get("variadic")),
	};
}

function member(value: unknown, owner: string): Member | null {
	const entry = node(value, owner);
	const kind = text(entry.get("type"), owner);
	const where = `${owner}.${textOr(entry.get("name"), kind)}`;
	switch (kind) {
		case "attribute":
			return { kind, name: text(entry.get("name"), where), type: idlType(entry.get("idlType"), where), readonly: flag(entry.get("readonly")), isStatic: entry.get("special") === "static", extAttrs: extAttrs(entry.get("extAttrs"), where) };
		case "operation":
			// `stringifier;` alone: an operation with neither a name nor a type of its own.
			if (entry.get("idlType") === null || entry.get("idlType") === undefined) return null;
			return {
				kind,
				name: textOr(entry.get("name"), ""),
				type: idlType(entry.get("idlType"), where),
				arguments: list(entry.get("arguments"), where).map((item) => argument(item, where)),
				isStatic: entry.get("special") === "static",
				special: textOr(entry.get("special"), ""),
				extAttrs: extAttrs(entry.get("extAttrs"), where),
			};
		case "constructor":
			return { kind, arguments: list(entry.get("arguments"), where).map((item) => argument(item, where)), extAttrs: extAttrs(entry.get("extAttrs"), where) };
		case "const": {
			const raw = node(entry.get("value"), where);
			return { kind, name: text(entry.get("name"), where), type: idlType(entry.get("idlType"), where), value: String(raw.get("value") ?? raw.get("type")) };
		}
		case "iterable":
		case "maplike":
		case "setlike":
			return { kind, types: list(entry.get("idlType"), where).map((part) => idlType(part, where)), readonly: flag(entry.get("readonly")) };
		case "async_iterable":
			return { kind: "async iterable", types: list(entry.get("idlType"), where).map((part) => idlType(part, where)), readonly: false };
		default:
			throw new Error(`${where}: a member of the kind \`${kind}\` is not read`);
	}
}

function field(value: unknown, owner: string): Field {
	const entry = node(value, owner);
	const where = `${owner}.${String(entry.get("name"))}`;
	return { name: text(entry.get("name"), where), type: idlType(entry.get("idlType"), where), required: flag(entry.get("required")) };
}

/** A definition of webidl2's tree, or `null` for what has no binding (a comment, an eof). */
export function definition(value: unknown, spec: string): Definition | null {
	const entry = node(value, spec);
	const kind = text(entry.get("type"), spec);
	const name = textOr(entry.get("name"), "");
	const where = `${spec}: ${name}`;
	switch (kind) {
		case "interface":
		case "interface mixin":
		case "namespace":
		case "callback interface":
			return {
				kind,
				name,
				inherits: optionalText(entry.get("inheritance"), where),
				partial: flag(entry.get("partial")),
				members: list(entry.get("members"), where).flatMap((item) => member(item, `${spec}: ${name}`) ?? []),
				extAttrs: extAttrs(entry.get("extAttrs"), where),
			};
		case "dictionary":
			return { kind, name, inherits: optionalText(entry.get("inheritance"), where), partial: flag(entry.get("partial")), fields: list(entry.get("members"), where).map((item) => field(item, name)) };
		case "enum":
			return { kind, name, values: list(entry.get("values"), where).map((item) => text(node(item, where).get("value"), where)) };
		case "typedef":
			return { kind, name, type: idlType(entry.get("idlType"), where) };
		case "callback":
			return {
				kind,
				name,
				type: idlType(entry.get("idlType"), where),
				arguments: list(entry.get("arguments"), where).map((item) => argument(item, where)),
				extAttrs: extAttrs(entry.get("extAttrs"), where),
			};
		case "includes":
			return { kind, target: text(entry.get("target"), where), includes: text(entry.get("includes"), where) };
		case "eof":
			return null;
		default:
			throw new Error(`${where}: a definition of the kind \`${kind}\` is not read`);
	}
}
