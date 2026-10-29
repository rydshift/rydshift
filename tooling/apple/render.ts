// The Rust of each binding, type and token, in the shape bindings written by hand have: a type is
// a struct with an attribute that says what it is in Swift, and each member a function whose body
// runs nothing natively, since no value of the platform's exists there.
import type { Binding } from "./bindings.ts";
import { type BoundType, existentialName, type Field, modulePlatforms } from "./plan.ts";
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
			return `${documented(type.swift)}${attribute([`class = ${quoted(type.swift)}`, ...(main ? ["main_actor"] : []), ...where])}pub struct ${type.rust} {\n${fields}}\n\n${renderClone(type, main)}`;
		}
		case "protocol": {
			const handle = existentialName(type.rust);
			const main = type.kind.mainActor;
			const fields = main ? "    pub(crate) absent: Absent,\n    /// Keeps the value on the main thread, which made it.\n    local: PhantomData<*const ()>,\n" : "    pub(crate) absent: Absent,\n";
			const identical = `    /// Whether \`other\` is the same object.\n    ${attribute(["identical"])}    pub fn identical(&self, other: &${handle}) -> bool {\n        let _ = other;\n        match self.absent {}\n    }\n`;
			return `${documented(`any ${type.swift}`)}${attribute([`protocol = ${quoted(type.swift)}`, ...(main ? ["main_actor"] : []), ...where])}pub struct ${handle} {\n${fields}}\n\n${renderClone({ ...type, rust: handle }, main)}impl ${handle} {\n${identical}}\n\n`;
		}
		case "structure":
			return `${documented(type.swift)}${attribute([`structure = ${quoted(type.swift)}`, ...where])}pub struct ${type.rust} {\n    pub(crate) absent: Absent,\n}\n\n${renderClone(type, false)}`;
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
function renderClone(type: BoundType, main: boolean): string {
	const local = main ? "        let _ = self.local;\n" : "";
	return `impl Clone for ${type.rust} {\n    ${attribute(["identity"])}    fn clone(&self) -> Self {\n${local}        match self.absent {}\n    }\n}\n\n`;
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
		...(binding.isolation === null ? [] : [binding.isolation]),
		...(everywhere(binding.availability, modulePlatforms(binding.module)) ? [] : [`available = ${quoted(availableText(binding.availability))}`]),
		...(binding.declaredIn === null ? [] : [`module = ${quoted(binding.declaredIn)}`]),
		...(binding.delivery === null ? [] : [`callback = ${quoted(binding.delivery)}`]),
	];
}

/** The arguments a closure of `rust`, `Box<dyn FnMut(A, B) -> R>`, takes. */
function closureArguments(rust: string): number {
	const open = rust.indexOf("(");
	if (!rust.startsWith("Box<dyn Fn") || open === -1) return 0;
	let depth = 0;
	let count = 0;
	let any = false;
	for (const character of rust.slice(open + 1)) {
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

/** What a closure takes at most before its type is named, as clippy asks of a complex type. */
const NAMED_CLOSURE = 5;

/** The type alias of each closure `binding`, named `name` and of `owner`, takes that is too complex
 * to write in its signature: by its parameter's position. */
export function closureAliases(binding: Binding, name: string, owner: string): Map<number, { readonly alias: string; readonly rust: string }> {
	const aliases = new Map<number, { readonly alias: string; readonly rust: string }>();
	const names = parameterNames(binding);
	binding.parameters.forEach((parameter, index) => {
		if (closureArguments(parameter.type.rust) < NAMED_CLOSURE) return;
		const pascal = (words: string) => words.split("_").map((word) => word.charAt(0).toUpperCase() + word.slice(1)).join("");
		aliases.set(index, { alias: `${owner}${pascal(name)}${pascal(names[index] ?? "")}`, rust: parameter.type.rust });
	});
	return aliases;
}

/** A closure's type, which a binding names by its alias. */
export function renderClosureAlias(binding: Binding, alias: string, rust: string): string {
	return `/// What \`${binding.what}\` calls.\npub type ${alias} = ${rust};\n\n`;
}

/** A binding as a function, `indent` deep: of an impl, or of a module. */
export function renderBinding(binding: Binding, name: string, indent: string, aliases: ReadonlyMap<number, { readonly alias: string }> = new Map()): string {
	const names = parameterNames(binding);
	const parameters: string[] = [];
	if (binding.receiver === "shared") parameters.push("&self");
	if (binding.receiver === "exclusive") parameters.push("&mut self");
	if (binding.proof !== null) parameters.push(`${PROOF_PARAMETER[binding.proof]}: ${PROOF_TYPE[binding.proof]}`);
	if (binding.token !== null) parameters.push(`since: ${binding.token}`);
	binding.parameters.forEach((parameter, index) => parameters.push(`${names[index]}: ${aliases.get(index)?.alias ?? parameter.type.rust}`));
	// The body ends in the proof's `never` where there is one, and otherwise in the receiver's
	// absence; the rest it only names.
	const ends = binding.proof === null ? "match self.absent {}" : `${PROOF_PARAMETER[binding.proof]}.never()`;
	const unused = [...(binding.token === null ? [] : ["since"]), ...names];
	const ignored = unused.length === 0 ? "" : `${indent}    let _ = ${unused.length === 1 ? unused[0] : `(${unused.join(", ")})`};\n`;
	const given = binding.output?.rust ?? "()";
	const output = binding.throws ? ` -> Result<${given}, Error>` : binding.output === null ? "" : ` -> ${given}`;
	const doc = binding.set ? `/// Sets \`${binding.what.replace(/ \(set\)$/, "")}\`.` : documented(binding.what).trimEnd();
	return `${indent}${doc}\n${indent}${attribute(entries(binding)).trimEnd()}\n${indent}pub fn ${name}(${parameters.join(", ")})${output} {\n${ignored}${indent}    ${ends}\n${indent}}\n`;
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
		// One a type may leave out is a line of `optional_requirement!`, so a trait of many fits a file.
		if (requirement.optional) return `    optional_requirement!(${quoted(requirement.spelled)} fn ${name}(${parameters.join(", ")})${output});\n`;
		return `\n    ${documented(requirement.what).trimEnd()}\n    ${attribute([`requirement = ${quoted(requirement.spelled)}`]).trimEnd()}\n    fn ${name}(${parameters.join(", ")})${output};\n\n`;
	});
	const doc = `/// \`${type.swift}\`, which a type conforms to through an adapter: \`${existentialName(type.rust)}::new\`.\n`;
	return `${doc}${attribute([`adapter = ${quoted(type.swift)}`])}pub trait ${type.rust}: Sized + 'static {\n${methods.join("")}}\n\n`;
}
