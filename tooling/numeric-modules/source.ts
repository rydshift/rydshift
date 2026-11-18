// What the numeric module generators read of the runtime's sources, and how they write a member.
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

export const MIRROR = resolve(import.meta.dirname, "../../mirror/typescript/src");
export const INTEGER = resolve(MIRROR, "num/integer");
export const FLOAT = resolve(MIRROR, "num/float");

export interface Exported {
	name: string;
	takesState: boolean;
	parameters: string[];
	/** The parameter list, result type and body as written, for a function that is copied out. */
	source: { parameters: string[]; result: string; body: string };
	/** The functions of other modules it calls, by the module that holds each. */
	imports: Map<string, string>;
}
export function exportsOf(module: string, directory = INTEGER): Map<string, Exported> {
	const text = readFileSync(resolve(directory, `${module}.ts`), "utf8");
	const found = new Map<string, Exported>();
	const imports = new Map<string, string>();
	for (const match of text.matchAll(/^import \{([^}]*)\} from "\.\/([\w-]+)\.ts";/gm)) {
		for (const name of (match[1] ?? "").split(",")) imports.set(name.trim(), match[2] ?? "");
	}
	for (const match of text.matchAll(/^export function (\w+)(?:<[^(]*>)?\(([^)]*)\)(?:: ([^\n]*?))? \{\n([\s\S]*?)\n\}$/gm)) {
		const [, name, list, result, body] = match;
		const declaredParameters = splitOutside(list ?? "", ",");
		const parameters = declaredParameters.map((parameter) => parameter.slice(0, parameter.indexOf(":")).replace(/\?$/, "").trim());
		const first = parameters[0];
		if (name === undefined) continue;
		found.set(name, {
			name,
			takesState: first === "spec" || first === "single",
			parameters,
			source: { parameters: declaredParameters, result: result ?? "unknown", body: body ?? "" },
			imports,
		});
	}
	return found;
}

interface Parameter { name: string; type: string; optional: boolean }
export interface Method { name: string; parameters: Parameter[]; result: string }

/** `text` cut at each `separator` that is outside every bracket. */
function splitOutside(text: string, separator: string): string[] {
	const parts: string[] = [];
	let depth = 0;
	let start = 0;
	for (let index = 0; index < text.length; index += 1) {
		const character = text[index];
		// The `>` of an arrow is not a closing bracket.
		if (character === "=" && text[index + 1] === ">") {
			index += 1;
			continue;
		}
		if (character === "(" || character === "[" || character === "{" || character === "<") depth += 1;
		else if (character === ")" || character === "]" || character === "}" || character === ">") depth -= 1;
		else if (character === separator && depth === 0) {
			parts.push(text.slice(start, index));
			start = index + 1;
		}
	}
	parts.push(text.slice(start));
	return parts.map((part) => part.trim()).filter((part) => part !== "");
}

/** The methods and properties of a namespace's interface, in declaration order. */
export function namespaceMembers(file: string, name: string): { methods: Method[]; properties: string[] } {
	const text = readFileSync(resolve(MIRROR, file), "utf8");
	const start = text.indexOf(`export interface ${name}`);
	const open = text.indexOf("{", start);
	let depth = 0;
	let end = open;
	for (let index = open; index < text.length; index += 1) {
		const character = text[index];
		if (character === "{") depth += 1;
		if (character === "}") {
			depth -= 1;
			if (depth === 0) {
				end = index;
				break;
			}
		}
	}
	const methods: Method[] = [];
	const properties: string[] = [];
	const body = text.slice(open + 1, end).replaceAll(/\/\*[\s\S]*?\*\/|\/\/[^\n]*/g, "");
	for (const member of splitOutside(body, ";")) {
		const method = member.match(/^(\w+)\(/);
		if (method?.[1] !== undefined) {
			// The parameter list ends at the parenthesis that closes the one after the name.
			let nesting = 0;
			let close = method[0].length - 1;
			for (let index = close; index < member.length; index += 1) {
				if (member[index] === "(") nesting += 1;
				if (member[index] === ")") {
					nesting -= 1;
					if (nesting === 0) {
						close = index;
						break;
					}
				}
			}
			const parameters = splitOutside(member.slice(method[0].length, close), ",").map((parameter): Parameter => {
				const colon = parameter.indexOf(":");
				const declared = parameter.slice(0, colon).trim();
				return { name: declared.replace(/\?$/, ""), type: parameter.slice(colon + 1).trim().replaceAll(/\s+/g, " "), optional: declared.endsWith("?") };
			});
			const result = member.slice(close + 1).replace(/^\s*:/, "").trim().replaceAll(/\s+/g, " ");
			methods.push({ name: method[1], parameters, result });
			continue;
		}
		const property = member.match(/^(?:readonly\s+)?(\w+)\s*:/);
		if (property?.[1] !== undefined) properties.push(property[1]);
	}
	return { methods, properties };
}

/** Types a member's signature can name, by the module that declares them, as a namespace module of either family reads it. */
const SIGNATURE_TYPES = new Map(Object.entries({
	Result: "../../../result/index.ts",
	Ordering: "../../../cmp/index.ts",
	ParseIntError: "../errors.ts",
	TryFromIntError: "../errors.ts",
	ParseFloatError: "../parse.ts",
	Integer: "../spec.ts",
	CastSourceKind: "../types.ts",
	Location: "../../../lang/location.ts",
}));

/** A member as a function of the module: `call` is the expression it returns. */
export function declared(method: Method, value: string, call: string): string {
	const concrete = (type: string): string => type.replaceAll(/\b(T|Bits)\b/g, value);
	const parameters = method.parameters.map((parameter) => `${parameter.name}${parameter.optional ? "?" : ""}: ${concrete(parameter.type)}`);
	const head = `export function ${method.name}(${parameters.join(", ")}): ${concrete(method.result)}`;
	const line = `${head} { return ${call}; }`;
	return line.length <= 140 ? line : `${head} {\n\treturn ${call};\n}`;
}

/** Import lines for the types the emitted signatures name, and the type of the namespace itself. */
export function signatureImports(lines: string[], namespace: string): string[] {
	const body = lines.join("\n");
	const byModule = new Map<string, string[]>([["../types.ts", [namespace]]]);
	for (const [name, module] of SIGNATURE_TYPES) {
		if (!new RegExp(`\\b${name}\\b`).test(body)) continue;
		byModule.set(module, [...(byModule.get(module) ?? []), name]);
	}
	return [...byModule].sort(([left], [right]) => left.localeCompare(right)).map(([module, names]) => `import type { ${names.sort().join(", ")} } from "${module}";`);
}

export const pascal = (kind: string): string => kind.charAt(0).toUpperCase() + kind.slice(1);

/** An import of `names` from `module`, wrapped to the width of the page. */
export function importOf(names: string[], module: string): string {
	const rows: string[] = [];
	let row = "";
	for (const name of names) {
		if (row !== "" && row.length + name.length + 2 > 100) {
			rows.push(row);
			row = "";
		}
		row = row === "" ? name : `${row}, ${name}`;
	}
	if (row !== "") rows.push(row);
	return `import {\n${rows.map((line) => `\t${line},`).join("\n")}\n} from "${module}";`;
}
