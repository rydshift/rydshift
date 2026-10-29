// The protocols of Swift's that a type conforms to itself, as SwiftUI's `View` is: each a trait
// whose requirements are the protocol's properties, each giving a type of its own that conforms to
// the protocol its associated type names, and whose builder, where the blocks it builds are named
// types, makes them of Rust's tuples and `()`. What a type of the platform's conforms to of them
// is its trait's impl.
import type { Fragment } from "./graph.ts";
import { conditionKey, type Declaration, isMainActor, type Model } from "./model.ts";
import type { BoundType, Skip } from "./plan.ts";
import { memberName } from "../bindings/names.ts";

/** A requirement of a protocol a type conforms to itself: a property that gives a value of a type
 * of the conformer's own, which conforms to `gives`, or `init()`, which makes the conformer. */
export type DirectRequirement =
	| { readonly access: "property"; readonly swift: string; readonly rust: string; readonly gives: string; readonly mainActor: boolean }
	| { readonly access: "initializer"; readonly swift: string; readonly rust: string; readonly mainActor: boolean };

/** A protocol's builder, and what it makes of Rust's tuples and `()`: the types its blocks give. */
export type Builder = { readonly precise: string; readonly tuple: string; readonly empty: string };

/** The protocols every type conforms to that a trait need not stand for. */
const MARKERS = new Set(["s:s8SendableP", "s:s16SendableMetatypeP", "s:s8CopyableP", "s:s9EscapableP"]);

const MAIN_ACTOR = "s:ScM";

/** The text of `fragments`, as Swift prints it. */
function printed(fragments: readonly Fragment[]): string {
	return fragments.map((fragment) => fragment.spelling).join("");
}

/** What `declaration`, a requirement `associatedtype Body : View`, holds its type to: the one
 * protocol it names, and nothing else. */
function associatedBound(declaration: Declaration): string | null {
	const named = declaration.fragments.filter((fragment) => fragment.kind === "typeIdentifier");
	if (named.length !== 1 || named[0]?.precise == null) return null;
	return /^associatedtype \w+ : \w+$/.test(printed(declaration.fragments)) ? named[0].precise : null;
}

/** The associated type `declaration`, a requirement `var body: Self.Body { get }`, gives, and the
 * builder its attribute names, where it is one. */
function property(declaration: Declaration): { associated: string; builder: string | null } | null {
	const text = printed(declaration.fragments.filter((fragment) => fragment.kind !== "attribute"));
	if (!/^ *(?:nonisolated )?var \w+: Self\.\w+ \{ get \}$/.test(text)) return null;
	const associated = declaration.fragments.findLast((fragment) => fragment.kind === "typeIdentifier")?.precise;
	if (associated == null) return null;
	const builders = declaration.fragments.flatMap((fragment, index) => {
		if (fragment.kind !== "attribute" || fragment.precise === null || fragment.precise === MAIN_ACTOR) return [];
		// A builder generic over what it builds makes no block a binding names.
		return declaration.fragments[index + 1]?.spelling.startsWith("<") === true ? ["generic"] : [fragment.precise];
	});
	return { associated, builder: builders[0] ?? null };
}

/** What `declaration`, a protocol of Swift's, is bound as: a trait a type conforms to itself, with
 * the builder its requirements' attribute names; why it is not one where it cannot be, and `null`
 * where it is no protocol of Swift's. */
export function directOf(model: Model, declaration: Declaration, seen: ReadonlySet<string> = new Set()): { requirements: DirectRequirement[]; builder: string | null } | string | null {
	if (declaration.kind !== "swift.protocol" || !declaration.precise.startsWith("s:")) return null;
	const inherited = [...(model.conformances.get(declaration.precise) ?? [])].find((precise) => !MARKERS.has(precise));
	if (inherited !== undefined) return `a protocol of Swift's that inherits \`${model.declarations.get(inherited)?.path.join(".") ?? inherited}\``;
	const bounds = new Map<string, string>();
	const properties: { declaration: Declaration; associated: string; builder: string | null }[] = [];
	const initializers: DirectRequirement[] = [];
	for (const member of model.members.get(declaration.precise) ?? []) {
		const requirement = model.declarations.get(member);
		if (requirement === undefined || !model.requirements.has(member)) continue;
		const title = requirement.path.at(-1) ?? "";
		if (requirement.kind === "swift.associatedtype") {
			const bound = associatedBound(requirement);
			if (bound === null) return `a protocol of Swift's whose associated type \`${title}\` is not held to one protocol alone`;
			bounds.set(requirement.precise, bound);
			continue;
		}
		// What makes a conformer of nothing, as the platform makes an app as it launches.
		if (requirement.kind === "swift.init" && title === "init()" && !requirement.generic) {
			initializers.push({ access: "initializer", swift: title, rust: "new", mainActor: isMainActor(model, requirement) });
			continue;
		}
		const read = requirement.kind === "swift.property" ? property(requirement) : null;
		if (read === null) return `a protocol of Swift's with the requirement \`${title}\`, which is no property of an associated type a conformer reads`;
		if (read.builder === "generic") return `a protocol of Swift's whose builder of \`${title}\` is generic`;
		properties.push({ declaration: requirement, ...read });
	}
	if (properties.length === 0) return "a protocol of Swift's with no property of an associated type";
	const given = new Set(properties.map((read) => read.associated));
	if (given.size !== properties.length || given.size !== bounds.size || [...given].some((associated) => !bounds.has(associated))) {
		return "a protocol of Swift's whose associated types are not each the type of one property";
	}
	const requirements: DirectRequirement[] = [];
	for (const read of properties) {
		const gives = bounds.get(read.associated) ?? "";
		if (gives !== declaration.precise && !seen.has(gives)) {
			const protocol = model.declarations.get(gives);
			const nested = protocol === undefined ? null : directOf(model, protocol, new Set([...seen, declaration.precise]));
			if (nested === null || typeof nested === "string") return `a protocol of Swift's whose \`${read.declaration.path.at(-1)}\` gives a type of \`${protocol?.path.join(".") ?? gives}\`, which no trait stands for`;
		}
		const swift = read.declaration.path.at(-1) ?? "";
		requirements.push({ access: "property", swift, rust: memberName(swift), gives, mainActor: isMainActor(model, read.declaration) });
	}
	requirements.push(...initializers);
	const builders = new Set(properties.map((read) => read.builder));
	return { requirements, builder: builders.size === 1 ? ([...builders][0] ?? null) : null };
}

/** The types the builder `precise` makes of an empty block and of a block of several, where both
 * are bound: `buildBlock()` and the `buildBlock(_:)` that takes each of a pack. */
export function builderTypes(model: Model, precise: string, types: ReadonlyMap<string, BoundType>): Builder | null {
	let empty: string | null = null;
	let tuple: string | null = null;
	for (const member of model.members.get(precise) ?? []) {
		const block = model.declarations.get(member);
		if (block === undefined || block.kind !== "swift.type.method") continue;
		const gives = block.returns?.find((fragment) => fragment.kind === "typeIdentifier")?.precise ?? null;
		if (block.path.at(-1) === "buildBlock()") empty = gives;
		// The block of several takes each of a pack, which the graphs spell in text or as a keyword.
		if (block.path.at(-1) === "buildBlock(_:)" && /\beach\b/.test(printed(block.fragments))) tuple = gives;
	}
	const emptyType = empty === null ? undefined : types.get(empty);
	const tupleType = tuple === null ? undefined : types.get(tuple);
	if (emptyType?.kind.kind !== "structure" || emptyType.kind.parameters.length !== 0) return null;
	if (tupleType?.kind.kind !== "structure" || tupleType.kind.parameters.length !== 1) return null;
	return { precise, tuple: tupleType.precise, empty: emptyType.precise };
}

/** The opaque type of a protocol's trait: `some View`, which only Swift knows the type of. */
export function opaqueName(rust: string): string {
	return `Some${rust}`;
}

/** The trait impl of a type of the platform's: the protocol it conforms to, and what each of its
 * parameters is held to there, by the protocols' traits. */
export type Conformance = { readonly protocol: string; readonly bounds: ReadonlyMap<string, readonly string[]> };

/** What `type`, a structure, conforms to of the protocols traits stand for: what the graphs say
 * it does, where each condition holds one of its parameters to one of them. */
export function conformancesOf(model: Model, type: BoundType, types: ReadonlyMap<string, BoundType>, skipped: Skip[]): Conformance[] {
	if (type.kind.kind !== "structure") return [];
	const parameters = type.kind.parameters;
	const conformances: Conformance[] = [];
	for (const protocol of [...(model.conformances.get(type.precise) ?? [])].sort()) {
		const direct = types.get(protocol);
		if (direct?.kind.kind !== "direct") continue;
		const bounds = new Map(parameters.map((parameter) => [parameter.name, parameter.bound === null ? [] : [parameter.bound]]));
		const conditions = model.conditions.get(conditionKey(type.precise, protocol)) ?? [];
		const unmet = conditions.find((condition) => condition.kind !== "conformance" || !bounds.has(condition.lhs) || condition.rhsPrecise === null || types.get(condition.rhsPrecise)?.kind.kind !== "direct");
		if (unmet !== undefined) {
			skipped.push({ what: `${type.swift}: ${direct.swift}`, reason: `a conformance where \`${unmet.lhs}\` is held to \`${unmet.rhs}\`, which no trait stands for` });
			continue;
		}
		for (const condition of conditions) {
			const held = bounds.get(condition.lhs) ?? [];
			if (condition.rhsPrecise !== null && !held.includes(condition.rhsPrecise)) bounds.set(condition.lhs, [...held, condition.rhsPrecise]);
		}
		conformances.push({ protocol, bounds });
	}
	return conformances;
}
