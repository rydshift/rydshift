// The platforms' graphs as one model: each symbol once, with since when each platform has it.
// An Objective-C symbol's graph says only its own platform's availability, so a platform has a
// symbol where its own graph has it, since what that graph says; Mac Catalyst has what iOS has
// where it says nothing of its own.
import type { Availability as Said, Constraint, Fragment, Generics, Graph, Parameter, Symbol, Version } from "./graph.ts";
import { PLATFORMS, type Platform } from "./inputs.ts";

export type Since = { readonly kind: "always" } | { readonly kind: "version"; readonly version: Version } | { readonly kind: "never" };
export type Availability = Readonly<Record<Platform, Since>>;

export const ALWAYS: Since = { kind: "always" };
export const NEVER: Since = { kind: "never" };

export type Declaration = {
	readonly precise: string;
	readonly kind: string;
	/** The module whose graph declares it: an extension's, for what an extension adds. */
	readonly module: string;
	/** The module its path starts in: the extended type's, for what an extension adds. */
	readonly home: string;
	readonly path: readonly string[];
	readonly fragments: readonly Fragment[];
	readonly parameters: readonly Parameter[] | null;
	readonly returns: readonly Fragment[] | null;
	readonly availability: Availability;
	/** Whether any platform deprecates it, or Swift renamed it. */
	readonly deprecated: boolean;
	/** Whether it is generic beyond what it is a member of: a parameter or a constraint of its own. */
	readonly generic: boolean;
	/** Its generic parameters and constraints, with those of what it is in. */
	readonly generics: Generics;
	readonly access: string;
	/** Where the graphs first list it: a structure's fields are listed as it declares them. */
	readonly order: number;
};

export type Model = {
	readonly declarations: ReadonlyMap<string, Declaration>;
	/** What each symbol is a member of: a protocol, for its requirements. */
	readonly parents: ReadonlyMap<string, string>;
	/** Each type's members, in the order the graphs list them. */
	readonly members: ReadonlyMap<string, readonly string[]>;
	/** Each class's superclass. */
	readonly superclasses: ReadonlyMap<string, string>;
	/** What each type conforms to. */
	readonly conformances: ReadonlyMap<string, ReadonlySet<string>>;
	/** What a type's conformance holds its parameters to, by `conditionKey`, where it does. */
	readonly conditions: ReadonlyMap<string, readonly Constraint[]>;
	/** The requirements of protocols, which a conforming type has: not what an extension adds. */
	readonly requirements: ReadonlySet<string>;
	/** The requirements a conforming type may leave out: Objective-C's `@optional`. */
	readonly optional: ReadonlySet<string>;
};

/** The domains a platform's availability is said in, its own first. */
const DOMAINS: Readonly<Record<Platform, readonly string[]>> = {
	macos: ["macOS"],
	ios: ["iOS"],
	catalyst: ["macCatalyst", "iOS"],
};

/** The domains whose deprecation leaves a symbol out: the platforms', and Swift's renames. */
const DEPRECATING = new Set(["macOS", "iOS", "macCatalyst", "*", "Swift"]);

/** Since when `platform` has `symbol`, which its graph for the platform has. */
export function sinceOn(symbol: Symbol, platform: Platform): Since {
	if (symbol.availability.some((said) => said.domain === "*" && said.unavailable)) return NEVER;
	const said: Said[] = DOMAINS[platform].flatMap((domain) => symbol.availability.filter((entry) => entry.domain === domain));
	if (said.some((entry) => entry.unavailable)) return NEVER;
	const introduced = said.find((entry) => entry.introduced !== null)?.introduced;
	return introduced === undefined || introduced === null ? ALWAYS : { kind: "version", version: introduced };
}

function deprecated(symbol: Symbol): boolean {
	return symbol.availability.some((said) => DEPRECATING.has(said.domain) && said.deprecated);
}

/** The model of `graphs`, each platform's. */
/** The frameworks of one platform's: AppKit, and UIKit, which declare some Objective-C classes
 * alike (`NSLayoutConstraint`), each its own type under one identifier. What their graphs declare is
 * identified within the framework. */
export const PLATFORM_MODULES: ReadonlySet<string> = new Set(["AppKit", "UIKit"]);

/** The identifier the graphs give `precise`, an identifier of the model: without the framework
 * it is identified within. */
export function bare(precise: string): string {
	const framework = [...PLATFORM_MODULES].find((module) => precise.startsWith(`${module}:`));
	return framework === undefined ? precise : precise.slice(framework.length + 1);
}

/** The identifier `precise` has in the model, named in a graph of `module`'s: the framework's own
 * where it declares one of that identifier. */
export function qualifiedIn(model: Model, module: string, precise: string): string {
	const own = `${module}:${precise}`;
	return PLATFORM_MODULES.has(module) && model.declarations.has(own) ? own : precise;
}

export function buildModel(graphs: ReadonlyMap<Platform, readonly Graph[]>): Model {
	const seen = new Map<string, { symbol: Symbol; graph: Graph; on: Map<Platform, Symbol> }>();
	// What each platform's framework declares, which its graphs' relationships name as its own.
	const declared = new Map<string, Set<string>>();
	for (const platform of PLATFORMS) {
		for (const graph of graphs.get(platform) ?? []) {
			if (!PLATFORM_MODULES.has(graph.module)) continue;
			const own = declared.get(graph.module) ?? new Set<string>();
			for (const symbol of graph.symbols) own.add(symbol.precise);
			declared.set(graph.module, own);
		}
	}
	const qualified = (graph: Graph, precise: string) => (declared.get(graph.module)?.has(precise) === true ? `${graph.module}:${precise}` : precise);
	const parents = new Map<string, string>();
	const members = new Map<string, string[]>();
	const superclasses = new Map<string, string>();
	const conformances = new Map<string, Set<string>>();
	const conditions = new Map<string, readonly Constraint[]>();
	const requirements = new Set<string>();
	const optional = new Set<string>();
	for (const platform of PLATFORMS) {
		for (const graph of graphs.get(platform) ?? []) {
			for (const symbol of graph.symbols) {
				const id = qualified(graph, symbol.precise);
				const entry = seen.get(id);
				if (entry === undefined) seen.set(id, { symbol, graph, on: new Map([[platform, symbol]]) });
				else if (!entry.on.has(platform)) entry.on.set(platform, symbol);
			}
			for (const named of graph.relationships) {
				const relation = { kind: named.kind, source: qualified(graph, named.source), target: qualified(graph, named.target) };
				switch (relation.kind) {
					// A protocol's requirements are its members, as a type's are.
					case "memberOf":
					case "requirementOf":
					case "optionalRequirementOf":
						if (relation.kind !== "memberOf") requirements.add(relation.source);
						if (relation.kind === "optionalRequirementOf") optional.add(relation.source);
						if (!parents.has(relation.source)) {
							parents.set(relation.source, relation.target);
							members.set(relation.target, [...(members.get(relation.target) ?? []), relation.source]);
						}
						break;
					case "inheritsFrom":
						superclasses.set(relation.source, relation.target);
						break;
					case "conformsTo":
						conformances.set(relation.source, new Set([...(conformances.get(relation.source) ?? []), relation.target]));
						if (named.constraints.length > 0) conditions.set(conditionKey(relation.source, relation.target), named.constraints);
						break;
				}
			}
		}
	}
	const declarations = new Map<string, Declaration>();
	for (const [precise, { symbol, graph, on }] of seen) {
		const availability = Object.fromEntries(PLATFORMS.map((platform) => {
			const there = on.get(platform);
			return [platform, there === undefined ? NEVER : sinceOn(there, platform)];
		}));
		declarations.set(precise, {
			precise,
			kind: symbol.kind,
			module: graph.module,
			home: symbol.extended ?? graph.module,
			path: symbol.path,
			fragments: symbol.fragments,
			parameters: symbol.parameters,
			returns: symbol.returns,
			availability: { macos: availability.macos ?? NEVER, ios: availability.ios ?? NEVER, catalyst: availability.catalyst ?? NEVER },
			deprecated: [...on.values()].some(deprecated),
			generic: ownGenerics(symbol.generics, seen.get(parents.get(precise) ?? "")?.symbol.generics ?? null),
			generics: symbol.generics,
			access: symbol.access,
			order: declarations.size,
		});
	}
	return { declarations, parents, members, superclasses, conformances, conditions, requirements, optional };
}

/** The key of the conformance of `type` to `protocol` in a model's conditions. */
export function conditionKey(type: string, protocol: string): string {
	return `${type} ${protocol}`;
}

/** Whether `generics`, a declaration's, has a parameter or a constraint that `parent`'s, those of
 * what it is a member of, have not. */
function ownGenerics(generics: Generics, parent: Generics | null): boolean {
	const parameters = new Set(parent?.parameters.map((parameter) => parameter.name) ?? []);
	const constraint = (said: Generics["constraints"][number]) => `${said.kind} ${said.lhs} ${said.rhs}`;
	const constraints = new Set(parent?.constraints.map(constraint) ?? []);
	return generics.parameters.some((parameter) => !parameters.has(parameter.name)) || generics.constraints.some((said) => !constraints.has(constraint(said)));
}

/** The identifier of Swift's `MainActor`, which an isolated declaration's attribute names. */
const MAIN_ACTOR = "s:ScM";

/** The generics `declaration` is read in: its own, with those of what it is a member of, which a
 * member whose graph says nothing of them is in too. */
export function genericsIn(model: Model, declaration: Declaration): Generics {
	const parent = model.parents.get(declaration.precise);
	const owner = parent === undefined ? undefined : model.declarations.get(parent);
	if (owner === undefined) return declaration.generics;
	const outer = genericsIn(model, owner);
	const names = new Set(declaration.generics.parameters.map((parameter) => parameter.name));
	const said = new Set(declaration.generics.constraints.map((constraint) => `${constraint.kind} ${constraint.lhs} ${constraint.rhs}`));
	return {
		parameters: [...outer.parameters.filter((parameter) => !names.has(parameter.name)), ...declaration.generics.parameters],
		constraints: [...outer.constraints.filter((constraint) => !said.has(`${constraint.kind} ${constraint.lhs} ${constraint.rhs}`)), ...declaration.generics.constraints],
	};
}

/** Whether a declaration's fragments say it is `nonisolated`, which the graphs write as a keyword
 * of some declarations and an attribute of others. */
export function isNonisolated(fragments: readonly Fragment[]): boolean {
	return fragments.some((fragment) => (fragment.kind === "keyword" || fragment.kind === "attribute") && fragment.spelling === "nonisolated");
}

/** Whether `declaration` is the main actor's, as its own fragments say, or its type's is. */
export function isMainActor(model: Model, declaration: Declaration): boolean {
	if (isNonisolated(declaration.fragments)) return false;
	if (declaration.fragments.some((fragment) => fragment.precise === MAIN_ACTOR)) return true;
	const parent = model.parents.get(declaration.precise);
	const owner = parent === undefined ? undefined : model.declarations.get(parent);
	if (owner !== undefined) return isMainActor(model, owner);
	// A class is isolated where the class it inherits from is.
	const superclass = model.superclasses.get(declaration.precise);
	const inherited = superclass === undefined ? undefined : model.declarations.get(superclass);
	return inherited !== undefined && isMainActor(model, inherited);
}

/** Whether `first` is no later than `second`, so that what has `second` has `first`. */
export function noLater(first: Since, second: Since): boolean {
	if (second.kind === "never" || first.kind === "always") return true;
	if (first.kind === "never" || second.kind === "always") return false;
	return first.version.major < second.version.major || (first.version.major === second.version.major && first.version.minor <= second.version.minor);
}
