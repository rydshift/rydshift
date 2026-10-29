// What a declaration's types are read in, `Self` and the generic parameters of the declaration
// and of what it is in, and what a binding of a member of a generic type takes and gives of its
// parameters: their values, content a builder makes of one, and the conformer itself.
import type { Fragment } from "./graph.ts";
import { type Declaration, genericsIn, type Model } from "./model.ts";
import type { BoundType } from "./plan.ts";
import { type Mapped, parseType, type SwiftType } from "./types.ts";

/** What a type is read in: the type it is in, which `Self` names, and the generic parameters of
 * the declaration and of what it is in. */
export type Scope = { readonly owner: string | null; readonly parameters: ReadonlySet<string> };

/** The scope of `declaration`, a member of `owner`, or of nothing where it is `null`. */
export function scopeOf(model: Model, declaration: Declaration, owner: string | null): Scope {
	return { owner, parameters: new Set(genericsIn(model, declaration).parameters.map((parameter) => parameter.name)) };
}

/** `type` with `Self` as the type it is in, each generic parameter as one, and each type alias as
 * what it names. */
export function resolved(model: Model, type: SwiftType, scope: Scope, depth = 0): SwiftType {
	switch (type.kind) {
		case "optional":
			return { kind: "optional", inner: resolved(model, type.inner, scope, depth) };
		case "array":
			return { kind: "array", element: resolved(model, type.element, scope, depth) };
		case "tuple":
			return { kind: "tuple", parts: type.parts.map((part) => resolved(model, part, scope, depth)) };
		case "function":
			return { ...type, params: type.params.map((param) => resolved(model, param, scope, depth)), output: resolved(model, type.output, scope, depth) };
		case "opaque":
			return { kind: "opaque", protocol: resolved(model, type.protocol, scope, depth) };
		case "unsupported":
		case "any":
		case "parameter":
			return type;
		case "named": {
			if (type.spelling === "Self" && scope.owner !== null) return { ...type, precise: scope.owner };
			if (type.precise === null && scope.parameters.has(type.spelling)) return { kind: "parameter", name: type.spelling };
			if (type.precise === "s:s4Voida") return { kind: "tuple", parts: [] };
			const alias = type.precise === null ? undefined : model.declarations.get(type.precise);
			if (alias === undefined || alias.kind !== "swift.typealias" || depth > 8 || alias.generic) {
				return { ...type, arguments: type.arguments.map((argument) => resolved(model, argument, scope, depth)) };
			}
			const equals = alias.fragments.findIndex((fragment) => fragment.kind === "text" && fragment.spelling.includes("="));
			if (equals === -1) return type;
			const after = alias.fragments[equals]?.spelling.split("=").slice(1).join("=") ?? "";
			return resolved(model, parseType([{ kind: "text", spelling: after, precise: null }, ...alias.fragments.slice(equals + 1)]), scope, depth + 1);
		}
	}
}

/** Whether `declaration`, a member of `type`, meets a requirement of a protocol a trait stands
 * for that the type conforms to. */
export function meetsRequirement(types: ReadonlyMap<string, BoundType>, type: BoundType, declaration: Declaration): boolean {
	if (type.kind.kind !== "structure") return false;
	const title = declaration.path.at(-1);
	return type.kind.conformances.some((conformance) => {
		const protocol = types.get(conformance.protocol);
		return protocol?.kind.kind === "direct" && protocol.kind.requirements.some((requirement) => requirement.swift === title);
	});
}

/** `type`, a bound type, as a type of its generic parameters: `VStack<Content>`. */
export function generic(type: BoundType): Mapped {
	if (type.kind.kind !== "structure" || type.kind.parameters.length === 0) return { rust: type.rust, swift: type.swift };
	const names = type.kind.parameters.map((parameter) => parameter.name).join(", ");
	return { rust: `${type.rust}<${names}>`, swift: `${type.swift}<${names}>` };
}

/** Whether `type` names the type `precise`, in it or in its arguments. */
export function names(type: SwiftType, precise: string): boolean {
	switch (type.kind) {
		case "named":
			return type.precise === precise || type.arguments.some((argument) => names(argument, precise));
		case "optional":
			return names(type.inner, precise);
		case "array":
			return names(type.element, precise);
		case "tuple":
			return type.parts.some((part) => names(part, precise));
		case "function":
			return type.params.some((param) => names(param, precise)) || names(type.output, precise);
		case "opaque":
			return names(type.protocol, precise);
		case "parameter":
		case "any":
		case "unsupported":
			return false;
	}
}

/** The generic parameters `type` names. */
export function parametersIn(type: SwiftType): string[] {
	switch (type.kind) {
		case "parameter":
			return [type.name];
		case "optional":
			return parametersIn(type.inner);
		case "array":
			return parametersIn(type.element);
		case "tuple":
			return type.parts.flatMap(parametersIn);
		case "function":
			return [...type.params.flatMap(parametersIn), ...parametersIn(type.output)];
		case "named":
			return type.arguments.flatMap(parametersIn);
		case "opaque":
		case "any":
		case "unsupported":
			return [];
	}
}

/** The protocol a trait stands for that `declaration`, or what it is in, holds its generic
 * parameter `name` to, where one does. */
export function heldBy(model: Model, types: ReadonlyMap<string, BoundType>, declaration: Declaration, name: string): BoundType | null {
	for (const constraint of genericsIn(model, declaration).constraints) {
		if (constraint.lhs !== name || constraint.kind !== "conformance" || constraint.rhsPrecise === null) continue;
		const protocol = types.get(constraint.rhsPrecise);
		if (protocol?.kind.kind === "direct") return protocol;
	}
	return null;
}

/** The generic parameter whose value a parameter is, where it is content a builder makes: a
 * closure of nothing, written with the attribute of the builder of the protocol that holds what it
 * gives (`@ViewBuilder content: () -> Content`). */
export function builtContent(model: Model, types: ReadonlyMap<string, BoundType>, declaration: Declaration, fragments: readonly Fragment[], read: SwiftType): string | null {
	if (read.kind !== "function" || read.params.length !== 0 || read.output.kind !== "parameter") return null;
	const protocol = heldBy(model, types, declaration, read.output.name);
	if (protocol?.kind.kind !== "direct" || protocol.kind.builder === null) return null;
	const builder = protocol.kind.builder.precise;
	return fragments.some((fragment) => fragment.kind === "attribute" && fragment.precise === builder) ? read.output.name : null;
}
