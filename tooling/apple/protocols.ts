// The protocols of Objective-C's that a type of Rust's conforms to through an adapter: each a
// trait whose methods are its requirements and those of the protocols it inherits, which the
// platform calls on the main thread, handing Rust's values and taking back what Rust gives. Swift
// is asked whether it takes each adapter as a translation writes it.
import type { Binding, Parameter } from "./bindings.ts";
import { keyword, protocolsOf, spelling, within } from "./bindings.ts";
import { resolved, scopeOf } from "./generics.ts";
import { PLATFORMS, type Platform, type Sdk } from "./inputs.ts";
import { type Declaration, isMainActor, type Model, qualifiedIn } from "./model.ts";
import { boundOf, type BoundType, isPublic, RUST_MODULES, type RustModule, type Skip } from "./plan.ts";
import { bindingKey, moduleOf, typecheckOn } from "./probe.ts";
import { newerThanBaseline, nowhere } from "./tokens.ts";
import { CG_FLOAT, type Mapped, mapType, parameterType, parseType, type SwiftType } from "./types.ts";
import { codeUnitOrder } from "../bindings/order.ts";

/** A requirement of a protocol, as its trait's method: a binding the platform calls. */
export type Requirement = Binding & { readonly optional: boolean };

/** The protocol every Objective-C object conforms to, which an adapter's superclass meets. */
const NS_OBJECT_PROTOCOL = "c:objc(pl)NSObject";

/** What a trait's method takes at most past `&self` and the proof, as a binding does. */
const ARGUMENTS = 5;

/** Whether `type` is, or holds, a closure or a `CGFloat`, which an adapter's method cannot spell
 * as Swift declares it. */
function unspellable(type: SwiftType): string | null {
	switch (type.kind) {
		case "function":
			return "a closure";
		case "named":
			return type.precise === CG_FLOAT ? "a `CGFloat`, which an adapter's method spells as Swift does" : null;
		case "optional":
			return unspellable(type.inner);
		case "array":
			return unspellable(type.element);
		case "tuple":
			return type.parts.map(unspellable).find((reason) => reason !== null) ?? null;
		case "opaque":
			return "an opaque type (`some`)";
		case "parameter":
		case "any":
		case "unsupported":
			return null;
	}
}

/** The requirements of `protocol` and of each protocol it inherits but `NSObject`, each once. */
function declared(model: Model, protocol: BoundType): Declaration[] {
	const found: Declaration[] = [];
	const titles = new Set<string>();
	const inherited = [...protocolsOf(model, protocol.precise)].filter((precise) => precise !== NS_OBJECT_PROTOCOL).sort(codeUnitOrder);
	for (const owner of [protocol.precise, ...inherited]) {
		for (const member of model.members.get(owner) ?? []) {
			const declaration = model.declarations.get(member);
			const title = declaration?.path.at(-1);
			// What an extension of the protocol adds is no requirement of it.
			if (declaration === undefined || title === undefined || titles.has(title) || !isPublic(declaration) || !model.requirements.has(member)) continue;
			titles.add(title);
			found.push(declaration);
		}
	}
	return found;
}

/** Each bound protocol's requirements, the protocols no adapter can conform to with why, and the
 * optional requirements left out. */
export function chooseRequirements(model: Model, types: ReadonlyMap<string, BoundType>): { requirements: Requirement[]; unadoptable: Map<string, string>; skipped: Skip[] } {
	const requirements: Requirement[] = [];
	const unadoptable = new Map<string, string>();
	const skipped: Skip[] = [];
	for (const protocol of types.values()) {
		if (protocol.kind.kind !== "protocol") continue;
		const own: Requirement[] = [];
		for (const declaration of declared(model, protocol)) {
			const made = requirement(model, types, protocol, declaration);
			if (made === null) continue;
			if ("reason" in made) {
				if (model.optional.has(declaration.precise)) skipped.push(made);
				else if (!unadoptable.has(protocol.precise)) unadoptable.set(protocol.precise, `its required \`${made.what}\` is left out: ${made.reason}`);
				continue;
			}
			own.push(made);
		}
		if (!unadoptable.has(protocol.precise)) requirements.push(...own);
	}
	return { requirements, unadoptable, skipped };
}

/** `declaration`, a requirement of `protocol` or of one it inherits, as its trait's method. */
function requirement(model: Model, types: ReadonlyMap<string, BoundType>, protocol: BoundType, declaration: Declaration): Requirement | Skip | null {
	const title = declaration.path.at(-1) ?? "";
	const what = `${protocol.swift}.${title}`;
	const skip = (reason: string): Skip => ({ what, reason });
	switch (declaration.kind) {
		case "swift.method":
			break;
		case "swift.property":
			return skip("a property requirement");
		case "swift.type.method":
		case "swift.type.property":
			return skip("a static requirement");
		default:
			return skip(`a requirement that is a ${declaration.kind}`);
	}
	if (declaration.deprecated) return skip("deprecated");
	if (declaration.generic) return skip("generic");
	if (keyword(declaration.fragments, "async")) return skip("async");
	if (keyword(declaration.fragments, "throws") || keyword(declaration.fragments, "rethrows")) return skip("a requirement that throws");
	if (keyword(declaration.fragments, "inout")) return skip("it takes a parameter Swift writes back to (`inout`)");
	// An adapter is the main actor's, and its methods run where the platform calls them.
	if (!isMainActor(model, declaration)) return skip("a requirement not of the main actor, which the platform may call on another thread");
	const availability = within(declaration.availability, protocol.presence);
	if (nowhere(availability)) return null;
	if (PLATFORMS.some((platform) => newerThanBaseline(availability[platform], platform))) return skip("newer than the baseline, which an adapter's method is written for");
	if (PLATFORMS.some((platform) => protocol.presence[platform].kind !== "never" && availability[platform].kind === "never")) return skip("a requirement not wherever its protocol is");
	const spelled = spelling(title);
	if (spelled === null) return skip("a name Swift spells otherwise");
	const references = new Set<string>();
	const order = (name: RustModule) => RUST_MODULES.findIndex((config) => config.name === name);
	const bound = (precise: string) => {
		const named = types.get(qualifiedIn(model, declaration.module, precise));
		if (named === undefined || order(named.module) > order(protocol.module)) return null;
		references.add(named.precise);
		return boundOf(types, named.precise);
	};
	// What the platform hands is Rust's to own, and what Rust gives back is a value.
	const map = (swift: SwiftType): Mapped | string => {
		const read = resolved(model, swift, scopeOf(model, declaration, null));
		const unspelled = unspellable(read);
		if (unspelled !== null) return unspelled;
		const mapped = mapType(read, "output", bound);
		return "skipped" in mapped ? mapped.skipped : mapped;
	};
	const signature = declaration.parameters ?? [];
	if (signature.length !== spelled.labels.length) return skip("parameters its name does not label");
	if (signature.length > ARGUMENTS) return skip("more than seven parameters");
	const parameters: Parameter[] = [];
	for (const [index, parameter] of signature.entries()) {
		const mapped = map(parameterType(parameter.fragments));
		if (typeof mapped === "string") return skip(`it takes ${mapped}`);
		parameters.push({ name: parameter.name, label: spelled.labels[index] ?? null, type: mapped, built: false });
	}
	const given = declaration.returns === null ? null : resolved(model, parseType(declaration.returns), scopeOf(model, declaration, null));
	let output: Mapped | null = null;
	if (given !== null && !(given.kind === "tuple" && given.parts.length === 0)) {
		const mapped = map(given);
		if (typeof mapped === "string") return skip(`it gives ${mapped}`);
		output = mapped;
	}
	return {
		precise: `${declaration.precise}@${protocol.precise}`,
		what,
		owner: protocol.precise,
		module: protocol.module,
		operation: "method",
		spelled: title,
		base: spelled.base,
		labels: spelled.labels,
		set: false,
		throws: false,
		awaited: false,
		mainActor: true,
		isolation: null,
		availability,
		declaredIn: null,
		receiver: "shared",
		proof: "main_thread",
		token: null,
		delivery: null,
		parameters,
		copied: [],
		output,
		references,
		optional: model.optional.has(declaration.precise),
	};
}

/** The adapter of `protocol` on `platform` as a translation writes it, a file of its own: each
 * requirement a method, at the line the result says. */
function adapterProbe(protocol: BoundType, requirements: readonly Requirement[], platform: Platform): { text: string; lines: Map<number, string> } {
	const kept = requirements.filter((requirement) => requirement.availability[platform].kind !== "never");
	const imports = new Set(["Foundation", ...moduleOf(protocol.swift), ...kept.flatMap((requirement) => [...requirement.parameters.map((parameter) => parameter.type.swift), requirement.output?.swift ?? ""].flatMap(moduleOf))]);
	const lines = [...[...imports].sort(codeUnitOrder).map((module) => `import ${module}`), "", `@MainActor final class Adapter_${protocol.rust}: ObjectiveC.NSObject, ${protocol.swift} {`];
	const at = new Map<number, string>();
	for (const requirement of kept) {
		const parameters = requirement.parameters.map((parameter, index) => `${parameter.label ?? "_"} a${index}: ${parameter.type.swift}`);
		at.set(lines.length + 1, bindingKey(requirement));
		lines.push(`    func ${requirement.base}(${parameters.join(", ")}) -> ${requirement.output?.swift ?? "()"} { fatalError() }`);
	}
	lines.push("}", "");
	return { text: lines.join("\n"), lines: at };
}

/** The requirements Swift takes in an adapter on every platform each is on, the protocols whose
 * adapter it does not take, and why each other requirement is left out. */
export async function probeAdapters(
	types: ReadonlyMap<string, BoundType>,
	requirements: readonly Requirement[],
	unadoptable: ReadonlyMap<string, string>,
	sdks: ReadonlyMap<Platform, Sdk>,
): Promise<{ kept: Requirement[]; unadoptable: Map<string, string>; skipped: Skip[] }> {
	let kept = [...requirements];
	const refused = new Map(unadoptable);
	const skipped: Skip[] = [];
	const protocols = [...types.values()].filter((type) => type.kind.kind === "protocol" && !unadoptable.has(type.precise));
	// A method Swift rejects leaves the others as they were, as the bindings' probe holds.
	for (let pass = 0; pass < 4; pass += 1) {
		const failed = new Map<string, string>();
		const refusedNow = new Map<string, string>();
		for (const platform of PLATFORMS) {
			const sdk = sdks.get(platform);
			if (sdk === undefined) throw new Error(`no SDK of ${platform}`);
			const files = new Map<string, string>();
			const probes = new Map<string, { protocol: BoundType; lines: Map<number, string> }>();
			for (const protocol of protocols) {
				if (refused.has(protocol.precise) || protocol.presence[platform].kind === "never") continue;
				const probe = adapterProbe(protocol, kept.filter((requirement) => requirement.owner === protocol.precise), platform);
				const name = `adapter_${protocol.rust}.swift`;
				files.set(name, probe.text);
				probes.set(name, { protocol, lines: probe.lines });
			}
			for (const diagnostic of await typecheckOn(platform, sdk, files)) {
				const probe = probes.get(diagnostic.file);
				if (probe === undefined) continue;
				const key = probe.lines.get(diagnostic.line);
				const optional = kept.find((requirement) => bindingKey(requirement) === key)?.optional === true;
				if (key !== undefined && optional) {
					if (!failed.has(key)) failed.set(key, `Swift does not take its adapter's method on ${platform}: ${diagnostic.message}`);
				} else if (!refusedNow.has(probe.protocol.precise)) {
					refusedNow.set(probe.protocol.precise, `Swift does not take its adapter on ${platform}: ${diagnostic.message}`);
				}
			}
		}
		if (failed.size === 0 && refusedNow.size === 0) break;
		for (const requirement of kept) {
			const reason = failed.get(bindingKey(requirement));
			if (reason !== undefined) skipped.push({ what: requirement.what, reason });
		}
		for (const [protocol, reason] of refusedNow) refused.set(protocol, reason);
		kept = kept.filter((requirement) => !failed.has(bindingKey(requirement)) && !refused.has(requirement.owner ?? ""));
	}
	return { kept, unadoptable: refused, skipped };
}
