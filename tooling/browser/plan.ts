// What is generated: the interfaces some engine ships, each member with the scope it runs in,
// the token it takes where not every engine ships it, and what it throws; the namespaces; the
// dictionaries, enumerations and unions they reach; the exceptions and the features' tokens.
import { Gates, type Place, placeName, type ProbedCall } from "./gates.ts";
import type { Argument, Member } from "./idl.ts";
import { type EventTrait, planEvents } from "./events.ts";
import type { WebrefEvent } from "./inputs.ts";
import { implied } from "./iterables.ts";
import { ancestors, type Interface, type Model } from "./model.ts";
import { typeName, variantName } from "../bindings/names.ts";
import { memberFunctions, type MemberContext, type RustFunction } from "./signatures.ts";
import { memberKeys, type Support, type SupportTable } from "./support.ts";
import { type Exception, exceptionTypeName, type ThrowsTable } from "./throws.ts";
import { TypeMapper } from "./types.ts";
import { featureName } from "./tokens.ts";
import { widened } from "./widening.ts";

export type Handle = {
	readonly idlName: string;
	readonly parent: string | null;
	readonly spec: string;
	readonly testable: boolean;
	readonly docs: string[];
	/** The functions each spec adds, by the spec. */
	readonly functions: Map<string, RustFunction[]>;
	readonly constants: Map<string, string[]>;
	/** The IDL members, for the declarations: one with a token of its own an engine may lack. */
	readonly members: { readonly member: Member; readonly spec: string; readonly optional: boolean; readonly promiseWhereShipped: boolean }[];
	readonly scopes: ScopeSet;
	/** Not every engine ships the interface: a scope may have no constructor of it. */
	readonly gated: boolean;
};

/**
 * A feature's token, and how it is detected: in the scope (`scope`, typed by `target`), or on an
 * object of the interface `target` for an operation of its objects. One without detection is made
 * only where the platform gives what it proves.
 */
export type Feature = {
	readonly name: string;
	readonly docs: string[];
	readonly detect: string | null;
	readonly target: string;
	readonly parameter: "scope" | "target";
};

/** A place only some engines take, as an operation found it: one of the candidates of its gate. */
type GateCandidate = { readonly place: Place; readonly support: Support; readonly call: ProbedCall; readonly taken: readonly Argument[]; readonly target: string; readonly parameter: Feature["parameter"] };

export type Plan = {
	readonly handles: Map<string, Handle>;
	readonly namespaces: Map<string, { readonly spec: string; readonly functions: RustFunction[]; readonly members: Member[]; readonly scopes: ScopeSet }>;
	readonly features: Map<string, Feature>;
	/** The token each dictionary member and enumeration value only some engines take is gated by, by `Dictionary.member` and `Enumeration.value`. */
	readonly gates: Map<string, Feature>;
	readonly exceptions: Map<string, Exception>;
	readonly exceptionEnums: Map<string, readonly Exception[]>;
	readonly types: TypeMapper;
	readonly skipped: Map<string, number>;
	/** A trait for each event type, implemented for the interfaces it is dispatched at. */
	readonly events: readonly EventTrait[];
};

/** Where an item is exposed: windows, workers, or both. */
export type ScopeSet = { readonly window: boolean; readonly worker: boolean };

const WORKERS = ["Worker", "DedicatedWorker", "SharedWorker", "ServiceWorker"];

/** The interfaces whose objects are global scopes, with what they are in Rust. */
export const GLOBAL_SCOPES = ["Window", "WorkerGlobalScope", "DedicatedWorkerGlobalScope", "SharedWorkerGlobalScope", "ServiceWorkerGlobalScope"];

export function scopes(exposure: ReadonlySet<string>): ScopeSet {
	const everywhere = exposure.has("*");
	return { window: everywhere || exposure.has("Window"), worker: everywhere || WORKERS.some((name) => exposure.has(name)) };
}

/** The type of the scope something exposed in `set` runs in. */
export function scopeType(set: ScopeSet): string {
	if (set.window && set.worker) return "Global";
	return set.window ? "Window" : "WorkerGlobalScope";
}

function describe(support: Support): string {
	return support.widely
		? "Baseline widely available."
		: `Shipped by ${support.engines.join(", ")}, not by every engine (browser-compat-data \`${support.key}\`).`;
}

/** The types of event handler attributes. */
const HANDLER_TYPES = new Set(["EventHandler", "OnErrorEventHandler", "OnBeforeUnloadEventHandler"]);

export function planBindings(model: Model, support: SupportTable, throws: ThrowsTable, events: readonly WebrefEvent[]): Plan {
	const skipped = new Map<string, number>();
	const skip = (reason: string) => skipped.set(reason, (skipped.get(reason) ?? 0) + 1);
	const generated = new Map<string, Support>();
	const candidates = [...model.interfaces.values()].filter((entry) => entry.kind === "interface");
	// An interface is generated with every interface it inherits from.
	for (const entry of candidates) {
		const set = scopes(entry.exposure);
		if (!set.window && !set.worker) continue;
		const chain = [entry, ...ancestors(model, entry.name)];
		const supports = chain.map((link) => support.of(`api.${link.name}`));
		if (supports.some((found) => found === null || found.engines.length === 0)) {
			skip("an interface no engine ships, or one browser-compat-data has no entry for");
			continue;
		}
		const own = supports[0];
		if (own !== null && own !== undefined) generated.set(entry.name, own);
	}
	const types = new TypeMapper(model, new Set(generated.keys()));
	const features = new Map<string, Feature>();
	const gates = new Gates(model);
	const gateCandidates: GateCandidate[] = [];
	/** Gathers what an operation taking `taken`, filed under `key`, takes that only some engines do. */
	const collect = (taken: readonly Argument[], key: string, call: ProbedCall, target: string, parameter: Feature["parameter"]) => {
		for (const place of gates.places(taken, key, (parent) => support.children(parent))) {
			const placeSupport = support.of(place.key);
			if (placeSupport !== null && !placeSupport.widely) gateCandidates.push({ place, support: placeSupport, call, taken, target, parameter });
		}
	};
	const exceptions = new Map<string, Exception>();
	const exceptionEnums = new Map<string, readonly Exception[]>();
	const handles = new Map<string, Handle>();
	const record = (functions: readonly RustFunction[]) => {
		for (const function_ of functions) {
			for (const exception of function_.exceptions) exceptions.set(exceptionTypeName(exception, types.interfaces), exception);
			if (function_.exceptionEnum !== null) exceptionEnums.set(function_.exceptionEnum.name, function_.exceptionEnum.exceptions);
		}
	};
	for (const [name, interfaceSupport] of generated) {
		const entry = model.interfaces.get(name);
		if (entry === undefined) continue;
		const set = scopes(entry.exposure);
		const scope = scopeType(set);
		const interfaceToken = interfaceSupport.widely ? null : featureName(name, null);
		if (interfaceToken !== null) {
			features.set(interfaceToken, { name: interfaceToken, docs: [`Proof that the scope has \`${name}\`.`, describe(interfaceSupport)], detect: `detect_global = "${name}"`, target: scope, parameter: "scope" });
		}
		const handle: Handle = {
			idlName: name,
			parent: entry.inherits === null ? null : typeName(entry.inherits),
			spec: entry.spec,
			testable: !entry.withoutObject,
			docs: [`\`${name}\`: [MDN](https://developer.mozilla.org/docs/Web/API/${name}).`, describe(interfaceSupport)],
			functions: new Map(),
			constants: new Map(),
			members: [],
			scopes: set,
			gated: interfaceToken !== null,
		};
		const overloads = countOverloads(entry);
		const globalScope = GLOBAL_SCOPES.includes(name);
		const taken = new Set<string>();
		for (const owned of entry.members.flatMap((listed) => implied(listed, name))) {
			if (!scopes(owned.exposure).window && !scopes(owned.exposure).worker) continue;
			const declared = owned.member;
			const memberName = declared.kind === "constructor" ? name : "name" in declared ? declared.name : "";
			if (declared.kind === "const") {
				const mapped = types.map(declared.type, "result");
				if (mapped === null) continue;
				const constants = handle.constants.get(owned.spec) ?? [];
				constants.push(`    /// \`${name}.${declared.name}\`.\n    pub const ${declared.name.toUpperCase()}: ${mapped.rust} = ${declared.value};\n`);
				handle.constants.set(owned.spec, constants);
				continue;
			}
			// What an iterable declaration implies is among the members already.
			if (declared.kind === "iterable" || declared.kind === "maplike" || declared.kind === "setlike" || declared.kind === "async iterable") continue;
			const isStatic = declared.kind === "operation" || declared.kind === "attribute" ? declared.isStatic : declared.kind === "constructor";
			const handler = declared.kind === "attribute" && HANDLER_TYPES.has(declared.type.name ?? "");
			const keys = memberKeys({ interfaceName: name, member: memberName, isStatic, globalScope, ancestors: ancestors(model, name).map((ancestor) => ancestor.name), owner: owned.owner, handler });
			const memberSupport = support.first(keys);
			// That the operation gives a promise is a subfeature where engines once gave nothing.
			const promiseSupport = support.first(keys.map((key) => `${key}.returns_promise`));
			const promiseWhereShipped = promiseSupport !== null && !promiseSupport.widely;
			// What browser-compat-data has no entry for is shipped by no engine it knows of: a
			// proposal, or a name kept for an old one.
			if (memberSupport === null) {
				skip("a member browser-compat-data has no entry for");
				continue;
			}
			if (memberSupport.engines.length === 0) {
				skip("a member no engine ships");
				continue;
			}
			const member = widened(model, support, declared, memberSupport);
			let token = interfaceToken;
			if (!memberSupport.widely && memberSupport.versions !== interfaceSupport.versions && member.kind !== "constructor") {
				token = featureName(name, memberName);
				const detect = isStatic ? `detect_static = "${name}.${memberName}"` : `detect_member = "${name}.${memberName}"`;
				features.set(token, { name: token, docs: [`Proof that the scope has \`${name}.${memberName}\`.`, describe(memberSupport)], detect, target: scope, parameter: "scope" });
			}
			// An instance member of an interface not every engine ships is reached through an
			// object the token was needed to make.
			if (!isStatic && member.kind !== "constructor" && token === interfaceToken) token = null;
			const context: MemberContext = { interfaceName: name, types, scope, token, throws: (member, access, promise) => throws.of(name, member, access, promise, owned.owner), promiseWhereShipped };
			const functions = memberFunctions(context, member, overloads.get(memberName) ?? 1);
			if (functions.length === 0) {
				skip("a member whose types name what is not generated");
				continue;
			}
			// A name another member of the interface already has: CSSOM declares each property
			// twice, `marginTop` and `margin-top`, which are one property.
			const fresh = functions.filter((function_) => {
				if (!taken.has(function_.name)) return true;
				skip("a member whose Rust name another member of its interface has");
				return false;
			});
			for (const function_ of fresh) taken.add(function_.name);
			record(fresh);
			for (const function_ of fresh) function_.docs.push(describe(memberSupport));
			if (member.kind === "operation" || member.kind === "constructor") {
				// An operation of the interface's objects is probed on the object detection is handed.
				const instance = member.kind === "operation" && !isStatic;
				const call: ProbedCall = member.kind === "constructor" ? { Constructor: { interface: name } } : isStatic ? { Static: { interface: name, member: memberName } } : { Method: { member: memberName } };
				collect(member.arguments, memberSupport.key, call, instance ? typeName(name) : scope, instance ? "target" : "scope");
			}
			const list = handle.functions.get(owned.spec) ?? [];
			list.push(...fresh);
			handle.functions.set(owned.spec, list);
			handle.members.push({ member, spec: owned.spec, optional: token !== null && token !== interfaceToken, promiseWhereShipped });
		}
		handles.set(name, handle);
	}
	handles.set("Global", globalHandle(model, support, types, throws, record, features, collect));
	const namespaces = new Map<string, { spec: string; functions: RustFunction[]; members: Member[]; scopes: ScopeSet }>();
	for (const entry of model.interfaces.values()) {
		if (entry.kind !== "namespace") continue;
		const set = scopes(entry.exposure);
		const namespaceSupport = support.of(`api.${entry.name}`);
		if ((!set.window && !set.worker) || namespaceSupport === null || namespaceSupport.engines.length === 0) continue;
		const scope = scopeType(set);
		const functions: RustFunction[] = [];
		const members: Member[] = [];
		const overloads = countOverloads(entry);
		for (const owned of entry.members) {
			const member = owned.member;
			if (member.kind !== "operation" && member.kind !== "attribute") continue;
			const own = support.first([`api.${entry.name}.${member.name}_static`, `api.${entry.name}.${member.name}`]);
			if (own === null || own.engines.length === 0) continue;
			const token = own.widely ? null : featureName(entry.name, member.name);
			if (token !== null) features.set(token, { name: token, docs: [`Proof that the scope has \`${entry.name}.${member.name}\`.`, describe(own)], detect: `detect_static = "${entry.name}.${member.name}"`, target: scope, parameter: "scope" });
			const context: MemberContext = { interfaceName: entry.name, types, scope, token, throws: (name, access, promise) => throws.of(entry.name, name, access, promise), promiseWhereShipped: false };
			const made = memberFunctions(context, { ...member, isStatic: true }, overloads.get(member.name) ?? 1).map((function_) => ({
				...function_,
				binding: function_.binding.replace(/^static_method = /, "namespace = "),
				docs: [...function_.docs, describe(own)],
			}));
			record(made);
			functions.push(...made);
			members.push(member);
		}
		namespaces.set(entry.name, { spec: entry.spec, functions, members, scopes: set });
	}
	types.settleGiven();
	const eventTraits = planEvents(events, model, support, new Set(handles.keys()));
	return { handles, namespaces, features, gates: settled(gates, gateCandidates), exceptions, exceptionEnums, types, skipped, events: eventTraits };
}

/**
 * `Global`: the global object of whatever scope the program runs in, a window's or a worker's,
 * with what every global scope has (`WindowOrWorkerGlobalScope`).
 */
function globalHandle(
	model: Model,
	support: SupportTable,
	types: TypeMapper,
	throws: ThrowsTable,
	record: (functions: readonly RustFunction[]) => void,
	features: Map<string, Feature>,
	collect: (taken: readonly Argument[], key: string, call: ProbedCall, target: string, parameter: Feature["parameter"]) => void,
): Handle {
	const handle: Handle = {
		idlName: "Global",
		parent: null,
		spec: "html",
		testable: false,
		docs: ["The global object of the scope the program runs in: a window's, or a worker's.", "What every global scope has: `WindowOrWorkerGlobalScope`."],
		functions: new Map(),
		constants: new Map(),
		members: [],
		scopes: { window: true, worker: true },
		gated: false,
	};
	const mixin = model.mixins.get("WindowOrWorkerGlobalScope");
	const overloads = new Map<string, number>();
	for (const owned of mixin?.members ?? []) {
		if (owned.member.kind === "operation") overloads.set(owned.member.name, (overloads.get(owned.member.name) ?? 0) + 1);
	}
	const taken = new Set<string>();
	for (const owned of mixin?.members ?? []) {
		const declared = owned.member;
		if (declared.kind !== "operation" && declared.kind !== "attribute") continue;
		const own = support.first([`api.${declared.name}`, `api.Window.${declared.name}`]);
		if (own === null || own.engines.length === 0) continue;
		const member = widened(model, support, declared, own);
		const token = own.widely ? null : featureName("Global", declared.name);
		if (token !== null) features.set(token, { name: token, docs: [`Proof that the scope has \`${declared.name}\`.`, describe(own)], detect: `detect_global = "${declared.name}"`, target: "Global", parameter: "scope" });
		const context: MemberContext = { interfaceName: "Global", types, scope: "Global", token, throws: (name, access, promise) => throws.of("Window", name, access, promise, owned.owner), promiseWhereShipped: false };
		const functions = memberFunctions(context, member, member.kind === "operation" ? overloads.get(member.name) ?? 1 : 1).filter((function_) => !taken.has(function_.name));
		for (const function_ of functions) taken.add(function_.name);
		record(functions);
		for (const function_ of functions) function_.docs.push(describe(own));
		// An operation of every global scope is a method of the scope's object.
		if (member.kind === "operation" && functions.length > 0) collect(member.arguments, own.key, { Method: { member: declared.name } }, "Global", "scope");
		const list = handle.functions.get(owned.spec) ?? [];
		list.push(...functions);
		handle.functions.set(owned.spec, list);
		handle.members.push({ member, spec: owned.spec, optional: token !== null, promiseWhereShipped: false });
	}
	return handle;
}

/** The token of a place: its dictionary's and member's names, or its enumeration's and value's. */
function tokenName(place: Place): string {
	if (place.value !== null) return `${typeName(place.value.enumeration)}${variantName(place.value.value)}`;
	const last = place.route.at(-1);
	return last === undefined ? "" : featureName(last.owner, last.member);
}

/** `text` as a raw string literal, with as many `#` as keep it one. */
function rawString(text: string): string {
	let hashes = "#";
	while (text.includes(`"${hashes}`)) hashes += "#";
	return `r${hashes}"${text}"${hashes}`;
}

/**
 * The token of each place only some engines take, from the operations that take it. Where they
 * agree on the engines that take it, the first of them a probe is safe for detects it. Where they
 * do not, the token proves every one of them takes it: each is probed, on the same object, or
 * nothing detects it. A token without detection is made only where the platform gives what it
 * proves.
 */
function settled(gates: Gates, candidates: readonly GateCandidate[]): Map<string, Feature> {
	const byPlace = new Map<string, GateCandidate[]>();
	for (const candidate of candidates) {
		const name = placeName(candidate.place);
		byPlace.set(name, [...(byPlace.get(name) ?? []), candidate]);
	}
	const members = new Set(candidates.filter((candidate) => candidate.place.value === null).map((candidate) => placeName(candidate.place)));
	const found = new Map<string, Feature>();
	for (const [name, group] of byPlace) {
		const [first] = group;
		if (first === undefined) continue;
		const probed = group.flatMap((candidate) => {
			const probe = gates.probe(candidate.call, candidate.taken, candidate.place, members);
			return probe === null ? [] : [{ candidate, probe }];
		});
		const agreed = group.every((candidate) => candidate.support.versions === first.support.versions);
		const [lead] = probed;
		const together = probed.length === group.length && probed.every(({ candidate }) => candidate.target === lead?.candidate.target);
		const probes = agreed ? probed.slice(0, 1) : together ? probed : [];
		const docs = [`Proof that the scope takes \`${name}\`.`, describe(first.support)];
		if (lead === undefined) docs.push("Made where the platform gives it: no call that takes it can be stopped before it runs, so nothing detects it.");
		else if (probes.length === 0) docs.push("Made where the platform gives it: the operations that take it differ in the engines that do, and not each of them can be probed on one object.");
		found.set(name, {
			name: tokenName(first.place),
			docs,
			detect: lead === undefined || probes.length === 0 ? null : `detect_arguments = ${rawString(JSON.stringify(probes.map(({ probe }) => probe)))}`,
			target: lead?.candidate.target ?? first.target,
			parameter: lead?.candidate.parameter ?? first.parameter,
		});
	}
	return found;
}

function countOverloads(entry: Interface): Map<string, number> {
	const counts = new Map<string, number>();
	for (const { member } of entry.members) {
		const name = member.kind === "operation" ? member.name : member.kind === "constructor" ? entry.name : null;
		if (name !== null) counts.set(name, (counts.get(name) ?? 0) + 1);
	}
	return counts;
}
