// webref's definitions merged into what each interface, dictionary, enum, typedef and callback
// is: partials and the mixins an interface includes give it their members, each with the spec
// that adds it.
import type { Argument, Definition, ExtAttr, Field, IdlType, Member } from "./idl.ts";
import { OMITTED_FIELDS } from "./observed.ts";

/** A member of an interface, with where it comes from. */
export type OwnedMember = {
	readonly member: Member;
	/** The spec that adds the member to the interface. */
	readonly spec: string;
	/** The globals the member is exposed in. */
	readonly exposure: ReadonlySet<string>;
	/** The interface or mixin that declares it, which the spec defines it under. */
	readonly owner: string;
};

export type Interface = {
	readonly name: string;
	readonly kind: "interface" | "namespace" | "callback interface";
	readonly inherits: string | null;
	readonly members: OwnedMember[];
	readonly exposure: ReadonlySet<string>;
	/** The spec that defines the interface, rather than adding to it. */
	readonly spec: string;
	/** `[Global]`: the names under which it is a global scope. */
	readonly globals: readonly string[];
	/** No constructor object on the global: `instanceof` cannot tell one. */
	readonly withoutObject: boolean;
};

export type Dictionary = {
	readonly name: string;
	readonly inherits: string | null;
	readonly fields: Field[];
	readonly spec: string;
};

export type Callback = {
	readonly type: IdlType;
	readonly arguments: readonly Argument[];
	/** `[LegacyTreatNonObjectAsNull]`: any object is stored, called or not. */
	readonly storesAnyObject: boolean;
};

export type Model = {
	readonly interfaces: ReadonlyMap<string, Interface>;
	readonly dictionaries: ReadonlyMap<string, Dictionary>;
	readonly enums: ReadonlyMap<string, { readonly values: readonly string[]; readonly spec: string }>;
	readonly typedefs: ReadonlyMap<string, IdlType>;
	readonly callbacks: ReadonlyMap<string, Callback>;
	/** The mixins, by name: what `WindowOrWorkerGlobalScope` gives every global scope. */
	readonly mixins: ReadonlyMap<string, { readonly members: readonly OwnedMember[]; readonly exposure: ReadonlySet<string> }>;
};

function exposure(attributes: readonly ExtAttr[]): Set<string> | null {
	const exposed = attributes.find((attribute) => attribute.name === "Exposed");
	return exposed === undefined ? null : new Set(exposed.values);
}

function has(attributes: readonly ExtAttr[], name: string): boolean {
	return attributes.some((attribute) => attribute.name === name);
}

function memberExposure(member: Member): Set<string> | null {
	return "extAttrs" in member ? exposure(member.extAttrs) : null;
}

/** What `[Exposed=*]` and an interface with none of its own are exposed in: every global. */
const EVERYWHERE = new Set(["*"]);

export function intersect(first: ReadonlySet<string>, second: ReadonlySet<string>): Set<string> {
	if (first.has("*")) return new Set(second);
	if (second.has("*")) return new Set(first);
	return new Set([...first].filter((name) => second.has(name)));
}

export function buildModel(idl: ReadonlyMap<string, readonly Definition[]>): Model {
	const interfaces = new Map<string, Interface>();
	const mixins = new Map<string, { members: OwnedMember[]; exposure: ReadonlySet<string> }>();
	const dictionaries = new Map<string, Dictionary>();
	const enums = new Map<string, { values: readonly string[]; spec: string }>();
	const typedefs = new Map<string, IdlType>();
	const callbacks = new Map<string, Callback>();
	const includes: { target: string; includes: string }[] = [];
	const partials: { name: string; spec: string; members: readonly Member[]; extAttrs: readonly ExtAttr[] }[] = [];
	const partialDictionaries: { name: string; spec: string; fields: readonly Field[] }[] = [];
	for (const [spec, definitions] of idl) {
		for (const entry of definitions) {
			switch (entry.kind) {
				case "interface":
				case "namespace":
				case "callback interface": {
					if (entry.partial) {
						partials.push({ name: entry.name, spec, members: entry.members, extAttrs: entry.extAttrs });
						break;
					}
					const exposed = exposure(entry.extAttrs) ?? EVERYWHERE;
					const globals = entry.extAttrs.find((attribute) => attribute.name === "Global")?.values ?? [];
					interfaces.set(entry.name, {
						name: entry.name,
						kind: entry.kind,
						inherits: entry.inherits,
						members: entry.members.map((member) => ({ member, spec, exposure: intersect(exposed, memberExposure(member) ?? EVERYWHERE), owner: entry.name })),
						exposure: exposed,
						spec,
						globals,
						withoutObject: has(entry.extAttrs, "LegacyNoInterfaceObject") || entry.kind === "callback interface",
					});
					break;
				}
				case "interface mixin": {
					const exposed = exposure(entry.extAttrs) ?? EVERYWHERE;
					const existing = mixins.get(entry.name);
					const members = entry.members.map((member) => ({ member, spec, exposure: intersect(exposed, memberExposure(member) ?? EVERYWHERE), owner: entry.name }));
					if (existing === undefined) mixins.set(entry.name, { members, exposure: exposed });
					else existing.members.push(...members);
					break;
				}
				case "dictionary":
					if (entry.partial) partialDictionaries.push({ name: entry.name, spec, fields: entry.fields });
					else dictionaries.set(entry.name, { name: entry.name, inherits: entry.inherits, fields: [...entry.fields], spec });
					break;
				case "enum":
					enums.set(entry.name, { values: entry.values, spec });
					break;
				case "typedef":
					typedefs.set(entry.name, entry.type);
					break;
				case "callback":
					callbacks.set(entry.name, { type: entry.type, arguments: entry.arguments, storesAnyObject: has(entry.extAttrs, "LegacyTreatNonObjectAsNull") });
					break;
				case "includes":
					includes.push(entry);
					break;
			}
		}
	}
	for (const partial of partials) {
		const target = interfaces.get(partial.name);
		if (target === undefined) continue;
		const exposed = exposure(partial.extAttrs) ?? target.exposure;
		target.members.push(...partial.members.map((member) => ({ member, spec: partial.spec, exposure: intersect(exposed, memberExposure(member) ?? EVERYWHERE), owner: partial.name })));
	}
	for (const partial of partialDictionaries) {
		dictionaries.get(partial.name)?.fields.push(...partial.fields);
	}
	const omitted = new Set(OMITTED_FIELDS.keys());
	for (const dictionary of dictionaries.values()) {
		for (const [index, field] of dictionary.fields.entries()) {
			if (field.required && omitted.delete(`${dictionary.name}.${field.name}`)) dictionary.fields[index] = { ...field, required: false };
		}
	}
	if (omitted.size > 0) throw new Error(`observed.ts names fields no dictionary requires: ${[...omitted].join(", ")}`);
	for (const { target, includes: mixinName } of includes) {
		const into = interfaces.get(target);
		const mixin = mixins.get(mixinName);
		if (into === undefined || mixin === undefined) continue;
		into.members.push(...mixin.members.map((owned) => ({ ...owned, exposure: intersect(owned.exposure, into.exposure) })));
	}
	return { interfaces, dictionaries, enums, typedefs, callbacks, mixins };
}

/** The interfaces `name` inherits from, nearest first. */
export function ancestors(model: Model, name: string): Interface[] {
	const found: Interface[] = [];
	let current = model.interfaces.get(name)?.inherits ?? null;
	while (current !== null) {
		const parent = model.interfaces.get(current);
		if (parent === undefined) break;
		found.push(parent);
		current = parent.inherits;
	}
	return found;
}

/** A dictionary's fields, those it inherits first, as the Rust struct has them. */
export function dictionaryFields(model: Model, name: string): Field[] {
	return ownedFields(model, name).map(({ field }) => field);
}

/** A dictionary's fields as `dictionaryFields` gives them, each with the dictionary declaring it. */
export function ownedFields(model: Model, name: string): { readonly field: Field; readonly owner: string }[] {
	const dictionary = model.dictionaries.get(name);
	if (dictionary === undefined) return [];
	return [...(dictionary.inherits === null ? [] : ownedFields(model, dictionary.inherits)), ...dictionary.fields.map((field) => ({ field, owner: name }))];
}
