// The float namespaces: one module for `f32` and one for `f64`.
import { writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { declared, exportsOf, FLOAT, importOf, namespaceMembers, pascal, signatureImports } from "./source.ts";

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
	FromStr: "fromStrRecord(SINGLE)",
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

/** Writes `num/float/namespaces/f32.ts` and `f64.ts`, and says how many. */
export function writeFloatModules(): number {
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
	return 2;
}
