// The files the bindings are written to: each module of `rydshift::apple` that is generated
// (`foundation/`, `core_graphics/`) and the tokens they share (`available/`), each one module of
// the files its items are packed into, which it includes, importing by name what they use.
import type { Binding } from "./bindings.ts";
import { XCODE_BUILD } from "./inputs.ts";
import type { Availability } from "./model.ts";
import { type BoundType, existentialName, type RustModule, RUST_MODULES } from "./plan.ts";
import { bindingKey } from "./probe.ts";
import type { Requirement } from "./protocols.ts";
import { declaredParameters, implFor, type Place, renderAdapting, renderAlias, renderBinding, renderBuilt, renderCasts, renderConformances, renderConstants, renderDirect, renderToken, renderTrait, renderType, typeAliases } from "./render.ts";
import { opaqueName } from "./direct.ts";
import { grouped, includes, type Item, parts } from "../bindings/files.ts";
import { codeUnitOrder } from "../bindings/order.ts";

/** The functions an impl block holds at most, so that no one item outgrows a file. */
const IMPL_FUNCTIONS = 10;

const APPLE = "crate::apple";

function note(marker: string): string {
	return `${marker} Written by \`tooling/apple/\` from the symbol graphs of Xcode build ${XCODE_BUILD}'s SDKs:\n${marker} \`pixi run generate:apple\` writes it again; never edit it.`;
}

export type Generated = {
	readonly types: ReadonlyMap<string, BoundType>;
	readonly bindings: readonly Binding[];
	/** The requirements of each protocol a type conforms to through an adapter. */
	readonly requirements: readonly Requirement[];
	/** The protocols a type can conform to through an adapter. */
	readonly adoptable: ReadonlySet<string>;
	/** Each binding's and requirement's name, by its key. */
	readonly names: ReadonlyMap<string, string>;
	readonly tokens: ReadonlyMap<string, Availability>;
	readonly values: ReadonlyMap<string, bigint>;
};

/** The classes `type` descends from that are bound, the nearest first. */
export function ancestors(type: BoundType, types: ReadonlyMap<string, BoundType>): BoundType[] {
	const found: BoundType[] = [];
	let current = type.kind.kind === "class" ? type.kind.superclass : null;
	while (current !== null) {
		const ancestor = types.get(current);
		if (ancestor === undefined || ancestor.kind.kind !== "class") break;
		found.push(ancestor);
		current = ancestor.kind.superclass;
	}
	return found;
}

/** What a module's files name and the module does not define. */
class Uses {
	readonly host = new Set<string>();
	/** What it names of Rust's futures on the main thread. */
	readonly task = new Set<string>();
	readonly tokens = new Set<string>();
	readonly others = new Map<RustModule, Set<string>>();
	phantom = false;

	constructor(readonly module: RustModule) {}

	/** `type`, as what names it: a protocol's handle, `any` of it, or its opaque type. */
	type(type: BoundType): void {
		this.named(type, type.kind.kind === "protocol" ? existentialName(type.rust) : type.kind.kind === "direct" ? opaqueName(type.rust) : type.rust);
	}

	/** The trait of `type`, a protocol a type conforms to itself, which a bound names. */
	trait(type: BoundType): void {
		this.named(type, type.rust);
	}

	private named(type: BoundType, name: string): void {
		if (type.module === this.module) return;
		this.others.set(type.module, new Set([...(this.others.get(type.module) ?? []), name]));
	}

	text(): string {
		const lines: string[] = [];
		if (this.phantom) lines.push("use std::marker::PhantomData;", "");
		if (this.tokens.size > 0) lines.push(`use ${APPLE}::available::{${[...this.tokens].sort(codeUnitOrder).join(", ")}};`);
		for (const [module, names] of [...this.others.entries()].sort(([first], [second]) => codeUnitOrder(first, second))) {
			lines.push(`use ${APPLE}::${module}::{${[...names].sort(codeUnitOrder).join(", ")}};`);
		}
		if (this.host.size > 0) lines.push(`use ${APPLE}::host::{${[...this.host].sort(codeUnitOrder).join(", ")}};`);
		if (this.task.size > 0) lines.push(`use ${APPLE}::task::{${[...this.task].sort(codeUnitOrder).join(", ")}};`);
		return lines.length === 0 ? "" : `${lines.join("\n")}\n\n`;
	}
}

function implBlocks(owner: BoundType, types: ReadonlyMap<string, BoundType>, functions: readonly string[]): Item[] {
	const items: Item[] = [];
	const parameters = owner.kind.kind === "structure" ? owner.kind.parameters : [];
	for (let start = 0; start < functions.length; start += IMPL_FUNCTIONS) {
		items.push({ text: `impl${declaredParameters(parameters, types)} ${implFor(owner)} {\n${functions.slice(start, start + IMPL_FUNCTIONS).join("\n")}}\n\n`, defines: [] });
	}
	return items;
}

/** What a type's generic parameters and its conformances name: the traits that hold them, and the
 * proofs the requirements take. */
function conformanceUses(type: BoundType, types: ReadonlyMap<string, BoundType>, uses: Uses): void {
	if (type.kind.kind !== "structure") return;
	if (type.kind.parameters.length > 0) uses.phantom = true;
	const traits = [...type.kind.parameters.flatMap((parameter) => (parameter.bound === null ? [] : [parameter.bound])), ...type.kind.conformances.flatMap((conformance) => [conformance.protocol, ...[...conformance.bounds.values()].flat()])];
	for (const precise of traits) {
		const protocol = types.get(precise);
		if (protocol?.kind.kind !== "direct") continue;
		uses.trait(protocol);
		if (type.kind.conformances.some((conformance) => conformance.protocol === precise)) directUses(protocol, types, uses);
	}
}

/** What a protocol's requirements name: the proofs they take, and the opaque types they give. */
function directUses(protocol: BoundType, types: ReadonlyMap<string, BoundType>, uses: Uses): void {
	if (protocol.kind.kind !== "direct") return;
	for (const requirement of protocol.kind.requirements) {
		uses.host.add(requirement.mainActor ? "MainThread" : "Platform");
		if (requirement.access === "initializer") continue;
		const gives = types.get(requirement.gives);
		if (gives !== undefined) {
			uses.trait(gives);
			uses.type(gives);
		}
	}
}

function bindingUses(binding: Binding, types: ReadonlyMap<string, BoundType>, uses: Uses): void {
	if (binding.proof === "platform") uses.host.add("Platform");
	if (binding.proof === "main_thread") uses.host.add("MainThread");
	if (binding.throws) uses.host.add("Error");
	if (binding.awaited) uses.task.add("Pending");
	if (binding.token !== null) uses.tokens.add(binding.token);
	for (const precise of binding.references) {
		const type = types.get(precise);
		if (type !== undefined) uses.type(type);
	}
}

/** A protocol's items: the handle of `any` of it and, where a type can conform to it, what makes
 * an adapter and its trait. */
function protocolItems(type: BoundType, requirements: readonly Requirement[], adoptable: ReadonlySet<string>, names: ReadonlyMap<string, string>, types: ReadonlyMap<string, BoundType>, uses: Uses): Item[] {
	uses.host.add("Absent");
	if (type.kind.kind === "protocol" && type.kind.mainActor) uses.phantom = true;
	const handle = existentialName(type.rust);
	const items: Item[] = [{ text: renderType(type, types), defines: [handle] }];
	if (!adoptable.has(type.precise)) return items;
	uses.host.add("MainThread");
	const own = requirements
		.filter((requirement) => requirement.owner === type.precise)
		.map((requirement) => ({ requirement, name: names.get(bindingKey(requirement)) ?? "" }))
		.sort((first, second) => codeUnitOrder(first.name, second.name));
	for (const { requirement } of own) bindingUses(requirement, types, uses);
	items.push({ text: renderAdapting(type), defines: [] });
	items.push({ text: renderTrait(type, own), defines: [type.rust] });
	return items;
}

/** Every file of the generated modules, by its path under `rydshift/src/apple/`. */
export function rustFiles(generated: Generated): Map<string, string> {
	const { types, bindings, requirements, adoptable, names, tokens, values } = generated;
	const files = new Map<string, string>();
	for (const config of RUST_MODULES) {
		const uses = new Uses(config.name);
		const items: Item[] = [];
		const byOwner = new Map<string, Binding[]>();
		const free: Binding[] = [];
		for (const binding of bindings) {
			if (binding.module !== config.name) continue;
			bindingUses(binding, types, uses);
			if (binding.owner === null) free.push(binding);
			else byOwner.set(binding.owner, [...(byOwner.get(binding.owner) ?? []), binding]);
		}
		// A type too complex to write in a signature is named by an alias beside its binding's.
		const rendered = (binding: Binding, place: Place) => {
			const name = names.get(bindingKey(binding)) ?? "";
			const owner = binding.owner === null ? "" : (types.get(binding.owner)?.rust ?? "");
			const aliases = typeAliases(binding, name, owner);
			for (const alias of [...aliases.parameters.values(), ...(aliases.output === null ? [] : [aliases.output])]) items.push({ text: renderAlias(alias), defines: [alias.alias] });
			return renderBinding(binding, name, place, aliases);
		};
		const owned = [...types.values()].filter((type) => type.module === config.name).sort((first, second) => codeUnitOrder(first.rust, second.rust));
		for (const type of owned) {
			if (type.kind.kind === "protocol") {
				items.push(...protocolItems(type, requirements, adoptable, names, types, uses));
				continue;
			}
			// What an extension of a protocol a type conforms to itself adds is a method of its trait.
			if (type.kind.kind === "direct") {
				uses.host.add("Absent");
				directUses(type, types, uses);
				const methods = (byOwner.get(type.precise) ?? []).map((binding) => rendered(binding, "trait"));
				byOwner.delete(type.precise);
				items.push({ text: `${renderDirect(type, types, methods)}${renderBuilt(type, types)}`, defines: [type.rust, opaqueName(type.rust)] });
				continue;
			}
			let text = renderType(type, types);
			conformanceUses(type, types, uses);
			text += renderConformances(type, types);
			if (type.kind.kind === "class" || type.kind.kind === "structure" || type.kind.kind === "text") uses.host.add("Absent");
			if (type.kind.kind === "text") uses.host.add("Platform");
			if (type.kind.kind === "class" && type.kind.mainActor) uses.phantom = true;
			for (const field of type.kind.kind === "record" ? type.kind.fields : []) {
				const held = field.holds === null ? undefined : types.get(field.holds);
				if (held !== undefined) uses.type(held);
			}
			if (type.kind.kind === "class") {
				const above = ancestors(type, types);
				for (const ancestor of above) uses.type(ancestor);
				text += `impl ${type.rust} {\n${renderCasts(type, above).join("\n")}}\n\n`;
			}
			items.push({ text, defines: [type.rust] });
			items.push(...renderConstants(type, values).map((block) => ({ text: block, defines: [] })));
			items.push(...implBlocks(type, types, (byOwner.get(type.precise) ?? []).map((binding) => rendered(binding, "impl"))));
			byOwner.delete(type.precise);
		}
		// What this module adds to another module's types.
		for (const [owner, members] of [...byOwner.entries()].sort(([first], [second]) => codeUnitOrder(types.get(first)?.rust ?? first, types.get(second)?.rust ?? second))) {
			const type = types.get(owner);
			if (type === undefined) throw new Error(`a binding is of \`${owner}\`, which is not bound`);
			uses.type(type);
			if (type.kind.kind === "direct") throw new Error(`a binding of another module is of \`${type.swift}\`, whose trait is written once`);
			items.push(...implBlocks(type, types, members.map((binding) => rendered(binding, "impl"))));
		}
		for (let start = 0; start < free.length; start += IMPL_FUNCTIONS) {
			const chunk = free.slice(start, start + IMPL_FUNCTIONS);
			items.push({ text: `${chunk.map((binding) => rendered(binding, "module")).join("\n")}\n`, defines: chunk.map((binding) => names.get(bindingKey(binding)) ?? "") });
		}
		const directory = config.name;
		const header = `// ${config.title}\n//\n${note("//")}\n\n`;
		const paths = grouped(files, directory, header, parts(files, directory, header, items));
		files.set(`${directory}/mod.rs`, `//! ${config.title}\n//!\n${note("//!")}\n\n${uses.text()}${includes(directory, paths)}`);
	}
	const tokenItems: Item[] = [...tokens.entries()].sort(([first], [second]) => codeUnitOrder(first, second)).map(([name, availability]) => ({ text: renderToken(name, availability), defines: [name] }));
	const title = "The availability tokens: each proves the platform the program runs on has what came in a version past the runtime's baseline, which a binding of it takes.";
	const paths = parts(files, "available", `// ${title}\n//\n${note("//")}\n\n`, tokenItems);
	files.set("available/mod.rs", `//! ${title}\n//!\n${note("//!")}\n\nuse ${APPLE}::host::{Absent, Platform};\n\n${includes("available", paths)}`);
	return files;
}
