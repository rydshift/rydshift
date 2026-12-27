// The integer namespaces: one module per integer type.
import { writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { declared, type Exported, exportsOf, importOf, INTEGER, type Method, namespaceMembers, pascal, signatureImports } from "./source.ts";

type Representation = "narrow" | "hybrid" | "pointer" | "big";
/**
 * One integer type as one representation of it: `module` names its module and namespace where
 * the type has more than one. `isize` and `usize` use canonical numbers or bigints by default,
 * and only bigints for a build whose `holding` decision is `bigint`; the 64- and 128-bit types
 * are bigints. Each is a number for a build whose `holding` decision is `number`.
 */
interface Kind {
	kind: string;
	module?: string;
	bits: number;
	signed: boolean;
	representation: Representation;
}
const KINDS: Kind[] = [
	{ kind: "i8", bits: 8, signed: true, representation: "narrow" },
	{ kind: "i16", bits: 16, signed: true, representation: "narrow" },
	{ kind: "i32", bits: 32, signed: true, representation: "narrow" },
	{ kind: "i64", bits: 64, signed: true, representation: "big" },
	{ kind: "i128", bits: 128, signed: true, representation: "big" },
	{ kind: "isize", bits: 64, signed: true, representation: "hybrid" },
	{ kind: "u8", bits: 8, signed: false, representation: "narrow" },
	{ kind: "u16", bits: 16, signed: false, representation: "narrow" },
	{ kind: "u32", bits: 32, signed: false, representation: "narrow" },
	{ kind: "u64", bits: 64, signed: false, representation: "big" },
	{ kind: "u128", bits: 128, signed: false, representation: "big" },
	{ kind: "usize", bits: 64, signed: false, representation: "hybrid" },
	{
		kind: "isize",
		module: "isize-wide",
		bits: 64,
		signed: true,
		representation: "big",
	},
	{
		kind: "usize",
		module: "usize-wide",
		bits: 64,
		signed: false,
		representation: "big",
	},
	{
		kind: "isize",
		module: "isize-number",
		bits: 64,
		signed: true,
		representation: "pointer",
	},
	{
		kind: "usize",
		module: "usize-number",
		bits: 64,
		signed: false,
		representation: "pointer",
	},
	{
		kind: "i64",
		module: "i64-number",
		bits: 64,
		signed: true,
		representation: "pointer",
	},
	{
		kind: "i128",
		module: "i128-number",
		bits: 128,
		signed: true,
		representation: "pointer",
	},
	{
		kind: "u64",
		module: "u64-number",
		bits: 64,
		signed: false,
		representation: "pointer",
	},
	{
		kind: "u128",
		module: "u128-number",
		bits: 128,
		signed: false,
		representation: "pointer",
	},
];

/** The modules of functions over any integer state, searched in this order. */
const GENERAL_MODULES = [
	"basic",
	"variants",
	"bits",
	"utility",
	"representation",
	"representation-traits",
	"parse",
	"sites",
];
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
	FromStr: "fromStrRecord",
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

const general = new Map(
	GENERAL_MODULES.map((module) => [module, exportsOf(module)]),
);
const fast = new Map(
	(["narrow", "hybrid", "pointer", "big"] satisfies Representation[]).map((
		module,
	) => [module, exportsOf(module)]),
);

function literal(value: bigint, kind: Kind): string {
	if (kind.representation === "big") return `${value}n`;
	if (kind.representation === "hybrid") {
		return value >= BigInt(Number.MIN_SAFE_INTEGER) &&
				value <= BigInt(Number.MAX_SAFE_INTEGER)
			? String(value)
			: `${value}n`;
	}
	if (kind.representation === "pointer") {
		// A bound of a type of 64 bits or more held as a number is the nearest number, a power
		// of two.
		if (value === 0n) return "0";
		const width = kind.signed ? kind.bits - 1 : kind.bits;
		return value < 0n ? `-(2 ** ${width})` : `2 ** ${width}`;
	}
	return String(value);
}

const { methods, properties } = namespaceMembers(
	"num/integer/types.ts",
	"IntegerNamespace",
);

/** Writes `num/integer/namespaces/<kind>.ts` for every integer type, and says how many. */
export function writeIntegerModules(): number {
	for (const kind of KINDS) {
		const value = kind.representation === "big" ? "bigint" : kind.representation === "hybrid" ? "Integer" : "number";
		const imports = new Map<string, Set<string>>();
		const use = (module: string, specifier: string): void => {
			const names = imports.get(module) ?? new Set<string>();
			names.add(specifier);
			imports.set(module, names);
		};
		const taken = new Set([
			...methods.map((method) => method.name),
			...properties,
		]);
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
		const findGeneral = (
			name: string,
		): { module: string; exported: Exported } => {
			for (const module of GENERAL_MODULES) {
				const exported = general.get(module)?.get(name);
				if (exported !== undefined) return { module, exported };
			}
			throw new Error(
				`no function \`${name}\` implements a member of ${kind.kind}`,
			);
		};
		const findFast = (member: string): Exported | null => {
			const available = fast.get(kind.representation);
			if (available === undefined) return null;
			const tag = pascal(kind.representation);
			const width = kind.bits === 32 ? (kind.signed ? "I32" : "U32") : "Small";
			const signedness = kind.signed ? "Signed" : "Unsigned";
			if (
				kind.representation === "big" && BIG_SIGNED_ONLY.has(member) &&
				!kind.signed
			) return null;
			for (
				const candidate of [
					`${member}${tag}${width}`,
					`${member}${tag}${signedness}`,
					`${member}${tag}`,
				]
			) {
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
				const own = fastPath.source.parameters.slice(
					fastPath.parameters.length - method.parameters.length,
				);
				let body = fastPath.source.body;
				for (
					const parameter of fastPath.parameters.slice(
						0,
						fastPath.parameters.length - method.parameters.length,
					)
				) {
					if (parameter === "spec") continue;
					const constant = constants.get(parameter);
					if (constant === undefined) {
						throw new Error(
							`${kind.kind}: \`${fastPath.name}\` takes an unknown constant \`${parameter}\``,
						);
					}
					body = body.replaceAll(
						new RegExp(`\\b${parameter}\\b`, "g"),
						constant.startsWith("-") ? `(${constant})` : constant,
					);
				}
				// What it falls back on is the general function, which a member of the same name hides.
				for (const [name, module] of fastPath.imports) {
					if (!new RegExp(`\\b${name}\\(spec\\b`).test(body)) continue;
					body = body.replaceAll(
						new RegExp(`\\b${name}\\(spec\\b`, "g"),
						`${generalName(module, name)}(STATE`,
					);
				}
				if (/\bsafeHybrid\b/.test(body)) use("hybrid", "safeHybrid");
				if (/\bspec\b/.test(body)) {
					throw new Error(
						`${kind.kind}: \`${fastPath.name}\` still reads the state after it was copied out`,
					);
				}
				lines.push(
					`export function ${method.name}(${own.join(", ")}): ${fastPath.source.result} {\n${body.replaceAll(/^(?: {2})+/gm, (indent) => "\t".repeat(indent.length / 2))}\n}`,
				);
				continue;
			}
			const { module, exported } = findGeneral(
				RENAMED.get(method.name) ?? method.name,
			);
			const local = generalName(module, exported.name);
			lines.push(
				declared(
					method,
					value,
					`${local}(${
						[...(exported.takesState ? ["STATE"] : []), ...namesOf(method)]
							.join(", ")
					})`,
				),
			);
		}
		for (const property of properties) {
			const constant = data.get(property);
			const operator = OPERATORS.get(property);
			const record = RECORDS.get(property);
			if (constant !== undefined) {
				lines.push(
					`export const ${property}: Members["${property}"] = ${constant};`,
				);
			} else if (operator !== undefined) {
				const [method, member] = operator;
				lines.push(
					`export const ${property}: Members["${property}"] = { ${method === member ? method : `${method}: ${member}`} };`,
				);
			} else if (record !== undefined) {
				const { module, exported } = findGeneral(record);
				const local = generalName(module, exported.name);
				lines.push(
					`export const ${property}: Members["${property}"] = /* @__PURE__ */ ${local}(${exported.takesState ? "STATE" : ""});`,
				);
			} else {throw new Error(
					`${kind.kind}: no rule for the member \`${property}\``,
				);}
		}

		const constructor = kind.representation === "narrow"
			? `numberState("${kind.kind}", ${kind.bits}, ${kind.signed})`
			: kind.representation === "hybrid"
			? `hybridState("${kind.kind}", ${kind.bits}, ${kind.signed})`
			: kind.representation === "pointer"
			? `pointerState("${kind.kind}", ${kind.bits}, ${kind.signed})`
			: `bigintState("${kind.kind}", ${kind.bits}, ${kind.signed})`;
		use("state", constructor.slice(0, constructor.indexOf("(")));
		const importLines = [...imports]
			.sort(([left], [right]) => left.localeCompare(right))
			.map(([module, names]) => importOf([...names].sort(), `../${module}.ts`));
		const text = [
			`// Generated by tooling/generate-numeric-modules.ts. The \`${(kind.module ?? kind.kind).split("-").map(pascal).join("")}\` namespace as a module.`,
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
		writeFileSync(
			resolve(INTEGER, `namespaces/${kind.module ?? kind.kind}.ts`),
			text,
		);
	}
	return KINDS.length;
}
