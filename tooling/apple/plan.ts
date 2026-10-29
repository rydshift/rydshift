// Which of the platform's types are bound, and as what: a class or a structure is a handle; an
// Objective-C enumeration or option set is its raw value; an enum of Swift's whose cases hold
// nothing is its cases; a structure of C's is its fields. What is not bound says why.
import { EXTRACTED, type Platform, PLATFORMS } from "./inputs.ts";
import { ALWAYS, type Availability, bare, type Declaration, isMainActor, type Model, NEVER, qualifiedIn } from "./model.ts";
import { mapType, type Bound, type Mapped, parseType } from "./types.ts";
import { newerThanBaseline } from "./tokens.ts";
import { typeName, memberName } from "../bindings/names.ts";
import { KNOWN } from "./known.ts";
import { type Builder, builderTypes, type Conformance, conformancesOf, type DirectRequirement, directOf, opaqueName } from "./direct.ts";

export type RustModule = "core_graphics" | "foundation" | "swiftui" | "appkit" | "uikit";

/** A module of `rydshift::apple`: what Swift's modules declare that it binds. */
export type ModuleConfig = {
	readonly name: RustModule;
	readonly title: string;
	/** The Swift modules whose types and members it binds. */
	readonly declares: readonly string[];
	/** The types of other modules it binds, by their names: what its modules stand on. */
	readonly adopts: Readonly<Record<string, readonly string[]>>;
};

export const RUST_MODULES: readonly ModuleConfig[] = [
	{
		name: "core_graphics",
		title: "CoreGraphics: its geometry, which CoreFoundation declares, and its own types.",
		declares: ["CoreGraphics"],
		adopts: { CoreFoundation: ["CGPoint", "CGSize", "CGRect", "CGVector", "CGAffineTransform"] },
	},
	{ name: "foundation", title: "Foundation, and `NSObject`, the class its classes descend from.", declares: ["Foundation"], adopts: { ObjectiveC: ["NSObject"] } },
	{ name: "swiftui", title: "SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.", declares: ["SwiftUICore", "SwiftUI"], adopts: {} },
	{ name: "appkit", title: "AppKit, the Mac's interface.", declares: ["AppKit"], adopts: {} },
	{ name: "uikit", title: "UIKit, the interface of iOS and Mac Catalyst.", declares: ["UIKit"], adopts: {} },
];

/** A record's field, and the bound type it holds, where it holds one. */
export type Field = { readonly swift: string; readonly rust: string; readonly type: Mapped; readonly holds: string | null };
export type Constant = { readonly precise: string; readonly swift: string; readonly rust: string; readonly availability: Availability };
export type Case = { readonly swift: string; readonly rust: string };
/** A type's generic parameter, by its name in both languages, and the protocol a trait stands for
 * that holds it, where one does. */
export type TypeParameter = { readonly name: string; readonly bound: string | null };

export type Kind =
	| { readonly kind: "class"; readonly mainActor: boolean; readonly superclass: string | null }
	/** A protocol of Objective-C's: `any` of it is a handle, and a trait stands for it, which a type
	 * of Rust's conforms to through an adapter, an object of the main actor's. */
	| { readonly kind: "protocol"; readonly mainActor: boolean }
	/** A protocol of Swift's that a type conforms to itself: a trait whose requirements are the
	 * protocol's, with an opaque type, `some` of it, which only Swift knows the type of. */
	| { readonly kind: "direct"; readonly mainActor: boolean; readonly requirements: readonly DirectRequirement[]; readonly builder: Builder | null }
	/** A structure, generic over `parameters`, and the traits of the protocols it conforms to. */
	| { readonly kind: "structure"; readonly parameters: readonly TypeParameter[]; readonly conformances: readonly Conformance[] }
	| { readonly kind: "raw"; readonly options: boolean; readonly constants: readonly Constant[]; readonly rawType: string }
	| { readonly kind: "cases"; readonly cases: readonly Case[] }
	| { readonly kind: "record"; readonly fields: readonly Field[] }
	/** Swift's own text as a value of Swift's, which converts to Rust's and back. */
	| { readonly kind: "text" };

export type BoundType = {
	readonly precise: string;
	readonly rust: string;
	readonly module: RustModule;
	/** Its path as Swift writes it, from its module: `Foundation.NSString.CompareOptions`. */
	readonly swift: string;
	/** Where it is: a type is bound only where the baseline has it. */
	readonly presence: Availability;
	readonly kind: Kind;
};

export type Skip = { readonly what: string; readonly reason: string };

/** The platforms whose builds a Rust module's bindings can be called in: those of the Swift
 * modules it binds, a build for another rejecting its framework where it is named. */
export function modulePlatforms(module: RustModule): readonly Platform[] {
	const config = RUST_MODULES.find((candidate) => candidate.name === module);
	const swift = config?.declares[0];
	return EXTRACTED.find((extracted) => extracted.module === swift)?.on ?? PLATFORMS;
}

/** The Rust module that binds what the Swift module `module` declares, or adopts `path`. */
export function rustModule(module: string, path: readonly string[]): RustModule | null {
	for (const config of RUST_MODULES) {
		if (config.declares.includes(module)) return config.name;
		const adopted = config.adopts[module];
		if (adopted !== undefined && path.length === 1 && path[0] !== undefined && adopted.includes(path[0])) return config.name;
	}
	return null;
}

/** The modules that are an implementation detail of another, which a client imports and names
 * what they declare by: SwiftUICore's types are SwiftUI's. */
const IMPLEMENTED_BY: Readonly<Record<string, string>> = { SwiftUICore: "SwiftUI" };

/** The module a client names what `module` declares by. */
export function clientModule(module: string): string {
	return IMPLEMENTED_BY[module] ?? module;
}

/** A declaration's path as Swift writes it. */
export function swiftPath(declaration: Declaration): string {
	return [clientModule(declaration.home), ...declaration.path].join(".");
}

const OPTION_SET = "s:s9OptionSetP";
const RAW_REPRESENTABLE = "s:SY";

/** Where a type is, where the baseline has it everywhere it is: `null` where it is newer. */
function presence(declaration: Declaration): Availability | null {
	if (PLATFORMS.some((platform) => newerThanBaseline(declaration.availability[platform], platform))) return null;
	const present = (platform: (typeof PLATFORMS)[number]) => (declaration.availability[platform].kind === "never" ? NEVER : ALWAYS);
	return { macos: present("macos"), ios: present("ios"), catalyst: present("catalyst") };
}

function members(model: Model, precise: string, kind: string): Declaration[] {
	return (model.members.get(precise) ?? [])
		.flatMap((member) => {
			const declaration = model.declarations.get(member);
			return declaration !== undefined && declaration.kind === kind ? [declaration] : [];
		})
		.sort((first, second) => first.order - second.order);
}

/** Whether a declaration is one a binding may name: public, current, and not Swift's own. */
export function isPublic(declaration: Declaration): boolean {
	return (declaration.access === "public" || declaration.access === "open") && !declaration.path.some((part) => part.startsWith("_"));
}

/** An Objective-C enumeration or option set, whose constants the probe reads. */
export type RawCandidate = {
	readonly precise: string;
	readonly swift: string;
	/** Where a program that reads its values runs: the Mac, or Mac Catalyst, which runs on it,
	 * where the Mac has not the type; `null` where neither has it. */
	readonly readOn: "macos" | "catalyst" | null;
	readonly options: boolean;
	readonly constants: readonly Constant[];
};

/** What the probe read on the Mac: each constant's raw value, and each type's raw type. */
export type RawRead = { readonly values: ReadonlyMap<string, bigint>; readonly rawTypes: ReadonlyMap<string, string> };

/** The Rust integer of each raw type Swift gives an Objective-C enumeration. */
const RAW_TYPES: ReadonlyMap<string, string> = new Map([
	["Swift.Int", "isize"],
	["Swift.UInt", "usize"],
	["Swift.Int8", "i8"],
	["Swift.Int16", "i16"],
	["Swift.Int32", "i32"],
	["Swift.Int64", "i64"],
	["Swift.UInt8", "u8"],
	["Swift.UInt16", "u16"],
	["Swift.UInt32", "u32"],
	["Swift.UInt64", "u64"],
]);

/** `declaration` as a raw value's type, where it is an Objective-C enumeration or option set:
 * why it is not one where it cannot be, and `null` where it is not one. */
function rawCandidate(model: Model, declaration: Declaration): RawCandidate | string | null {
	if (!bare(declaration.precise).startsWith("c:@E@")) return null;
	const readOn: RawCandidate["readOn"] = declaration.availability.macos.kind !== "never" ? "macos" : declaration.availability.catalyst.kind !== "never" ? "catalyst" : null;
	const base = { precise: declaration.precise, swift: swiftPath(declaration), readOn };
	if (declaration.kind === "swift.enum") {
		const cases = members(model, declaration.precise, "swift.enum.case").filter((member) => !member.deprecated);
		return { ...base, options: false, constants: cases.map(constantOf) };
	}
	if (declaration.kind !== "swift.struct") return null;
	if (!(model.conformances.get(declaration.precise)?.has(OPTION_SET) ?? false)) return "an enumeration Swift imports as a structure";
	const constants = members(model, declaration.precise, "swift.type.property").filter((member) => isPublic(member) && !member.deprecated && !member.generic);
	return { ...base, options: true, constants: constants.map(constantOf) };
}

/** Every type bound as its raw value, which the probe reads before the types are chosen. */
export function rawCandidates(model: Model): RawCandidate[] {
	return [...model.declarations.values()].flatMap((declaration) => {
		if (rustModule(declaration.module, declaration.path) === null || !isPublic(declaration)) return [];
		if (declaration.deprecated || declaration.generic || presence(declaration) === null) return [];
		const candidate = rawCandidate(model, declaration);
		return candidate === null || typeof candidate === "string" ? [] : [candidate];
	});
}

/** What `declaration`, a type, is bound as, before its fields are mapped. */
function kindOf(model: Model, declaration: Declaration, raw: RawRead): Kind | string {
	const candidate = rawCandidate(model, declaration);
	if (typeof candidate === "string") return candidate;
	if (candidate !== null) {
		if (candidate.readOn === null) return "a raw value neither the Mac nor Mac Catalyst has, where its values are read";
		const rawType = RAW_TYPES.get(raw.rawTypes.get(candidate.precise) ?? "");
		if (rawType === undefined) return `a raw value of \`${raw.rawTypes.get(candidate.precise) ?? "no type"}\``;
		return { kind: "raw", options: candidate.options, constants: candidate.constants.filter((constant) => raw.values.has(constant.precise)), rawType };
	}
	switch (declaration.kind) {
		case "swift.class":
			return { kind: "class", mainActor: isMainActor(model, declaration), superclass: model.superclasses.get(declaration.precise) ?? null };
		case "swift.protocol": {
			const direct = directOf(model, declaration);
			if (direct === null) return { kind: "protocol", mainActor: isMainActor(model, declaration) };
			if (typeof direct === "string") return direct;
			// The builder is read once the types its blocks give are chosen.
			return { kind: "direct", mainActor: isMainActor(model, declaration), requirements: direct.requirements, builder: null };
		}
		case "swift.enum": {
			const cases = members(model, declaration.precise, "swift.enum.case").filter((member) => !member.deprecated);
			if (cases.some((member) => member.fragments.some((fragment) => fragment.kind === "text" && fragment.spelling.includes("(")))) return "an enum whose cases hold values";
			// Every case is written where a value is converted, so each is wherever the enum is.
			if (cases.some((member) => PLATFORMS.some((platform) => newerThanBaseline(member.availability[platform], platform) || (member.availability[platform].kind === "never" && declaration.availability[platform].kind !== "never")))) {
				return "an enum with a case that is not wherever the enum is";
			}
			if (cases.length === 0) return "an enum with no cases";
			return { kind: "cases", cases: cases.map((member) => ({ swift: member.path.at(-1) ?? "", rust: typeName(member.path.at(-1) ?? "") })) };
		}
		case "swift.struct": {
			// A typed enumeration (`NSNotification.Name`) is a structure over its raw value, which
			// its constants and `init(rawValue:)` make; a typedef that is not one may be a borrow.
			if (bare(declaration.precise).startsWith("c:@T@") && !(model.conformances.get(declaration.precise)?.has(RAW_REPRESENTABLE) ?? false)) return "a typedef of C's that is no typed enumeration";
			const parameters = typeParameters(declaration);
			if (typeof parameters === "string") return parameters;
			return { kind: "structure", parameters, conformances: [] };
		}
		default:
			return `a ${declaration.kind}`;
	}
}

/** A structure's generic parameters, each held to nothing or to one protocol of Swift's, which
 * its trait stands for once it is chosen. */
function typeParameters(declaration: Declaration): TypeParameter[] | string {
	const parameters: TypeParameter[] = [];
	for (const parameter of declaration.generics.parameters) {
		const held = declaration.generics.constraints.filter((constraint) => constraint.lhs === parameter.name);
		const [bound] = held;
		if (held.length > 1 || (bound !== undefined && (bound.kind !== "conformance" || bound.rhsPrecise === null || !bound.rhsPrecise.startsWith("s:")))) {
			return `generic over \`${parameter.name}\`, held to ${held.map((constraint) => `\`${constraint.rhs}\``).join(" and ")}`;
		}
		parameters.push({ name: parameter.name, bound: bound?.rhsPrecise ?? null });
	}
	if (declaration.generics.constraints.some((constraint) => !parameters.some((parameter) => parameter.name === constraint.lhs))) return "generic, with a constraint of no parameter of its own";
	return parameters;
}

function constantOf(member: Declaration): Constant {
	const swift = member.path.at(-1) ?? "";
	return { precise: member.precise, swift, rust: constantName(swift), availability: member.availability };
}

/** A constant's name: `caseInsensitive` is `CASE_INSENSITIVE`. */
export function constantName(swift: string): string {
	return memberName(swift).replace(/_$/, "").toUpperCase();
}

/** The types bound, by identifier, and what is not with why. */
export function chooseTypes(model: Model, raw: RawRead): { types: Map<string, BoundType>; skipped: Skip[] } {
	const types = new Map<string, BoundType>();
	const skipped: Skip[] = [];
	const names = new Map<string, string>();
	for (const known of KNOWN) {
		types.set(known.precise, known);
		names.set(`${known.module}::${known.rust}`, known.swift);
	}
	for (const declaration of model.declarations.values()) {
		if (declaration.kind !== "swift.class" && declaration.kind !== "swift.struct" && declaration.kind !== "swift.enum" && declaration.kind !== "swift.protocol") continue;
		const module = rustModule(declaration.module, declaration.path);
		if (module === null || !isPublic(declaration)) continue;
		const what = swiftPath(declaration);
		const skip = (reason: string) => skipped.push({ what, reason });
		if (declaration.deprecated) {
			skip("deprecated");
			continue;
		}
		// A structure generic over views is bound with its parameters.
		if (declaration.generic && declaration.kind !== "swift.struct") {
			skip("generic");
			continue;
		}
		const present = presence(declaration);
		if (present === null) {
			skip("newer than the baseline, which a type is bound only where it is");
			continue;
		}
		if (PLATFORMS.every((platform) => present[platform].kind === "never")) continue;
		const kind = kindOf(model, declaration, raw);
		if (typeof kind === "string") {
			skip(kind);
			continue;
		}
		// A value is converted where it crosses, which names its type: it is wherever its module is.
		const modulePlatforms = EXTRACTED.find((extracted) => extracted.module === declaration.module)?.on ?? PLATFORMS;
		if (kind.kind !== "class" && kind.kind !== "structure" && kind.kind !== "protocol" && kind.kind !== "direct" && modulePlatforms.some((platform) => present[platform].kind === "never")) {
			skip("a value of a type not wherever its module is");
			continue;
		}
		const rust = declaration.path.map(typeName).join("");
		// A protocol is named twice: its trait, and the handle of `any` of it, or its opaque type.
		const named = kind.kind === "protocol" ? [rust, existentialName(rust)] : kind.kind === "direct" ? [rust, opaqueName(rust)] : [rust];
		const clash = named.flatMap((name) => names.get(`${module}::${name}`) ?? []).at(0);
		if (clash !== undefined) {
			skip(`named \`${rust}\` in Rust, as \`${clash}\` is`);
			continue;
		}
		for (const name of named) names.set(`${module}::${name}`, what);
		types.set(declaration.precise, { precise: declaration.precise, rust, module, swift: what, presence: present, kind });
	}
	recordFields(model, types, skipped);
	conformed(model, types, skipped);
	return { types, skipped };
}

/** What each protocol a trait stands for has of its parameters' and builder's types, which are
 * chosen with it: a structure generic over a protocol no trait stands for is no type a binding
 * names, a builder whose blocks give types not bound makes nothing of Rust's, and each structure
 * conforms to the protocols traits stand for that the graphs say it does. */
function conformed(model: Model, types: Map<string, BoundType>, skipped: Skip[]): void {
	for (const type of types.values()) {
		if (type.kind.kind !== "structure") continue;
		const unbound = type.kind.parameters.find((parameter) => parameter.bound !== null && types.get(parameter.bound)?.kind.kind !== "direct");
		if (unbound === undefined) continue;
		types.delete(type.precise);
		skipped.push({ what: type.swift, reason: `generic over \`${unbound.name}\`, held to a protocol no trait stands for` });
	}
	for (const type of types.values()) {
		if (type.kind.kind !== "direct") continue;
		const declaration = model.declarations.get(type.precise);
		const named = declaration === undefined ? null : directOf(model, declaration);
		const made = named === null || typeof named === "string" || named.builder === null ? null : builderTypes(model, named.builder, types);
		types.set(type.precise, { ...type, kind: { ...type.kind, builder: made } });
	}
	for (const type of types.values()) {
		if (type.kind.kind !== "structure") continue;
		types.set(type.precise, { ...type, kind: { ...type.kind, conformances: conformancesOf(model, type, types, skipped) } });
	}
}

/** The handle of `any` of the protocol whose trait is `rust`. */
export function existentialName(rust: string): string {
	return `Any${rust}`;
}

/** The handle or value a binding names for `precise`, a bound type: of a protocol, `any` of it. */
export function boundOf(types: ReadonlyMap<string, BoundType>, precise: string): Bound | null {
	const type = types.get(precise);
	if (type === undefined) return null;
	if (type.kind.kind === "protocol") return { rust: existentialName(type.rust), swift: `any ${type.swift}`, handle: true, class: true, opaque: false, parameters: 0 };
	if (type.kind.kind === "direct") return { rust: opaqueName(type.rust), swift: `some ${type.swift}`, handle: false, class: false, opaque: true, parameters: 0 };
	const parameters = type.kind.kind === "structure" ? type.kind.parameters.length : 0;
	return { rust: type.rust, swift: type.swift, handle: type.kind.kind === "class" || type.kind.kind === "structure", class: type.kind.kind === "class", opaque: false, parameters };
}

/** A structure of C's is a record where each of its fields crosses as a value, and otherwise a
 * handle. Records hold records, so each is mapped once those it holds are. */
function recordFields(model: Model, types: Map<string, BoundType>, skipped: Skip[]): void {
	const pending = [...types.values()].filter((type) => type.kind.kind === "structure" && (bare(type.precise).startsWith("c:@S@") || bare(type.precise).startsWith("c:@SA@")));
	for (const type of pending) {
		const fields: Field[] = [];
		let reason: string | null = null;
		for (const field of members(model, type.precise, "swift.property").filter((member) => member.precise.includes("@FI@"))) {
			const name = field.path.at(-1) ?? "";
			const typed = propertyFragments(field.fragments);
			let holds: string | null = null;
			const mapped = typed === null ? { skipped: "no type" } : mapType(parseType(typed), "output", (named) => {
				const precise = qualifiedIn(model, field.module, named);
				const bound = types.get(precise);
				if (bound === undefined || !(bound.kind.kind === "record" || bound.kind.kind === "raw" || bound.kind.kind === "cases" || pending.includes(bound))) return null;
				holds = precise;
				return boundOf(types, precise);
			});
			if ("skipped" in mapped) {
				reason = `its field \`${name}\` is ${mapped.skipped}`;
				break;
			}
			fields.push({ swift: name, rust: memberName(name), type: mapped, holds });
		}
		if (reason !== null || fields.length === 0) {
			skipped.push({ what: type.swift, reason: `a handle, not a record: ${reason ?? "it has no fields"}` });
			continue;
		}
		types.set(type.precise, { ...type, kind: { kind: "record", fields } });
	}
	// A record that holds one that turned out a handle is a handle itself.
	for (let changed = true; changed;) {
		changed = false;
		for (const type of types.values()) {
			if (type.kind.kind !== "record") continue;
			const held = type.kind.fields.find((field) => field.holds !== null && types.get(field.holds)?.kind.kind === "structure");
			if (held === undefined) continue;
			types.set(type.precise, { ...type, kind: { kind: "structure", parameters: [], conformances: [] } });
			skipped.push({ what: type.swift, reason: `a handle, not a record: its field \`${held.swift}\` is a handle` });
			changed = true;
		}
	}
}

/** What a property's declaration spells its type with: what follows its name's colon, to the
 * accessors' brace. */
export function propertyFragments(fragments: Declaration["fragments"]): Declaration["fragments"] | null {
	const name = fragments.findIndex((fragment) => fragment.kind === "identifier");
	if (name === -1) return null;
	const after = fragments.slice(name + 1);
	const colon = after.findIndex((fragment) => fragment.kind === "text" && fragment.spelling.includes(":"));
	if (colon === -1) return null;
	const typed: Declaration["fragments"][number][] = [];
	const first = after[colon]?.spelling.split(":").slice(1).join(":") ?? "";
	typed.push({ kind: "text", spelling: first, precise: null });
	for (const fragment of after.slice(colon + 1)) {
		if (fragment.kind === "text" && fragment.spelling.includes("{")) {
			typed.push({ kind: "text", spelling: fragment.spelling.split("{")[0] ?? "", precise: null });
			break;
		}
		if (fragment.kind === "text" && fragment.spelling.includes("=")) {
			typed.push({ kind: "text", spelling: fragment.spelling.split("=")[0] ?? "", precise: null });
			break;
		}
		typed.push(fragment);
	}
	return typed;
}
