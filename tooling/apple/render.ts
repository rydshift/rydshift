// The Rust of each binding, type and token, in the shape bindings written by hand have: a type is
// a struct with an attribute that says what it is in Swift, and each member a function whose body
// runs nothing natively, since no value of the platform's exists there.
import type { Binding } from "./bindings.ts";
import { type BoundType, existentialName, type Field, modulePlatforms, type TypeParameter } from "./plan.ts";
import { type Conformance, opaqueName } from "./direct.ts";
import type { Requirement } from "./protocols.ts";
import { availableText, everywhere } from "./tokens.ts";
import type { Availability } from "./model.ts";
import { memberName, snakeCase } from "../bindings/names.ts";

/** A string literal of Rust's. */
function quoted(text: string): string {
	return JSON.stringify(text);
}

function attribute(entries: readonly string[]): string {
	return `#[cfg_attr(rydshift, rydshift_tool::apple(${entries.join(", ")}))]\n`;
}

function documented(swift: string): string {
	return `/// \`${swift}\`.\n`;
}

/** Whether a value of a record is `Eq`: no float is in it. */
function exact(fields: readonly Field[], types: ReadonlyMap<string, BoundType>): boolean {
	return fields.every((field) => {
		if (field.type.rust === "f64" || field.type.rust === "f32") return false;
		const held = [...types.values()].find((type) => type.rust === field.type.rust);
		return held === undefined || held.kind.kind !== "record" || exact(held.kind.fields, types);
	});
}

/** A type's declaration, and what its kind gives it: its constants, its casts and its clone. */
export function renderType(type: BoundType, types: ReadonlyMap<string, BoundType>): string {
	// Where a type is wherever its module is, the build of a platform without it rejects its framework.
	const where = everywhere(type.presence, modulePlatforms(type.module)) ? [] : [`available = ${quoted(availableText(type.presence))}`];
	switch (type.kind.kind) {
		case "class": {
			const main = type.kind.mainActor;
			// A module that adds members to another's type reads its absence: the crate sees the
			// field, and a crate that depends on it does not, so it never takes the type for empty.
			const fields = main ? "    pub(crate) absent: Absent,\n    /// Keeps the value on the main thread, which made it.\n    local: PhantomData<*const ()>,\n" : "    pub(crate) absent: Absent,\n";
			return `${documented(type.swift)}${attribute([`class = ${quoted(type.swift)}`, ...(main ? ["main_actor"] : []), ...where])}pub struct ${type.rust} {\n${fields}}\n\n${renderClone(type, main, types)}`;
		}
		case "protocol": {
			const handle = existentialName(type.rust);
			const main = type.kind.mainActor;
			const fields = main ? "    pub(crate) absent: Absent,\n    /// Keeps the value on the main thread, which made it.\n    local: PhantomData<*const ()>,\n" : "    pub(crate) absent: Absent,\n";
			const identical = `    /// Whether \`other\` is the same object.\n    ${attribute(["identical"])}    pub fn identical(&self, other: &${handle}) -> bool {\n        let _ = other;\n        match self.absent {}\n    }\n`;
			return `${documented(`any ${type.swift}`)}${attribute([`protocol = ${quoted(type.swift)}`, ...(main ? ["main_actor"] : []), ...where])}pub struct ${handle} {\n${fields}}\n\n${renderClone({ ...type, rust: handle }, main, types)}impl ${handle} {\n${identical}}\n\n`;
		}
		case "structure": {
			const parameters = type.kind.parameters;
			const phantoms = parameters.map((parameter) => `    ${phantomField(parameter)}: PhantomData<${parameter.name}>,\n`).join("");
			const declared = `${type.rust}${declaredParameters(parameters, types)}`;
			return `${documented(type.swift)}${attribute([`structure = ${quoted(type.swift)}`, ...where])}pub struct ${declared} {\n    pub(crate) absent: Absent,\n${phantoms}}\n\n${renderClone(type, false, types)}`;
		}
		case "direct":
			return renderDirect(type, types);
		case "text":
			return renderText(type);
		case "raw": {
			const options = type.kind.options;
			const ors = options
				? `impl std::ops::BitOr for ${type.rust} {\n    type Output = ${type.rust};\n\n    fn bitor(self, other: ${type.rust}) -> ${type.rust} {\n        ${type.rust}(self.0 | other.0)\n    }\n}\n\n`
				: "";
			return `${documented(type.swift)}${attribute([`raw = ${quoted(type.swift)}`, ...(options ? ["options"] : [])])}#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]\npub struct ${type.rust}(pub ${type.kind.rawType});\n\n${ors}`;
		}
		case "cases": {
			const variants = type.kind.cases.map((entry) => `    ${attribute([`case = ${quoted(entry.swift)}`])}    ${entry.rust},\n`);
			return `${documented(type.swift)}${attribute([`cases = ${quoted(type.swift)}`])}#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]\npub enum ${type.rust} {\n${variants.join("")}}\n\n`;
		}
		case "record": {
			const fields = type.kind.fields.map((field) => `    ${attribute([`member = ${quoted(field.swift)}`])}    pub ${field.rust}: ${field.type.rust},\n`);
			const derived = exact(type.kind.fields, types) ? "Clone, Copy, PartialEq, Eq, Hash, Debug" : "Clone, Copy, PartialEq, Debug";
			return `${documented(type.swift)}${attribute([`record = ${quoted(type.swift)}`])}#[derive(${derived})]\npub struct ${type.rust} {\n${fields.join("")}}\n\n`;
		}
	}
}

/** What an impl block of a raw value's constants holds at most, so that no one item outgrows a file. */
const CONSTANTS = 40;

/** Swift's text as a value of its own, made of Rust's and read back as Rust's: a value of Swift's
 * that holds nothing of Rust's, which a copy of Rust's copies as Swift does. */
function renderText(type: BoundType): string {
	const made = `    /// \`${type.swift}(_:)\`: \`text\` as Swift's.\n    ${attribute([`init = "init(_:)"`])}    pub fn new(platform: Platform, text: &str) -> ${type.rust} {\n        let _ = text;\n        platform.never()\n    }\n`;
	const read = `    /// \`${type.swift}.description\`: the text as Rust's.\n    ${attribute([`property = "description"`])}    pub fn text(&self) -> String {\n        match self.absent {}\n    }\n`;
	return `${documented(type.swift)}${attribute([`structure = ${quoted(type.swift)}`])}#[derive(Clone, Copy)]\npub struct ${type.rust} {\n    absent: Absent,\n}\n\nimpl ${type.rust} {\n${made}\n${read}}\n\n`;
}

/** A raw value's constants, in impl blocks the files they are packed into can hold. */
export function renderConstants(type: BoundType, values: ReadonlyMap<string, bigint>): string[] {
	if (type.kind.kind !== "raw") return [];
	const constants = type.kind.constants.flatMap((constant) => {
		const value = values.get(constant.precise);
		return value === undefined ? [] : [`    ${documented(`${type.swift}.${constant.swift}`).replace("\n", "\n    ")}pub const ${constant.rust}: ${type.rust} = ${type.rust}(${value});\n`];
	});
	const blocks: string[] = [];
	for (let start = 0; start < constants.length; start += CONSTANTS) blocks.push(`impl ${type.rust} {\n${constants.slice(start, start + CONSTANTS).join("\n")}}\n\n`);
	return blocks;
}

/** A handle's clone: the same object, or a copy of the same value. */
function renderClone(type: BoundType, main: boolean, types: ReadonlyMap<string, BoundType>): string {
	const parameters = type.kind.kind === "structure" ? type.kind.parameters : [];
	const read = [...(main ? ["self.local"] : []), ...parameters.map((parameter) => `self.${phantomField(parameter)}`)];
	const local = read.length === 0 ? "" : `        let _ = ${read.length === 1 ? read[0] : `(${read.join(", ")})`};\n`;
	return `impl${declaredParameters(parameters, types)} Clone for ${implFor(type)} {\n    ${attribute(["identity"])}    fn clone(&self) -> Self {\n${local}        match self.absent {}\n    }\n}\n\n`;
}

/** The field of a structure's that holds its generic parameter, which no value has. */
function phantomField(parameter: TypeParameter): string {
	return memberName(parameter.name);
}

/** A type's generic parameters as an item declares them, each with what holds it. */
export function declaredParameters(parameters: readonly TypeParameter[], types: ReadonlyMap<string, BoundType>, held: ReadonlyMap<string, readonly string[]> = new Map()): string {
	if (parameters.length === 0) return "";
	const declared = parameters.map((parameter) => {
		const bounds = held.get(parameter.name) ?? (parameter.bound === null ? [] : [parameter.bound]);
		const traits = bounds.map((bound) => types.get(bound)?.rust ?? bound);
		return traits.length === 0 ? parameter.name : `${parameter.name}: ${traits.join(" + ")}`;
	});
	return `<${declared.join(", ")}>`;
}

/** The type an impl of `type` is for: of its generic parameters. */
export function implFor(type: BoundType): string {
	const parameters = type.kind.kind === "structure" ? type.kind.parameters : [];
	return parameters.length === 0 ? type.rust : `${type.rust}<${parameters.map((parameter) => parameter.name).join(", ")}>`;
}

/** The proof a requirement of `protocol`'s takes, by its parameter's name and its type. */
function requirementProof(mainActor: boolean): { name: string; type: string } {
	return mainActor ? { name: "main", type: "MainThread" } : { name: "platform", type: "Platform" };
}

/** The trait of `type`, a protocol of Swift's a type conforms to itself, with `methods`, what an
 * extension of it adds; and its opaque type, which conforms to it as the platform's types do. */
export function renderDirect(type: BoundType, types: ReadonlyMap<string, BoundType>, methods: readonly string[] = []): string {
	if (type.kind.kind !== "direct") return "";
	const builder = type.kind.builder;
	const builds = builder === null ? [] : [`tuple = ${quoted(types.get(builder.tuple)?.swift ?? "")}`, `empty = ${quoted(types.get(builder.empty)?.swift ?? "")}`];
	const said = builder === null ? "" : `, whose builder makes a tuple of them a \`${types.get(builder.tuple)?.swift ?? ""}\` and \`()\` a \`${types.get(builder.empty)?.swift ?? ""}\``;
	const requirements = type.kind.requirements.map((requirement) => {
		const proof = requirementProof(requirement.mainActor);
		const doc = `    ${documented(`${type.swift}.${requirement.swift}`).trimEnd()}\n`;
		if (requirement.access === "initializer") return `${doc}    ${attribute([`requirement = ${quoted(requirement.swift)}`]).trimEnd()}\n    fn ${requirement.rust}(${proof.name}: ${proof.type}) -> Self;\n`;
		const gives = types.get(requirement.gives)?.rust ?? type.rust;
		return `${doc}    ${attribute([`requirement = ${quoted(requirement.swift)}`, "property"]).trimEnd()}\n    fn ${requirement.rust}(&self, ${proof.name}: ${proof.type}) -> impl ${gives};\n`;
	});
	const trait = `/// \`${type.swift}\`, which a type conforms to itself${said}.\n${attribute([`protocol = ${quoted(type.swift)}`, ...builds])}pub trait ${type.rust}: Sized {\n${[...requirements, ...methods].join("\n")}}\n\n`;
	const opaque = opaqueName(type.rust);
	const struct = `/// \`some ${type.swift}\`: a value only Swift knows the type of.\n${attribute([`opaque = ${quoted(type.swift)}`])}pub struct ${opaque} {\n    absent: Absent,\n}\n\n`;
	return `${trait}${struct}${renderConformance(type, { rust: opaque, generics: "", reads: ["self.absent"], swift: `some ${type.swift}` }, types)}`;
}

/** What makes a conformance's impl: the type it is of, as Rust writes it, its generic parameters
 * as declared, the fields its requirements read, and what Swift calls it. */
type Conformer = { readonly rust: string; readonly generics: string; readonly reads: readonly string[]; readonly swift: string };

/** The platform's own conformance of `conformer` to `protocol`, which native code needs to
 * type-check, and which nothing translated has a body of. */
function renderConformance(protocol: BoundType, conformer: Conformer, types: ReadonlyMap<string, BoundType>): string {
	if (protocol.kind.kind !== "direct") return "";
	const methods = protocol.kind.requirements.map((requirement) => {
		const proof = requirementProof(requirement.mainActor);
		if (requirement.access === "initializer") return `    fn ${requirement.rust}(${proof.name}: ${proof.type}) -> Self {\n        ${proof.name}.never()\n    }\n`;
		const gives = types.get(requirement.gives)?.rust ?? protocol.rust;
		const read = conformer.reads.length === 0 ? "" : `        let _ = ${conformer.reads.length === 1 ? conformer.reads[0] : `(${conformer.reads.join(", ")})`};\n`;
		return `    fn ${requirement.rust}(&self, ${proof.name}: ${proof.type}) -> impl ${gives} {\n${read}        ${proof.name}.never::<${opaqueName(gives)}>()\n    }\n`;
	});
	return `/// The platform's own conformance of \`${conformer.swift}\` to \`${protocol.swift}\`.\nimpl${conformer.generics} ${protocol.rust} for ${conformer.rust} {\n${methods.join("\n")}}\n\n`;
}

/** What the platform conforms of `type`, a structure, to the protocols traits stand for. */
export function renderConformances(type: BoundType, types: ReadonlyMap<string, BoundType>): string {
	if (type.kind.kind !== "structure") return "";
	const parameters = type.kind.parameters;
	return type.kind.conformances
		.map((conformance: Conformance) => {
			const protocol = types.get(conformance.protocol);
			if (protocol === undefined) return "";
			const reads = ["self.absent", ...parameters.map((parameter) => `self.${phantomField(parameter)}`)];
			return renderConformance(protocol, { rust: implFor(type), generics: declaredParameters(parameters, types, conformance.bounds), reads, swift: type.swift }, types);
		})
		.join("");
}

/** What a protocol's builder makes conform as it makes it: `()`, a tuple of up to `TUPLE` of its
 * conformers, and an optional one. */
const TUPLE = 10;

export function renderBuilt(type: BoundType, types: ReadonlyMap<string, BoundType>): string {
	if (type.kind.kind !== "direct" || type.kind.builder === null) return "";
	const tuple = types.get(type.kind.builder.tuple)?.swift ?? "";
	const conformers: Conformer[] = [{ rust: "()", generics: "", reads: [], swift: types.get(type.kind.builder.empty)?.swift ?? "" }];
	for (let size = 2; size <= TUPLE; size += 1) {
		const names = Array.from({ length: size }, (_, index) => `Part${index}`);
		conformers.push({ rust: `(${names.join(", ")})`, generics: `<${names.map((name) => `${name}: ${type.rust}`).join(", ")}>`, reads: [], swift: `${tuple} of ${size}` });
	}
	conformers.push({ rust: "Option<Wrapped>", generics: `<Wrapped: ${type.rust}>`, reads: [], swift: "Swift.Optional" });
	return conformers.map((conformer) => renderConformance(type, conformer, types)).join("");
}

/** What a class has of the classes it descends from: a cast to each, and from the first. */
export function renderCasts(type: BoundType, ancestors: readonly BoundType[]): string[] {
	const casts = ancestors.map((ancestor) => `    /// The value as a \`${ancestor.swift}\`, a class it descends from.\n    ${attribute(["upcast"])}    pub fn as_${snakeCase(ancestor.rust)}(&self) -> ${ancestor.rust} {\n        match self.absent {}\n    }\n`);
	const root = ancestors.at(-1);
	if (root !== undefined) {
		casts.push(`    /// The value, where \`object\` is a \`${type.swift}\`.\n    ${attribute(["downcast"])}    pub fn downcast(object: &${root.rust}) -> Option<${type.rust}> {\n        let _ = object;\n        None\n    }\n`);
	}
	casts.push(`    /// Whether \`other\` is the same object.\n    ${attribute(["identical"])}    pub fn identical(&self, other: &${type.rust}) -> bool {\n        let _ = other;\n        match self.absent {}\n    }\n`);
	return casts;
}

/** The proof a binding takes, by the name its parameter has, and its type. */
const PROOF_PARAMETER: Readonly<Record<NonNullable<Binding["proof"]>, string>> = { platform: "platform", main_thread: "main" };
const PROOF_TYPE: Readonly<Record<NonNullable<Binding["proof"]>, string>> = { platform: "Platform", main_thread: "MainThread" };

/** Each parameter's name, past the names the binding's proofs take. */
export function parameterNames(binding: Binding): string[] {
	const taken = new Set<string>(["platform", "main", "since"]);
	return binding.parameters.map((parameter) => {
		let name = parameter.name === "_" ? "value" : memberName(parameter.name);
		while (taken.has(name)) name = `${name}_`;
		taken.add(name);
		return name;
	});
}

/** The attribute's entries of `binding`. */
function entries(binding: Binding): string[] {
	const key = binding.operation;
	return [
		`${key} = ${quoted(binding.spelled)}`,
		...(binding.set ? ["set"] : []),
		...(binding.throws ? ["throws"] : []),
		...(binding.awaited ? ["async"] : []),
		...(binding.isolation === null ? [] : [binding.isolation]),
		...(everywhere(binding.availability, modulePlatforms(binding.module)) ? [] : [`available = ${quoted(availableText(binding.availability))}`]),
		...(binding.declaredIn === null ? [] : [`module = ${quoted(binding.declaredIn)}`]),
		...(binding.delivery === null ? [] : [`callback = ${quoted(binding.delivery)}`]),
		...binding.parameters.flatMap((parameter) => (parameter.built && parameter.label !== null ? [`builder = ${quoted(parameter.label)}`] : [])),
		...binding.parameters.flatMap((parameter) => (parameter.type.measured === true && parameter.label !== null ? [`measured = ${quoted(parameter.label)}`] : [])),
	];
}

/** How many parts `inside`, what a parenthesis holds, lists at its top level. */
function topLevelParts(inside: string): number {
	let depth = 0;
	let count = 0;
	let any = false;
	for (const character of inside) {
		if (character === "(" || character === "<") depth += 1;
		else if (character === ">") depth -= 1;
		else if (character === ")") {
			if (depth === 0) break;
			depth -= 1;
		} else if (character === "," && depth === 0) count += 1;
		else if (!/\s/.test(character)) any = true;
	}
	return any ? count + 1 : 0;
}

/** The arguments a closure of `rust`, `Box<dyn FnMut(A, B) -> R>`, takes. */
function closureArguments(rust: string): number {
	const open = rust.indexOf("(");
	if (!rust.startsWith("Box<dyn Fn") || open === -1) return 0;
	return topLevelParts(rust.slice(open + 1));
}

/** The parts of `rust` where it is a tuple. */
function tupleParts(rust: string): number {
	return rust.startsWith("(") ? topLevelParts(rust.slice(1)) : 0;
}

/** What a closure takes at most, and a tuple holds, before its type is named, as clippy asks of a
 * complex type. */
const NAMED_CLOSURE = 5;
const NAMED_TUPLE = 5;

/** A type a binding names by an alias, which says what the binding does with it. */
export type Alias = { readonly alias: string; readonly rust: string; readonly doc: string };

/** The aliases of what `binding` takes, by its parameter's position, and of what it gives. */
export type Aliases = { readonly parameters: ReadonlyMap<number, Alias>; readonly output: Alias | null };

/** The type alias of each type `binding`, named `name` and of `owner`, takes or gives that is too
 * complex to write in its signature: a closure of many arguments, or a tuple of many parts. */
export function typeAliases(binding: Binding, name: string, owner: string): Aliases {
	const pascal = (words: string) => words.split("_").map((word) => word.charAt(0).toUpperCase() + word.slice(1)).join("");
	const parameters = new Map<number, Alias>();
	const names = parameterNames(binding);
	binding.parameters.forEach((parameter, index) => {
		const rust = parameter.type.rust;
		const alias = `${owner}${pascal(name)}${pascal(names[index] ?? "")}`;
		if (closureArguments(rust) >= NAMED_CLOSURE) parameters.set(index, { alias, rust, doc: `What \`${binding.what}\` calls.` });
		else if (tupleParts(rust) >= NAMED_TUPLE) parameters.set(index, { alias, rust, doc: `What \`${binding.what}\` takes.` });
	});
	const given = binding.output?.rust ?? "";
	const output = tupleParts(given) >= NAMED_TUPLE ? { alias: `${owner}${pascal(name)}`, rust: given, doc: `What \`${binding.what}\` gives.` } : null;
	return { parameters, output };
}

/** A type a binding names by its alias. */
export function renderAlias(alias: Alias): string {
	return `/// ${alias.doc}\npub type ${alias.alias} = ${alias.rust};\n\n`;
}

/** Where a binding is written: a function of a module, of an impl, or a method of a trait every
 * conformer has. */
export type Place = "module" | "impl" | "trait";

/** A binding as a function of `place`. */
export function renderBinding(binding: Binding, name: string, place: Place, aliases: Aliases = { parameters: new Map(), output: null }): string {
	const indent = place === "module" ? "" : "    ";
	const visibility = place === "trait" ? "" : "pub ";
	const names = parameterNames(binding);
	const parameters: string[] = [];
	if (binding.receiver === "shared") parameters.push("&self");
	if (binding.receiver === "exclusive") parameters.push("&mut self");
	if (binding.receiver === "owned") parameters.push("self");
	if (binding.proof !== null) parameters.push(`${PROOF_PARAMETER[binding.proof]}: ${PROOF_TYPE[binding.proof]}`);
	if (binding.token !== null) parameters.push(`since: ${binding.token}`);
	binding.parameters.forEach((parameter, index) => parameters.push(`${names[index]}: ${aliases.parameters.get(index)?.alias ?? parameter.type.rust}`));
	// The body ends in the proof's `never` where there is one, and otherwise in the receiver's
	// absence; the rest it only names.
	const ends = binding.proof === null ? "match self.absent {}" : `${PROOF_PARAMETER[binding.proof]}.never()`;
	const unused = [...(binding.token === null ? [] : ["since"]), ...names];
	const ignored = unused.length === 0 ? "" : `${indent}    let _ = ${unused.length === 1 ? unused[0] : `(${unused.join(", ")})`};\n`;
	const given = aliases.output?.alias ?? binding.output?.rust ?? "()";
	const settled = binding.throws ? `Result<${given}, Error>` : given;
	const output = binding.awaited ? ` -> Pending<${settled}>` : binding.throws || binding.output !== null ? ` -> ${settled}` : "";
	const doc = binding.set ? `/// Sets \`${binding.what.replace(/ \(set\)$/, "")}\`.` : documented(binding.what).trimEnd();
	// What Swift copies of a value of a type's generic parameter is a copy of Rust's.
	const copied = binding.copied.length === 0 ? "" : ` where ${binding.copied.map((parameter) => `${parameter}: Copy`).join(", ")}`;
	return `${indent}${doc}\n${indent}${attribute(entries(binding)).trimEnd()}\n${indent}${visibility}fn ${name}(${parameters.join(", ")})${output}${copied} {\n${ignored}${indent}    ${ends}\n${indent}}\n`;
}

/** A token's declaration: its detection, and `never`, which a binding's body has of it. */
export function renderToken(name: string, availability: Availability): string {
	const text = availableText(availability);
	return `/// The proof that the platform the program runs on has what came in ${text}.\n${attribute(["token", `available = ${quoted(text)}`])}#[derive(Clone, Copy, Debug)]\npub struct ${name} {\n    absent: Absent,\n}\n\nimpl ${name} {\n    /// The proof, where the platform has it: \`#available\`.\n    ${attribute(["detect_available"])}    pub fn detect(platform: Platform) -> Option<${name}> {\n        let _ = platform;\n        None\n    }\n\n    /// What a binding that takes the proof gives natively: nothing, since no proof exists.\n    pub fn never<T>(self) -> T {\n        match self.absent {}\n    }\n}\n\n`;
}

/** What makes an adapter of a value of a type of Rust's that conforms to `type`, a protocol, by
 * its impl of the protocol's trait: the handle of `any` of it. */
export function renderAdapting(type: BoundType): string {
	const handle = existentialName(type.rust);
	return `impl ${handle} {\n    /// An object that conforms to \`${type.swift}\` by \`value\`'s impl of \`${type.rust}\`, holding \`value\` until\n    /// the platform and Rust let go of it.\n    ${attribute(["adapt"])}    pub fn new<T: ${type.rust}>(main: MainThread, value: T) -> ${handle} {\n        let _ = value;\n        main.never()\n    }\n}\n\n`;
}

/** The trait that stands for `type`, a protocol, with each of `requirements` by its name: one the
 * protocol does not require has a body, which runs nothing natively, and which only the platform
 * calls in a translation, where an impl leaves it out. */
export function renderTrait(type: BoundType, requirements: readonly { readonly requirement: Requirement; readonly name: string }[]): string {
	const methods = requirements.map(({ requirement, name }) => {
		const names = parameterNames(requirement);
		const parameters = ["&self", "main: MainThread", ...requirement.parameters.map((parameter, index) => `${names[index]}: ${parameter.type.rust}`)];
		const output = requirement.output === null ? "" : ` -> ${requirement.output.rust}`;
		const ignored = names.length === 0 ? "" : `        let _ = ${names.length === 1 ? names[0] : `(${names.join(", ")})`};\n`;
		const body = requirement.optional ? ` {\n${ignored}        main.never()\n    }` : ";";
		return `    ${documented(requirement.what).trimEnd()}\n    ${attribute([`requirement = ${quoted(requirement.spelled)}`]).trimEnd()}\n    fn ${name}(${parameters.join(", ")})${output}${body}\n`;
	});
	const doc = `/// \`${type.swift}\`, which a type conforms to through an adapter: \`${existentialName(type.rust)}::new\`.\n`;
	return `${doc}${attribute([`adapter = ${quoted(type.swift)}`])}pub trait ${type.rust}: Sized + 'static {\n${methods.join("\n")}}\n\n`;
}
