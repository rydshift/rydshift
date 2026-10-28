// The files the bindings are written to. `sys` is one module of every interface, dictionary,
// enumeration, union and exception, its items packed into files that stay under the tree's line
// limit and that it includes (`include!`), a spec's files beside each other: one module holds
// them all, so none lists another's names. `features` and each namespace are a module of their
// own, made the same way, which imports by name what its files use.
import { folded } from "./arguments.ts";
import type { IdlType } from "./idl.ts";
import { renderEventTrait } from "./events.ts";
import { dictionaryFields, type Model, ownedFields } from "./model.ts";
import { fileName, typeName } from "../bindings/names.ts";
import type { Plan } from "./plan.ts";
import type { RustFunction } from "./signatures.ts";
import { renderDictionary, renderEnumeration, renderException, renderExceptions, renderFeature, renderFree, renderHandle, renderImpl, renderUnion, WEB } from "./render.ts";
import type { TypeMapper, Union } from "./types.ts";
import { codeUnitOrder } from "../bindings/order.ts";

/** What a file holds at most before the next item starts a new one, leaving room for rustfmt. */
const FILE_LINES = 220;

/** The functions an impl block holds at most, so that no one item outgrows a file. */
const IMPL_FUNCTIONS = 10;

/** The constants an impl block holds at most. */
const IMPL_CONSTANTS = 60;

const HOST_NAMES = ["Absent", "Handle", "Interface", "JsError", "JsFunction", "JsValue", "Promised"];

/** That a file is generated, in comments that start with `marker`. */
function generated(marker: string): string {
	return `${marker} Written by \`tooling/browser/\` from webref's WebIDL: \`pixi run generate:browser\` writes it\n${marker} again; never edit it.`;
}

/** A rendered item, with the names it defines. */
type Item = { readonly text: string; readonly defines: readonly string[] };

/** Each item's text, packed into files by line count. */
function pack(items: readonly Item[]): Item[][] {
	const files: Item[][] = [];
	let current: Item[] = [];
	let lines = 0;
	for (const item of items) {
		// rustfmt puts each parameter of a long signature on a line of its own.
		const count = item.text.split("\n").reduce((lines, line) => lines + (line.length > 96 ? line.split(",").length + 1 : 1), 0);
		if (current.length > 0 && lines + count > FILE_LINES) {
			files.push(current);
			current = [];
			lines = 0;
		}
		current.push(item);
		lines += count;
	}
	if (current.length > 0) files.push(current);
	return files;
}

/** The `use` lines a module needs for what its code names of the crate and does not define. */
function imports(text: string, defined: ReadonlySet<string>, exported: ReadonlySet<string>): string {
	// Comments, strings (raw ones first, whose quotes are not theirs), an enum's variants,
	// `Enum::Variant` paths and the names of associated types (`type Event = ..`) name no type
	// of the crate.
	const code = text
		.replace(/\/\/[^\n]*/g, "")
		.replace(/\btype [A-Z][A-Za-z0-9]*/g, "")
		.replace(/\br(#+)"[\s\S]*?"\1/g, "\"\"")
		.replace(/"(?:[^"\\]|\\.)*"/g, "\"\"")
		.replace(/::[A-Z][A-Za-z0-9]*/g, "")
		.replace(/^\s+[A-Z][A-Za-z0-9]*(?=[,(])/gm, "");
	const named = new Set(code.match(/\b[A-Z][A-Za-z0-9]*\b/g) ?? []);
	const host = HOST_NAMES.filter((name) => named.has(name) && !defined.has(name));
	const sys = [...named].filter((name) => exported.has(name) && !defined.has(name) && !HOST_NAMES.includes(name) && name !== "EventListener").sort();
	let lines = "";
	if (host.length > 0) lines += `use ${WEB}::host::{${host.join(", ")}};\n`;
	if (named.has("EventListener")) lines += `use ${WEB}::events::EventListener;\n`;
	if (sys.length > 0) lines += `use ${WEB}::sys::{${sys.join(", ")}};\n`;
	return lines === "" ? "" : `${lines}\n`;
}

/** Items packed into files under `directory`, each a part a module includes: their paths. */
function parts(files: Map<string, string>, directory: string, title: string, items: readonly Item[]): string[] {
	const paths: string[] = [];
	for (const packed of pack(items)) {
		let name = fileName(packed[0]?.defines[0] ?? `part_${paths.length}`);
		while (paths.includes(`${directory}/${name}.rs`)) name += "_";
		const path = `${directory}/${name}.rs`;
		paths.push(path);
		files.set(path, `// ${title}\n//\n${generated("//")}\n\n${packed.map((item) => item.text).join("")}`);
	}
	return paths;
}

/** The `include!` of each of `paths`, as written in a file in `from`. */
function includes(from: string, paths: readonly string[]): string {
	return paths.map((path) => `include!("${path.slice(from.length + 1)}");\n`).join("");
}

/** A module of its own made of the files its items are packed into, importing what they use. */
function moduleFiles(files: Map<string, string>, directory: string, title: string, items: readonly Item[], exported: ReadonlySet<string>): void {
	const packed = parts(files, directory, title, items);
	const defined = new Set(items.flatMap((item) => item.defines));
	const uses = imports(items.map((item) => item.text).join(""), defined, exported);
	files.set(`${directory}/mod.rs`, `//! ${title}\n//!\n${generated("//!")}\n\n${uses}${includes(directory, packed)}`);
}

/** The Rust a union's variant holds. */
function variantType(types: TypeMapper) {
	return (variant: Union["variants"][number]): string => types.map({ ...variant.type, nullable: false }, variant.position)?.rust ?? "JsValue";
}

/** The impl blocks of `owner`: a few functions each, then its constants, a few each. */
function implItems(owner: string, functions: readonly RustFunction[], constants: readonly string[]): Item[] {
	const items: Item[] = [];
	for (let start = 0; start < functions.length; start += IMPL_FUNCTIONS) {
		items.push({ text: renderImpl(owner, functions.slice(start, start + IMPL_FUNCTIONS), []), defines: [] });
	}
	for (let start = 0; start < constants.length; start += IMPL_CONSTANTS) {
		items.push({ text: renderImpl(owner, [], constants.slice(start, start + IMPL_CONSTANTS)), defines: [] });
	}
	return items;
}

export function rustFiles(plan: Plan, model: Model): Map<string, string> {
	const bySpec = new Map<string, Item[]>();
	const add = (spec: string, item: Item) => bySpec.set(spec, [...(bySpec.get(spec) ?? []), item]);
	for (const handle of plan.handles.values()) {
		const name = typeName(handle.idlName);
		add(handle.spec, { text: renderHandle({ idlName: handle.idlName, parent: handle.parent, docs: handle.docs, testable: handle.testable }), defines: [name] });
		const specs = new Set([...handle.functions.keys(), ...handle.constants.keys()]);
		for (const spec of specs) {
			const { functions, structs } = folded(name, handle.functions.get(spec) ?? []);
			for (const struct of structs) add(spec, { text: struct.text, defines: [struct.name] });
			for (const item of implItems(name, functions, handle.constants.get(spec) ?? [])) add(spec, item);
		}
	}
	// What the signatures name, and what that names in turn.
	const done = new Set<string>();
	/** The tokens a dictionary's field or an enumeration's value holds, which are written with them. */
	const tokensWritten = new Set<string>();
	let pending = [...plan.types.reached];
	while (pending.length > 0) {
		for (const name of pending) {
			done.add(name);
			const dictionary = model.dictionaries.get(name);
			if (dictionary !== undefined) {
				// A field through which the dictionary holds itself has no conversion: no value
				// of the platform is converted to a type of endless size.
				const fields = ownedFields(model, name).filter(({ field }) => !reaches(model, field.type, name, new Set())).flatMap(({ field, owner }) => {
					const mapped = plan.types.map(field.type, plan.types.fieldPosition(name));
					if (mapped === null) return [];
					const gate = plan.gates.get(`${owner}.${field.name}`);
					if (gate === undefined) return [{ idlName: field.name, rust: mapped.rust, required: field.required, ignored: false }];
					// An engine never reads a member it does not know: one nothing detects is handed
					// as it is, and has no effect there.
					if (gate.detect === null) return [{ idlName: field.name, rust: mapped.rust, required: false, ignored: true }];
					tokensWritten.add(gate.name);
					return [{ idlName: field.name, rust: `${WEB}::host::Detected<${WEB}::sys::features::${gate.name}, ${mapped.rust}>`, required: false, ignored: false }];
				});
				add(dictionary.spec, { text: renderDictionary({ idlName: name, fields }), defines: [typeName(name)] });
			}
			const enumeration = model.enums.get(name);
			if (enumeration !== undefined) {
				const tokens = new Map<string, string>();
				const values = enumeration.values.filter((value) => {
					const gate = plan.gates.get(`${name}.${value}`);
					if (gate === undefined) return true;
					if (gate.detect === null && !plan.types.givenEnums.has(name)) return false;
					tokens.set(value, gate.name);
					tokensWritten.add(gate.name);
					return true;
				});
				add(enumeration.spec, { text: renderEnumeration(name, values, tokens), defines: [typeName(name)] });
			}
		}
		pending = [...plan.types.reached].filter((name) => !done.has(name));
	}
	// A union holds a dictionary boxed: a dictionary is far larger than any other variant.
	const boxed = (variant: Union["variants"][number]) => model.dictionaries.has(variant.type.name ?? "");
	const unions: Item[] = [...plan.types.unions.values()].map((union) => ({ text: renderUnion(union, variantType(plan.types), boxed), defines: [union.name] }));
	const exceptions: Item[] = [
		...[...plan.exceptions.entries()].map(([name, exception]) => ({ text: renderException(exception, plan.types.interfaces), defines: [name] })),
		...[...plan.exceptionEnums.entries()].map(([name, list]) => ({ text: renderExceptions(name, list, plan.types.interfaces), defines: [name] })),
	];
	const events: Item[] = plan.events.map((event) => ({ text: renderEventTrait(event), defines: [event.name] }));
	const exported = new Set<string>([
		...[...bySpec.values()].flatMap((items) => items.flatMap((item) => item.defines)),
		...events.flatMap((item) => item.defines),
		...unions.flatMap((item) => item.defines),
		...exceptions.flatMap((item) => item.defines),
	]);
	const files = new Map<string, string>();
	// `sys` includes a file of each group of specs, by their first letter, which includes the
	// files of each spec in it: no one file lists too many.
	const groups = new Map<string, string[]>();
	for (const [spec, items] of [...bySpec.entries()].sort(([first], [second]) => codeUnitOrder(first, second))) {
		const group = `specs_${fileName(spec).charAt(0)}`;
		const paths = parts(files, `sys/${group}/${fileName(spec)}`, `What \`${spec}\` defines and adds to the platform's interfaces.`, items);
		groups.set(group, [...(groups.get(group) ?? []), ...paths]);
	}
	groups.set("unions", parts(files, "sys/unions", "The unions of the platform's types the bindings take and give.", unions));
	groups.set("exceptions", parts(files, "sys/exceptions", "The exceptions the platform's operations throw.", exceptions));
	groups.set("events", parts(files, "sys/events", "Listening to each event type, typed by the interface it is dispatched as.", events));
	for (const [group, paths] of groups) {
		files.set(`sys/${group}.rs`, `// The files of \`sys\` under \`${group}/\`.\n//\n${generated("//")}\n\n${includes("sys", paths)}`);
	}
	const namespaces: string[] = [];
	for (const [name, namespace] of plan.namespaces) {
		const module = fileName(name);
		namespaces.push(module);
		const { functions: free, structs } = folded(typeName(name), namespace.functions);
		const items: Item[] = structs.map((struct) => ({ text: struct.text, defines: [struct.name] }));
		for (let start = 0; start < free.length; start += IMPL_FUNCTIONS) {
			const functions = free.slice(start, start + IMPL_FUNCTIONS);
			items.push({ text: renderFree(functions), defines: functions.map((function_) => function_.name) });
		}
		moduleFiles(files, `sys/${module}`, `The namespace \`${name}\`.`, items, exported);
	}
	const defined = [...bySpec.values(), unions, exceptions, events].flatMap((items) => items.map((item) => item.text)).join("");
	files.set(
		"sys/mod.rs",
		`//! The platform's interfaces, dictionaries, enumerations and unions, and the exceptions its\n//! operations throw, from webref's WebIDL: what some engine ships of it.\n//!\n${generated("//!")}\n\n${imports(defined, exported, exported)}${namespaces.map((module) => `pub mod ${module};\n`).join("")}pub mod features;\n\n${[...groups.keys()].map((group) => `include!("${group}.rs");\n`).join("")}`,
	);
	const gated = [...plan.gates.values()].filter((gate) => tokensWritten.has(gate.name));
	for (const gate of gated) if (plan.features.has(gate.name)) throw new Error(`the token \`${gate.name}\` is a member's and a gate's`);
	const features: Item[] = [...plan.features.values(), ...gated].map((feature) => ({ text: renderFeature(feature), defines: [feature.name] }));
	moduleFiles(files, "sys/features", "The tokens of what not every engine ships, each from detecting it.", features, exported);
	return files;
}

/** Whether `type` names the dictionary `target`, through dictionaries, sequences and unions. */
function reaches(model: Model, type: IdlType, target: string, seen: Set<string>): boolean {
	if (type.parts.some((part) => reaches(model, part, target, seen))) return true;
	const name = type.name;
	if (name === null) return false;
	if (name === target) return true;
	const typedef = model.typedefs.get(name);
	if (typedef !== undefined) return reaches(model, typedef, target, seen);
	if (!model.dictionaries.has(name) || seen.has(name)) return false;
	seen.add(name);
	return dictionaryFields(model, name).some((field) => reaches(model, field.type, target, seen));
}

