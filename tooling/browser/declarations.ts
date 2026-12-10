// The TypeScript declarations of what the bindings call, from the same IDL: every interface the
// bindings name with the members they call, each constructor and namespace on the scopes that
// expose it, and `Constructors`, by which the runtime tells what interface an object is of. The
// type-check of generated code checks against exactly these.
import type { Argument, Member } from "./idl.ts";
import { ancestors, dictionaryFields, type Model } from "./model.ts";
import { typeName } from "../bindings/names.ts";
import type { Plan, ScopeSet } from "./plan.ts";
import type { TypeMapper } from "./types.ts";
import { codeUnitOrder } from "../bindings/order.ts";

const FILE_LINES = 400;

/** The properties an interface of a long list holds before the list goes on in the next. */
const LIST_PART = 300;

/** The errors of ECMAScript's a binding may tell an exception by. */
const ERRORS = ["EvalError", "RangeError", "ReferenceError", "SyntaxError", "TypeError", "URIError"];

/** Names a parameter cannot take in a module, which is strict code. */
const RESERVED = new Set([
	"arguments", "await", "break", "case", "catch", "class", "const", "continue", "debugger", "default", "delete", "do",
	"else", "enum", "eval", "export", "extends", "finally", "for", "function", "if", "implements", "import", "in",
	"instanceof", "interface", "let", "new", "package", "private", "protected", "public", "return", "static", "super",
	"switch", "this", "throw", "try", "typeof", "var", "void", "while", "with", "yield",
]);

type Declaration = { readonly text: string; readonly defines: readonly string[] };

function safe(name: string): string {
	return RESERVED.has(name) ? `${name}_` : name;
}

function parenthesised(ts: string): string {
	return ts.includes(" ") ? `(${ts})` : ts;
}

function property(name: string): string {
	return /^[A-Za-z_$][\w$]*$/.test(name) ? name : JSON.stringify(name);
}

/** A namespace's interface: `ConsoleNamespace`. */
function namespaceType(name: string): string {
	return `${typeName(name)}Namespace`;
}

/** The parameters of a signature. After an optional one, every one is, as TypeScript has it. */
function argumentList(types: TypeMapper, list: readonly Argument[]): string | null {
	const parts: string[] = [];
	let optional = false;
	for (const argument of list) {
		const mapped = types.map(argument.type, "argument");
		if (mapped === null) return null;
		optional ||= argument.optional;
		if (argument.variadic) parts.push(`...${safe(argument.name)}: ${parenthesised(mapped.ts)}[]`);
		else parts.push(`${safe(argument.name)}${optional ? "?" : ""}: ${mapped.ts}`);
	}
	return parts.join(", ");
}

/** A member, and whether an engine may lack it: one with a feature's token of its own. */
type Declared = { readonly member: Member; readonly optional: boolean; readonly promiseWhereShipped: boolean };

/**
 * Each member's signatures, by its name: the instance's, or the constructor's for statics. A
 * name is optional where every member of it is: TypeScript takes one for all its overloads.
 */
function memberSignatures(types: TypeMapper, members: readonly Declared[], statics: boolean): Map<string, string[]> {
	const signatures = new Map<string, string[]>();
	const optional = new Map<string, boolean>();
	for (const { member, optional: absent } of members) {
		if ((member.kind === "attribute" || member.kind === "operation") && member.isStatic === statics) {
			optional.set(member.name, (optional.get(member.name) ?? true) && absent);
		}
	}
	const add = (name: string, line: string) => signatures.set(name, [...(signatures.get(name) ?? []), line]);
	for (const { member, promiseWhereShipped } of members) {
		if (member.kind === "attribute" && member.isStatic === statics) {
			const mapped = types.map(member.type, "result");
			const mark = optional.get(member.name) === true ? "?" : "";
			if (mapped !== null) add(member.name, `\t${member.readonly ? "readonly " : ""}${property(member.name)}${mark}: ${mapped.ts};`);
		} else if (member.kind === "operation" && member.isStatic === statics && member.name !== "") {
			const result = types.map(member.type, "result");
			const parameters = argumentList(types, member.arguments);
			const mark = optional.get(member.name) === true ? "?" : "";
			if (result !== null && parameters !== null) {
				// What an engine that predates the promise gives: nothing, as its `lib.dom` says.
				const returned = promiseWhereShipped ? `${result.ts} | void` : result.ts;
				add(member.name, `\t${property(member.name)}${mark}(${parameters}): ${returned};`);
			}
		}
	}
	return signatures;
}

function constructorLines(types: TypeMapper, name: string, members: readonly Member[]): string[] {
	return members.flatMap((member) => {
		if (member.kind !== "constructor") return [];
		const parameters = argumentList(types, member.arguments);
		return parameters === null ? [] : [`\tnew (${parameters}): ${name};`];
	});
}

function enumerationType(values: readonly string[]): string {
	return values.length === 0 ? "never" : values.map((value) => JSON.stringify(value)).join(" | ");
}


/** An interface of a list of properties, in parts that each stay short: `Name0`, `Name1`. */
function listInterface(name: string, doc: string, lines: readonly string[]): Declaration[] {
	const parts: Declaration[] = [];
	for (let start = 0; start < lines.length; start += LIST_PART) {
		const part = `${name}${parts.length}`;
		parts.push({ text: `export interface ${part} {\n${lines.slice(start, start + LIST_PART).join("\n")}\n}\n\n`, defines: [part] });
	}
	const extending = parts.length === 0 ? "" : ` extends ${parts.flatMap((part) => part.defines).join(", ")}`;
	return [...parts, { text: `/** ${doc} */\nexport interface ${name}${extending} {}\n\n`, defines: [name] }];
}

/**
 * The constructors and namespaces a scope exposes. Each is optional: TypeScript's own library
 * declares them as globals and not as members of a scope's interface, so its `Window` is one of
 * the bindings' only without them, and generated code reaches each through the runtime.
 */
function scopeMembers(plan: Plan, include: (set: ScopeSet) => boolean): string[] {
	const lines: string[] = [];
	for (const handle of plan.handles.values()) {
		if (handle.idlName !== "Global" && include(handle.scopes)) lines.push(`\treadonly ${handle.idlName}?: ${handle.idlName}Constructor;`);
	}
	for (const [name, namespace] of plan.namespaces) if (include(namespace.scopes)) lines.push(`\treadonly ${property(name)}?: ${namespaceType(name)};`);
	return lines;
}

/** Every declaration, in the order they are written. */
function declarations(plan: Plan, model: Model): Declaration[] {
	const types = plan.types;
	const items: Declaration[] = [];
	const instances = new Map<string, Map<string, string[]>>();
	for (const handle of plan.handles.values()) instances.set(handle.idlName, memberSignatures(types, handle.members, false));
	for (const handle of plan.handles.values()) {
		const name = handle.idlName;
		const own = instances.get(name) ?? new Map();
		const parent = model.interfaces.get(name)?.inherits ?? null;
		// A member an interface declares again with another type is left out of what it takes
		// from the interface it inherits from: TypeScript takes one type for a name.
		const changed = [...own.entries()].filter(([member, lines]) =>
			ancestors(model, name).some((ancestor) => {
				const inherited = instances.get(ancestor.name)?.get(member);
				return inherited !== undefined && inherited.join() !== lines.join();
			}),
		).map(([member]) => JSON.stringify(member));
		const inherited = parent === null ? null : changed.length === 0 ? parent : `Omit<${parent}, ${changed.join(" | ")}>`;
		// A global scope has, beside its members, the constructors and namespaces exposed there.
		const scope = name === "Window" ? "WindowScope" : name === "WorkerGlobalScope" ? "WorkerScope" : name === "Global" ? "GlobalScope" : null;
		const parents = [inherited, scope].filter((entry) => entry !== null);
		const extending = parents.length === 0 ? "" : ` extends ${parents.join(", ")}`;
		let text = `export interface ${name}${extending} {\n${[...own.values()].flat().join("\n")}\n}\n\n`;
		if (name !== "Global") {
			const statics = [
				...constructorLines(types, name, handle.members.map((owned) => owned.member)),
				`\treadonly prototype: ${name};`,
				...[...memberSignatures(types, handle.members, true).values()].flat(),
			];
			text += `export interface ${name}Constructor extends Function {\n${statics.join("\n")}\n}\n\n`;
		}
		items.push({ text, defines: name === "Global" ? [name] : [name, `${name}Constructor`] });
	}
	for (const [name, namespace] of plan.namespaces) {
		const members = namespace.members.map((member) => ({
			member: member.kind === "operation" || member.kind === "attribute" ? { ...member, isStatic: false } : member,
			optional: false,
			promiseWhereShipped: false,
		}));
		items.push({ text: `export interface ${namespaceType(name)} {\n${[...memberSignatures(types, members, false).values()].flat().join("\n")}\n}\n\n`, defines: [namespaceType(name)] });
	}
	// The dictionaries and enumerations the signatures name, and what their fields name in turn.
	const written = new Set<string>();
	let pending = [...types.reached];
	while (pending.length > 0) {
		for (const name of pending.sort()) {
			written.add(name);
			const enumeration = model.enums.get(name);
			if (enumeration !== undefined) {
				items.push({ text: `export type ${name} = ${enumerationType(enumeration.values)};\n\n`, defines: [name] });
				continue;
			}
			const fields = dictionaryFields(model, name).flatMap((field) => {
				const mapped = types.map(field.type, types.fieldPosition(name));
				return mapped === null ? [] : [`\t${property(field.name)}${field.required ? "" : "?"}: ${mapped.ts};`];
			});
			items.push({ text: `export interface ${name} {\n${fields.join("\n")}\n}\n\n`, defines: [name] });
		}
		pending = [...types.reached].filter((name) => !written.has(name));
	}
	const constructors = [
		...[...plan.handles.values()].filter((handle) => handle.idlName !== "Global").map((handle) => `\treadonly ${handle.idlName}: ${handle.idlName}Constructor;`),
		...ERRORS.map((error) => `\treadonly ${error}: ${error}Constructor;`),
	];
	items.push(
		...listInterface("WindowScope", "What a window has beside its interface's members: the constructors and namespaces exposed in windows.", scopeMembers(plan, (set) => set.window)),
		...listInterface("WorkerScope", "What a worker's global has beside its interface's members.", scopeMembers(plan, (set) => set.worker)),
		...listInterface("GlobalScope", "What every global scope has: the constructors and namespaces exposed in windows and workers.", scopeMembers(plan, (set) => set.window && set.worker)),
		...listInterface("Constructors", "Every constructor the bindings tell objects by, which a scope has where it exposes the interface.", constructors),
	);
	return items;
}

function referenced(text: string, defined: ReadonlySet<string>, owners: ReadonlyMap<string, string>, file: string, prefix: string): string {
	const byFile = new Map<string, string[]>();
	for (const name of new Set(text.replace(/\/\*\*[\s\S]*?\*\//g, "").match(/\b[A-Z][A-Za-z0-9_]*\b/g) ?? [])) {
		const owner = owners.get(name);
		if (owner === undefined || owner === file || defined.has(name)) continue;
		byFile.set(owner, [...(byFile.get(owner) ?? []), name]);
	}
	return [...byFile.entries()]
		.sort(([first], [second]) => codeUnitOrder(first, second))
		.map(([owner, names]) => `import type { ${names.sort().join(", ")} } from "${prefix}${owner}.ts";\n`)
		.join("");
}

/** The files of `globals/`, and `globals.ts`, which gathers them. */
export function declarationFiles(plan: Plan, model: Model): Map<string, string> {
	const files: { name: string; items: Declaration[] }[] = [];
	let lines = 0;
	for (const item of declarations(plan, model)) {
		const count = item.text.split("\n").length;
		const last = files.at(-1);
		if (last === undefined || lines + count > FILE_LINES) {
			files.push({ name: `part-${String(files.length).padStart(3, "0")}`, items: [item] });
			lines = count;
		} else {
			last.items.push(item);
			lines += count;
		}
	}
	const owners = new Map<string, string>();
	for (const file of files) for (const item of file.items) for (const name of item.defines) owners.set(name, file.name);
	const output = new Map<string, string>();
	const header = "// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.\n";
	for (const file of files) {
		const text = file.items.map((item) => item.text).join("");
		const defined = new Set(file.items.flatMap((item) => item.defines));
		const imports = referenced(text, defined, owners, file.name, "./");
		const base = /\bHostFunction\b/.test(text) ? 'import type { HostFunction } from "../globals.ts";\n' : "";
		output.set(`globals/${file.name}.ts`, `${header}${base}${imports}\n${text}`);
	}
	const host = `/** The platform's global object: what every scope has, and the globals the bindings read. */\nexport type Host = Global & Partial<Constructors> & {\n\treadonly window?: Window;\n\treadonly globalThis: Global;\n};\n`;
	const imports = referenced(host, new Set(), owners, "", "./globals/");
	const gathered = files.map((file) => `export type * from "./globals/${file.name}.ts";\n`).join("");
	output.set(
		"globals.ts",
		`// The platform's types, as the WebIDL the bindings are generated from declares them.\n${header}${imports}\n${gathered}\n/** A function of the platform's, which a callback it gives is. */\nexport type HostFunction = (...args: never[]) => unknown;\n\n${host}`,
	);
	return output;
}
