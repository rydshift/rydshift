// The Rust of each binding, type and token, in the shape bindings written by hand have: a type is
// a struct with an attribute that says what it is in Swift, and each member a function whose body
// runs nothing natively, since no value of the platform's exists there.
import type { Binding } from "./bindings.ts";
import { type BoundType, type Field, modulePlatforms } from "./plan.ts";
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
export function renderType(type: BoundType, types: ReadonlyMap<string, BoundType>, values: ReadonlyMap<string, bigint>): string {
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
		case "structure":
			return `${documented(type.swift)}${attribute([`structure = ${quoted(type.swift)}`, ...where])}pub struct ${type.rust} {\n    pub(crate) absent: Absent,\n}\n\n${renderClone(type, false)}`;
		case "raw": {
			const constants = type.kind.constants.flatMap((constant) => {
				const value = values.get(constant.precise);
				return value === undefined ? [] : [`    ${documented(`${type.swift}.${constant.swift}`).replace("\n", "\n    ")}pub const ${constant.rust}: ${type.rust} = ${type.rust}(${value});\n`];
			});
			const options = type.kind.options;
			const ors = options
				? `impl std::ops::BitOr for ${type.rust} {\n    type Output = ${type.rust};\n\n    fn bitor(self, other: ${type.rust}) -> ${type.rust} {\n        ${type.rust}(self.0 | other.0)\n    }\n}\n\n`
				: "";
			const block = constants.length === 0 ? "" : `impl ${type.rust} {\n${constants.join("\n")}}\n\n`;
			return `${documented(type.swift)}${attribute([`raw = ${quoted(type.swift)}`, ...(options ? ["options"] : [])])}#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]\npub struct ${type.rust}(pub ${type.kind.rawType});\n\n${block}${ors}`;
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
function parameterNames(binding: Binding): string[] {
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

/** A binding as a function, `indent` deep: of an impl, or of a module. */
export function renderBinding(binding: Binding, name: string, indent: string): string {
	const names = parameterNames(binding);
	const parameters: string[] = [];
	if (binding.receiver === "shared") parameters.push("&self");
	if (binding.receiver === "exclusive") parameters.push("&mut self");
	if (binding.proof !== null) parameters.push(`${PROOF_PARAMETER[binding.proof]}: ${PROOF_TYPE[binding.proof]}`);
	if (binding.token !== null) parameters.push(`since: ${binding.token}`);
	binding.parameters.forEach((parameter, index) => parameters.push(`${names[index]}: ${parameter.type.rust}`));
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
