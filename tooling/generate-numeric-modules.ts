// Writes one module per numeric type into the runtime, `src/num/integer/namespaces/<kind>.ts` and
// `src/num/float/namespaces/<kind>.ts`: each binds the members of the namespace to the functions
// that implement them for that type, so a bundler keeps only the members a program calls.
// usage: node tooling/generate-numeric-modules.ts
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";

const MIRROR = resolve(import.meta.dirname, "../mirror/typescript/src");
const INTEGER = resolve(MIRROR, "num/integer");
const FLOAT = resolve(MIRROR, "num/float");

type Representation = "narrow" | "pointer" | "big";
interface Kind { kind: string; bits: number; signed: boolean; representation: Representation }
const KINDS: Kind[] = [
	{ kind: "i8", bits: 8, signed: true, representation: "narrow" },
	{ kind: "i16", bits: 16, signed: true, representation: "narrow" },
	{ kind: "i32", bits: 32, signed: true, representation: "narrow" },
	{ kind: "i64", bits: 64, signed: true, representation: "big" },
	{ kind: "i128", bits: 128, signed: true, representation: "big" },
	{ kind: "isize", bits: 64, signed: true, representation: "pointer" },
	{ kind: "u8", bits: 8, signed: false, representation: "narrow" },
	{ kind: "u16", bits: 16, signed: false, representation: "narrow" },
	{ kind: "u32", bits: 32, signed: false, representation: "narrow" },
	{ kind: "u64", bits: 64, signed: false, representation: "big" },
	{ kind: "u128", bits: 128, signed: false, representation: "big" },
	{ kind: "usize", bits: 64, signed: false, representation: "pointer" },
];

/** The modules of functions over any integer state, searched in this order. */
const GENERAL_MODULES = ["basic", "variants", "bits", "utility", "representation"];
/** Members whose function has another name than the member. */
const RENAMED = new Map([["fromStrRadix", "parse"]]);
/** Members that are a record built once from the state, by the function that builds it. */
const RECORDS = new Map(Object.entries({
	PartialEq: "partialEq",
	PartialOrd: "partialOrdRecord",
	Ord: "ord",
	Hash: "hash",
	Clone: "cloneRecord",
	Default: "defaultRecord",
	Display: "display",
	Debug: "display",
	LowerHex: "lowerHex",
	UpperHex: "upperHex",
	Octal: "octal",
	Binary: "binary",
	LowerExp: "lowerExpRecord",
	UpperExp: "upperExpRecord",
}));
/** Operator trait records: the trait's method name and the member it is. */
const OPERATORS = new Map<string, [string, string]>(Object.entries({
	Add: ["add", "add"],
	Sub: ["sub", "sub"],
	Mul: ["mul", "mul"],
	Div: ["div", "div"],
	Rem: ["rem", "rem"],
	Neg: ["neg", "neg"],
	Not: ["not", "not"],
	BitAnd: ["bitand", "bitAnd"],
	BitOr: ["bitor", "bitOr"],
	BitXor: ["bitxor", "bitXor"],
	Shl: ["shl", "shl"],
	Shr: ["shr", "shr"],
}));
/** The bigint fast paths of these exist for signed types only. */
const BIG_SIGNED_ONLY = new Set(["add", "sub", "mul", "div", "rem", "neg"]);

interface Exported {
	name: string;
	takesState: boolean;
	parameters: string[];
	/** The parameter list, result type and body as written, for a function that is copied out. */
	source: { parameters: string[]; result: string; body: string };
	/** The functions of other modules it calls, by the module that holds each. */
	imports: Map<string, string>;
}
function exportsOf(module: string, directory = INTEGER): Map<string, Exported> {
	const text = readFileSync(resolve(directory, `${module}.ts`), "utf8");
	const found = new Map<string, Exported>();
	const imports = new Map<string, string>();
	for (const match of text.matchAll(/^import \{([^}]*)\} from "\.\/(\w+)\.ts";/gm)) {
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
const general = new Map(GENERAL_MODULES.map((module) => [module, exportsOf(module)]));
const fast = new Map((["narrow", "pointer", "big"] satisfies Representation[]).map((module) => [module, exportsOf(module)]));

interface Parameter { name: string; type: string; optional: boolean }
interface Method { name: string; parameters: Parameter[]; result: string }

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
function namespaceMembers(file: string, name: string): { methods: Method[]; properties: string[] } {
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
}));

/** A member as a function of the module: `call` is the expression it returns. */
function declared(method: Method, value: string, call: string): string {
	const concrete = (type: string): string => type.replaceAll(/\b(T|Bits)\b/g, value);
	const parameters = method.parameters.map((parameter) => `${parameter.name}${parameter.optional ? "?" : ""}: ${concrete(parameter.type)}`);
	const head = `export function ${method.name}(${parameters.join(", ")}): ${concrete(method.result)}`;
	const line = `${head} { return ${call}; }`;
	return line.length <= 140 ? line : `${head} {\n\treturn ${call};\n}`;
}

/** Import lines for the types the emitted signatures name, and the type of the namespace itself. */
function signatureImports(lines: string[], namespace: string): string[] {
	const body = lines.join("\n");
	const byModule = new Map<string, string[]>([["../types.ts", [namespace]]]);
	for (const [name, module] of SIGNATURE_TYPES) {
		if (!new RegExp(`\\b${name}\\b`).test(body)) continue;
		byModule.set(module, [...(byModule.get(module) ?? []), name]);
	}
	return [...byModule].sort(([left], [right]) => left.localeCompare(right)).map(([module, names]) => `import type { ${names.sort().join(", ")} } from "${module}";`);
}

const pascal = (kind: string): string => kind.charAt(0).toUpperCase() + kind.slice(1);

/** An import of `names` from `module`, wrapped to the width of the page. */
function importOf(names: string[], module: string): string {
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

function literal(value: bigint, kind: Kind): string {
	if (kind.representation === "big") return `${value}n`;
	if (kind.representation === "pointer") {
		// A pointer-sized bound is the nearest number, a power of two.
		if (value === 0n) return "0";
		return value < 0n ? "-(2 ** 63)" : kind.signed ? "2 ** 63" : "2 ** 64";
	}
	return String(value);
}

const { methods, properties } = namespaceMembers("num/integer/types.ts", "IntegerNamespace");

for (const kind of KINDS) {
	const value = kind.representation === "big" ? "bigint" : "number";
	const imports = new Map<string, Set<string>>();
	const use = (module: string, specifier: string): void => {
		const names = imports.get(module) ?? new Set<string>();
		names.add(specifier);
		imports.set(module, names);
	};
	const taken = new Set([...methods.map((method) => method.name), ...properties]);
	const namesOf = (method: Method): string[] => method.parameters.map((parameter) => parameter.name);
	/** The local name of a general function, aliased when a member of the namespace has its name. */
	const generalName = (module: string, name: string): string => {
		if (!taken.has(name)) {
			use(module, name);
			return name;
		}
		const alias = `general${pascal(name)}`;
		use(module, `${name} as ${alias}`);
		return alias;
	};
	const findGeneral = (name: string): { module: string; exported: Exported } => {
		for (const module of GENERAL_MODULES) {
			const exported = general.get(module)?.get(name);
			if (exported !== undefined) return { module, exported };
		}
		throw new Error(`no function \`${name}\` implements a member of ${kind.kind}`);
	};
	const findFast = (member: string): Exported | null => {
		const available = fast.get(kind.representation);
		if (available === undefined) return null;
		const tag = pascal(kind.representation);
		const width = kind.bits === 32 ? (kind.signed ? "I32" : "U32") : "Small";
		const signedness = kind.signed ? "Signed" : "Unsigned";
		if (kind.representation === "big" && BIG_SIGNED_ONLY.has(member) && !kind.signed) return null;
		for (const candidate of [`${member}${tag}${width}`, `${member}${tag}${signedness}`, `${member}${tag}`]) {
			const exported = available.get(candidate);
			if (exported !== undefined) return exported;
		}
		return null;
	};

	const lines: string[] = [];
	const minimum = kind.signed ? -(1n << BigInt(kind.bits - 1)) : 0n;
	const maximum = kind.signed ? (1n << BigInt(kind.bits - 1)) - 1n : (1n << BigInt(kind.bits)) - 1n;
	const big = kind.representation === "big";
	/** What a fast path reads of its type, as source text. */
	const constants = new Map(Object.entries({
		bits: String(kind.bits),
		bitsWide: `${kind.bits}n`,
		signed: String(kind.signed),
		shift: String(32 - kind.bits),
		// A bigint bound is a constant of the module: written in place, a negative one would be
		// negated again every time the comparison ran.
		minimum: big ? "MINIMUM" : String(minimum),
		maximum: big ? "MAXIMUM" : String(maximum),
		safeMinimum: kind.signed ? "Number.MIN_SAFE_INTEGER" : "0",
		safeMaximum: "Number.MAX_SAFE_INTEGER",
	}));
	const data = new Map(Object.entries({
		MIN: literal(minimum, kind),
		MAX: literal(maximum, kind),
		BITS: String(kind.bits),
		kind: JSON.stringify(kind.kind),
		signed: String(kind.signed),
		sumIdentity: kind.representation === "big" ? "0n" : "0",
		productIdentity: kind.representation === "big" ? "1n" : "1",
	}));

	for (const method of methods) {
		const fastPath = findFast(method.name);
		if (fastPath !== null) {
			// A fast path is copied out with the constants of the type written in, so the member
			// is the arithmetic itself and not a call on to it.
			const own = fastPath.source.parameters.slice(fastPath.parameters.length - method.parameters.length);
			let body = fastPath.source.body;
			for (const parameter of fastPath.parameters.slice(0, fastPath.parameters.length - method.parameters.length)) {
				if (parameter === "spec") continue;
				const constant = constants.get(parameter);
				if (constant === undefined) throw new Error(`${kind.kind}: \`${fastPath.name}\` takes an unknown constant \`${parameter}\``);
				body = body.replaceAll(new RegExp(`\\b${parameter}\\b`, "g"), constant.startsWith("-") ? `(${constant})` : constant);
			}
			// What it falls back on is the general function, which a member of the same name hides.
			for (const [name, module] of fastPath.imports) {
				if (!new RegExp(`\\b${name}\\(spec\\b`).test(body)) continue;
				body = body.replaceAll(new RegExp(`\\b${name}\\(spec\\b`, "g"), `${generalName(module, name)}(STATE`);
			}
			if (/\bspec\b/.test(body)) throw new Error(`${kind.kind}: \`${fastPath.name}\` still reads the state after it was copied out`);
			lines.push(`export function ${method.name}(${own.join(", ")}): ${fastPath.source.result} {\n${body.replaceAll(/^(?: {2})+/gm, (indent) => "\t".repeat(indent.length / 2))}\n}`);
			continue;
		}
		const { module, exported } = findGeneral(RENAMED.get(method.name) ?? method.name);
		const local = generalName(module, exported.name);
		lines.push(declared(method, value, `${local}(${[...(exported.takesState ? ["STATE"] : []), ...namesOf(method)].join(", ")})`));
	}
	for (const property of properties) {
		const constant = data.get(property);
		const operator = OPERATORS.get(property);
		const record = RECORDS.get(property);
		if (constant !== undefined) lines.push(`export const ${property}: Members["${property}"] = ${constant};`);
		else if (operator !== undefined) {
			const [method, member] = operator;
			lines.push(`export const ${property}: Members["${property}"] = { ${method === member ? method : `${method}: ${member}`} };`);
		} else if (record !== undefined) {
			const { module, exported } = findGeneral(record);
			const local = generalName(module, exported.name);
			lines.push(`export const ${property}: Members["${property}"] = /* @__PURE__ */ ${local}(${exported.takesState ? "STATE" : ""});`);
		} else throw new Error(`${kind.kind}: no rule for the member \`${property}\``);
	}

	const constructor = kind.representation === "narrow"
		? `numberState("${kind.kind}", ${kind.bits}, ${kind.signed})`
		: kind.representation === "pointer"
		? `pointerState("${kind.kind}", ${kind.signed})`
		: `bigintState("${kind.kind}", ${kind.bits}, ${kind.signed})`;
	use("state", constructor.slice(0, constructor.indexOf("(")));
	const importLines = [...imports]
		.sort(([left], [right]) => left.localeCompare(right))
		.map(([module, names]) => importOf([...names].sort(), `../${module}.ts`));
	const text = [
		`// Generated by tooling/generate-numeric-modules.ts. The \`${pascal(kind.kind)}\` namespace as a module.`,
		...signatureImports(lines, "IntegerNamespace"),
		...importLines,
		"",
		`type Members = IntegerNamespace<${value}>;`,
		`const STATE = /* @__PURE__ */ ${constructor};`,
		...(big ? [`const MINIMUM = ${minimum}n;`, `const MAXIMUM = ${maximum}n;`] : []),
		"",
		...lines,
		"",
	].join("\n");
	writeFileSync(resolve(INTEGER, `namespaces/${kind.kind}.ts`), text);
}
console.log(`wrote ${KINDS.length} integer modules`);

// ---- floats --------------------------------------------------------------------------------

/** The math functions: the member, the module of the port that holds it, and its two names. */
const FLOAT_MATH: [member: string, module: string, double: string, single: string][] = [
	["cbrt", "cbrt", "cbrt", "cbrtf"],
	["powi", "powi", "powi", "powif"],
	["powf", "pow", "pow", "powf"],
	["exp", "exp", "exp", "expf"],
	["exp2", "exp2", "exp2", "exp2f"],
	["expM1", "exp-m1", "expm1", "expm1f"],
	["ln", "log", "log", "logf"],
	["ln1p", "log", "log1p", "log1pf"],
	["log", "log", "logBase", "logBasef"],
	["log10", "log-base", "log10", "log10f"],
	["log2", "log-base", "log2", "log2f"],
	["sin", "trig", "sin", "sinf"],
	["cos", "trig", "cos", "cosf"],
	["tan", "trig", "tan", "tanf"],
	["sinCos", "trig", "sincos", "sincosf"],
	["asin", "inverse-trig", "asin", "asinf"],
	["acos", "inverse-trig", "acos", "acosf"],
	["atan", "atan", "atan", "atanf"],
	["atan2", "atan", "atan2", "atan2f"],
	["sinh", "hyperbolic", "sinh", "sinhf"],
	["cosh", "hyperbolic", "cosh", "coshf"],
	["tanh", "hyperbolic", "tanh", "tanhf"],
	["asinh", "inverse-hyperbolic", "asinh", "asinhf"],
	["acosh", "inverse-hyperbolic", "acosh", "acoshf"],
	["atanh", "inverse-hyperbolic", "atanh", "atanhf"],
	["mulAdd", "fma", "fma", "fmaf"],
	["hypot", "hypot", "hypot", "hypotf"],
];
/** Members that are a function of the language itself. */
const FLOAT_BUILTINS = new Map([["isNan", "Number.isNaN"], ["isFinite", "Number.isFinite"]]);
/** Members that are a record, by the call that builds it; `SINGLE` stands for the kind. */
const FLOAT_RECORDS = new Map(Object.entries({
	PartialEq: "partialEqRecord()",
	PartialOrd: "partialOrdRecord()",
	Hash: "hashRecord(SINGLE)",
	Clone: "cloneRecord()",
	Default: "defaultRecord()",
	Display: "displayRecord(SINGLE)",
	Debug: "debugRecord(SINGLE)",
	LowerHex: "lowerHexRecord(SINGLE)",
	UpperHex: "upperHexRecord(SINGLE)",
	Binary: "binaryRecord(SINGLE)",
	LowerExp: "expRecord(SINGLE, false)",
	UpperExp: "expRecord(SINGLE, true)",
}));
const FLOAT_OPERATORS = ["Add", "Sub", "Mul", "Div", "Rem", "Neg"];
/** The constants of each kind, as `[f32, f64]`. */
const FLOAT_CONSTANTS = new Map<string, [string, string]>(Object.entries({
	RADIX: ["2", "2"],
	MANTISSA_DIGITS: ["24", "53"],
	DIGITS: ["6", "15"],
	EPSILON: ["1.1920928955078125e-7", "Number.EPSILON"],
	MIN: ["-3.4028234663852886e38", "-Number.MAX_VALUE"],
	MIN_POSITIVE: ["1.1754943508222875e-38", "2.2250738585072014e-308"],
	MAX: ["3.4028234663852886e38", "Number.MAX_VALUE"],
	MIN_EXP: ["-125", "-1021"],
	MAX_EXP: ["128", "1024"],
	MIN_10_EXP: ["-37", "-307"],
	MAX_10_EXP: ["38", "308"],
	NAN: ["Number.NaN", "Number.NaN"],
	INFINITY: ["Infinity", "Infinity"],
	NEG_INFINITY: ["-Infinity", "-Infinity"],
	sumIdentity: ["-0", "-0"],
	productIdentity: ["1", "1"],
}));

const floatGeneral = exportsOf("general", FLOAT);
const floatMembers = namespaceMembers("num/float/types.ts", "FloatNamespace");
const mathOf = new Map(FLOAT_MATH.map(([member, module, double, single]) => [member, { module, double, single }]));

for (const single of [true, false]) {
	const kind = single ? "f32" : "f64";
	const taken = new Set([...floatMembers.methods.map((method) => method.name), ...floatMembers.properties]);
	const used = new Set<string>();
	const local = (name: string): string => {
		if (!taken.has(name)) {
			used.add(name);
			return name;
		}
		const alias = `general${pascal(name)}`;
		used.add(`${name} as ${alias}`);
		return alias;
	};
	const reexports = new Map<string, string[]>();
	const lines: string[] = [];
	for (const method of floatMembers.methods) {
		const math = mathOf.get(method.name);
		if (math !== undefined) {
			const name = single ? math.single : math.double;
			const list = reexports.get(math.module) ?? [];
			list.push(name === method.name ? name : `${name} as ${method.name}`);
			reexports.set(math.module, list);
			continue;
		}
		const names = method.parameters.map((parameter) => parameter.name);
		const bits = single ? "number" : "bigint";
		const builtin = FLOAT_BUILTINS.get(method.name);
		if (builtin !== undefined) {
			lines.push(declared(method, bits, `${builtin}(${names.join(", ")})`));
			continue;
		}
		const specific = floatGeneral.get(`${method.name}${pascal(kind)}`);
		const exported = specific ?? floatGeneral.get(method.name);
		if (exported === undefined) throw new Error(`${kind}: no function implements \`${method.name}\``);
		const state = exported.takesState ? [String(single)] : [];
		lines.push(declared(method, bits, `${local(exported.name)}(${[...state, ...names].join(", ")})`));
	}
	for (const property of floatMembers.properties) {
		const constant = FLOAT_CONSTANTS.get(property);
		const record = FLOAT_RECORDS.get(property);
		if (constant !== undefined) lines.push(`export const ${property}: Members["${property}"] = ${constant[single ? 0 : 1]};`);
		else if (FLOAT_OPERATORS.includes(property)) lines.push(`export const ${property}: Members["${property}"] = { ${property.toLowerCase()} };`);
		else if (record !== undefined) {
			const name = record.slice(0, record.indexOf("("));
			lines.push(`export const ${property}: Members["${property}"] = /* @__PURE__ */ ${local(name)}${record.slice(name.length).replace("SINGLE", String(single))};`);
		} else throw new Error(`${kind}: no rule for the member \`${property}\``);
	}
	const text = [
		`// Generated by tooling/generate-numeric-modules.ts. The \`${pascal(kind)}\` namespace as a module.`,
		...signatureImports(lines, "FloatNamespace"),
		importOf([...used].sort(), "../general.ts"),
		"",
		`type Members = FloatNamespace<${single ? "number" : "bigint"}>;`,
		"",
		...[...reexports].sort(([left], [right]) => left.localeCompare(right)).map(([module, names]) => `export { ${names.join(", ")} } from "../../libm/${module}.ts";`),
		...lines,
		"",
	].join("\n");
	writeFileSync(resolve(FLOAT, `namespaces/${kind}.ts`), text);
}
console.log("wrote 2 float modules");
