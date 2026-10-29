// A symbol graph as `swift-symbolgraph-extract` writes it, read into what the generator uses:
// each symbol's kind, identity, path, declaration and availability, and how symbols relate.
// Anything the generator reads is checked here, where the JSON is read.

/** A piece of a declaration as Swift prints it: a keyword, a name, a type, punctuation. */
export type Fragment = {
	readonly kind: string;
	readonly spelling: string;
	/** The symbol a type names: `s:SS` for `String`, `c:objc(cs)NSString`. */
	readonly precise: string | null;
};

export type Version = { readonly major: number; readonly minor: number };

/** What a symbol says of one platform, or of Swift itself (`*`, `Swift`). */
export type Availability = {
	readonly domain: string;
	readonly introduced: Version | null;
	readonly deprecated: boolean;
	readonly unavailable: boolean;
};

export type Parameter = {
	/** The name its function's body knows it by. */
	readonly name: string;
	readonly fragments: readonly Fragment[];
};

export type Symbol = {
	readonly kind: string;
	readonly precise: string;
	/** Its path from its module: `NSString`, `components(separatedBy:)`. */
	readonly path: readonly string[];
	readonly fragments: readonly Fragment[];
	/** A function's parameters and what it gives, as fragments. */
	readonly parameters: readonly Parameter[] | null;
	readonly returns: readonly Fragment[] | null;
	readonly availability: readonly Availability[];
	readonly access: string;
	/** The module of the type an extension declares it in. */
	readonly extended: string | null;
	/** Its generic parameters and constraints and those of what it is in, and those of the
	 * extension that declares it. */
	readonly generics: Generics;
};

/** A constraint of a generic declaration: `Content : View`, or `Value == Int`. */
export type Constraint = { readonly kind: string; readonly lhs: string; readonly rhs: string; readonly rhsPrecise: string | null };

/** A generic parameter, and how deep the declaration that declares it is: a type's are 0, and
 * its members' own 1. */
export type GenericParameter = { readonly name: string; readonly depth: number };

/** What a declaration is generic over: its parameters and those of what it is in, and what they
 * are held to. */
export type Generics = { readonly parameters: readonly GenericParameter[]; readonly constraints: readonly Constraint[] };

/** How two symbols relate, and what a conditional conformance holds its type's parameters to. */
export type Relationship = { readonly kind: string; readonly source: string; readonly target: string; readonly constraints: readonly Constraint[] };

export type Graph = {
	/** The module that declares what the graph has. */
	readonly module: string;
	readonly symbols: readonly Symbol[];
	readonly relationships: readonly Relationship[];
};

function record(value: unknown, what: string): Record<string, unknown> {
	if (typeof value !== "object" || value === null || Array.isArray(value)) throw new Error(`${what} is not an object`);
	return Object.fromEntries(Object.entries(value));
}

function list(value: unknown, what: string): unknown[] {
	if (!Array.isArray(value)) throw new Error(`${what} is not a list`);
	return value;
}

function text(value: unknown, what: string): string {
	if (typeof value !== "string") throw new Error(`${what} is not text`);
	return value;
}

function version(value: unknown, what: string): Version | null {
	if (value === undefined) return null;
	const fields = record(value, what);
	const major = fields.major;
	const minor = fields.minor ?? 0;
	if (typeof major !== "number" || typeof minor !== "number") throw new Error(`${what} is not a version`);
	return { major, minor };
}

function fragments(value: unknown, what: string): Fragment[] {
	return list(value, what).map((entry, index) => {
		const fields = record(entry, `${what}[${index}]`);
		const precise = fields.preciseIdentifier;
		return {
			kind: text(fields.kind, `${what}[${index}].kind`),
			spelling: text(fields.spelling, `${what}[${index}].spelling`),
			precise: typeof precise === "string" ? precise : null,
		};
	});
}

function availability(value: unknown, what: string): Availability[] {
	if (value === undefined) return [];
	return list(value, what).map((entry, index) => {
		const fields = record(entry, `${what}[${index}]`);
		return {
			domain: text(fields.domain, `${what}[${index}].domain`),
			introduced: version(fields.introduced, `${what}[${index}].introduced`),
			deprecated: fields.deprecated !== undefined || fields.isUnconditionallyDeprecated === true || fields.obsoleted !== undefined,
			unavailable: fields.isUnconditionallyUnavailable === true,
		};
	});
}

function constraints(value: unknown, what: string): Constraint[] {
	return list(value ?? [], what).map((entry, index) => {
		const constraint = record(entry, `${what}[${index}]`);
		const rhsPrecise = constraint.rhsPrecise;
		return {
			kind: text(constraint.kind, `${what}[${index}].kind`),
			lhs: text(constraint.lhs, `${what}[${index}].lhs`),
			rhs: text(constraint.rhs, `${what}[${index}].rhs`),
			rhsPrecise: typeof rhsPrecise === "string" ? rhsPrecise : null,
		};
	});
}

function symbol(value: unknown, what: string): Symbol {
	const fields = record(value, what);
	const identifier = record(fields.identifier, `${what}.identifier`);
	const precise = text(identifier.precise, `${what}.identifier.precise`);
	const signature = fields.functionSignature === undefined ? null : record(fields.functionSignature, `${precise}.functionSignature`);
	const parameters = signature === null ? null : list(signature.parameters ?? [], `${precise}.parameters`).map((entry, index) => {
		const parameter = record(entry, `${precise}.parameters[${index}]`);
		const name = text(parameter.internalName ?? parameter.name, `${precise}.parameters[${index}].name`);
		return { name, fragments: fragments(parameter.declarationFragments ?? [], `${precise}.parameters[${index}]`) };
	});
	const extension = fields.swiftExtension === undefined ? null : record(fields.swiftExtension, `${precise}.swiftExtension`);
	const generics = fields.swiftGenerics === undefined ? null : record(fields.swiftGenerics, `${precise}.swiftGenerics`);
	const extensionConstraints = extension?.constraints === undefined ? [] : list(extension.constraints, `${precise}.swiftExtension.constraints`);
	return {
		kind: text(record(fields.kind, `${precise}.kind`).identifier, `${precise}.kind.identifier`),
		precise,
		path: list(fields.pathComponents, `${precise}.pathComponents`).map((part, index) => text(part, `${precise}.pathComponents[${index}]`)),
		fragments: fragments(fields.declarationFragments ?? [], `${precise}.declarationFragments`),
		parameters,
		returns: signature?.returns === undefined ? null : fragments(signature.returns, `${precise}.returns`),
		availability: availability(fields.availability, `${precise}.availability`),
		access: text(fields.accessLevel, `${precise}.accessLevel`),
		extended: typeof extension?.extendedModule === "string" ? extension.extendedModule : null,
		generics: {
			parameters: generics === null ? [] : list(generics.parameters ?? [], `${precise}.swiftGenerics.parameters`).map((entry, index) => {
				const parameter = record(entry, `${precise}.swiftGenerics.parameters[${index}]`);
				const depth = parameter.depth;
				if (typeof depth !== "number") throw new Error(`${precise}.swiftGenerics.parameters[${index}].depth is not a number`);
				return { name: text(parameter.name, `${precise}.swiftGenerics.parameters[${index}].name`), depth };
			}),
			constraints: constraints([...(generics === null ? [] : list(generics.constraints ?? [], `${precise}.swiftGenerics.constraints`)), ...extensionConstraints], `${precise}.constraints`),
		},
	};
}

/** The graph in `json`, the text of a `.symbols.json` file named `file`. */
export function parseGraph(json: string, file: string): Graph {
	const fields = record(JSON.parse(json), file);
	const module = record(fields.module, `${file}.module`);
	return {
		module: text(module.name, `${file}.module.name`),
		symbols: list(fields.symbols, `${file}.symbols`).map((entry, index) => symbol(entry, `${file}.symbols[${index}]`)),
		relationships: list(fields.relationships, `${file}.relationships`).map((entry, index) => {
			const relation = record(entry, `${file}.relationships[${index}]`);
			return {
				kind: text(relation.kind, `${file}.relationships[${index}].kind`),
				source: text(relation.source, `${file}.relationships[${index}].source`),
				target: text(relation.target, `${file}.relationships[${index}].target`),
				constraints: constraints(relation.swiftConstraints, `${file}.relationships[${index}].swiftConstraints`),
			};
		}),
	};
}
