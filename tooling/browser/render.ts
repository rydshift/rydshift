// The Rust of the bindings, item by item: what each is on the platform is an attribute only
// rydshift reads, and each body is what runs without a browser, where no value of the platform
// exists: a function of a handle matches on what stands for it, and nothing runs.
import { type Exception, exceptionTypeName } from "./throws.ts";
import type { RustFunction } from "./signatures.ts";
import type { Union } from "./types.ts";
import { typeName, variantName, memberName } from "../bindings/names.ts";

const HOST = "#[cfg_attr(rydshift, rydshift_tool::web";

/** The module of the `rydshift` crate the bindings are in. */
export const WEB = "crate::web";

function host(content: string): string {
	return `${HOST}(${content}))]`;
}

function docs(lines: readonly string[], indent: string): string {
	return lines.map((line) => `${indent}/// ${line}\n`).join("");
}

/** The interfaces whose objects are global scopes, which `Global` stands for whichever runs. */
const GLOBAL_SCOPES = new Set(["Window", "WorkerGlobalScope"]);

/** A handle type: the struct, its upcast, identity, equality and the interface it is. */
export function renderHandle(options: {
	readonly idlName: string;
	readonly parent: string | null;
	readonly docs: readonly string[];
	readonly testable: boolean;
}): string {
	const name = typeName(options.idlName);
	// Visible to the bindings, which match on it, and nothing else: elsewhere a handle is a type
	// like any other, so code that holds one is not taken for code that never runs.
	const field = options.parent === null ? `pub(in ${WEB}::sys) absent: Absent,` : `pub(in ${WEB}::sys) parent: ${options.parent},`;
	let text = docs(options.docs, "");
	text += `${host(`interface = "${options.idlName}"`)}\npub struct ${name} {\n    ${field}\n}\n\n`;
	if (options.parent !== null) {
		text += `impl std::ops::Deref for ${name} {\n    type Target = ${options.parent};\n\n    ${host("upcast")}\n    fn deref(&self) -> &${options.parent} {\n        &self.parent\n    }\n}\n\n`;
	}
	text += `impl Clone for ${name} {\n    ${host("identity")}\n    fn clone(&self) -> Self {\n        match self.absent {}\n    }\n}\n\n`;
	text += `impl PartialEq for ${name} {\n    ${host("same")}\n    fn eq(&self, other: &Self) -> bool {\n        let _ = other;\n        match self.absent {}\n    }\n}\n\nimpl Eq for ${name} {}\n\n`;
	text += `impl Handle for ${name} {\n    ${host("upcast")}\n    fn as_value(&self) -> &JsValue {\n        match self.absent {}\n    }\n}\n\n`;
	if (GLOBAL_SCOPES.has(options.idlName)) {
		text += `impl ${name} {\n    /// The scope as what every global scope has.\n    ${host("upcast")}\n    pub fn as_global(&self) -> &Global {\n        match self.absent {}\n    }\n}\n\n`;
	}
	if (options.testable) {
		text += `impl Interface for ${name} {\n    ${host(`instance_of = "${options.idlName}"`)}\n    fn from_value(value: &JsValue) -> Option<Self> {\n        value.absent()\n    }\n}\n\n`;
	}
	return text;
}

/** The functions of an impl block of `typeName`. */
export function renderImpl(owner: string, functions: readonly RustFunction[], constants: readonly string[]): string {
	if (functions.length === 0 && constants.length === 0) return "";
	const body = [...constants, ...functions.map(renderFunction)].join("\n");
	return `impl ${owner} {\n${body}}\n\n`;
}

/** A function of a module, such as a namespace's. */
export function renderFree(functions: readonly RustFunction[]): string {
	return functions.map((function_) => renderFunction(function_).replace(/^    /gm, "")).join("\n");
}

function renderFunction(function_: RustFunction): string {
	const parameters: string[] = [];
	switch (function_.receiver.kind) {
		case "self":
			parameters.push("&self");
			break;
		case "scope":
			parameters.push(`scope: &${function_.receiver.scope}`);
			break;
		case "none":
			break;
	}
	if (function_.token !== null) parameters.push(`feature: ${WEB}::sys::features::${function_.token}`);
	parameters.push(...function_.parameters.map((parameter) => `${parameter.name}: ${parameter.rust}`));
	const unused = [
		...(function_.token === null ? [] : ["feature"]),
		...function_.parameters.map((parameter) => parameter.name),
	];
	const handed = function_.receiver.kind === "scope" ? "scope" : "self";
	const returns = function_.returns === "()" ? "" : ` -> ${function_.returns}`;
	let text = docs(function_.docs, "    ");
	text += `    ${host(function_.binding)}\n    pub fn ${function_.name}(${parameters.join(", ")})${returns} {\n`;
	if (unused.length === 1) text += `        let _ = ${unused[0]};\n`;
	else if (unused.length > 1) text += `        let _ = (${unused.join(", ")});\n`;
	text += `        match ${handed}.absent {}\n    }\n`;
	return text;
}

export function renderDictionary(options: {
	readonly idlName: string;
	/** `ignored`: only some engines read the member, and nothing detects which. */
	readonly fields: readonly { readonly idlName: string; readonly rust: string; readonly required: boolean; readonly ignored: boolean }[];
}): string {
	const name = typeName(options.idlName);
	const derive = options.fields.every((field) => !field.required) ? "#[derive(Clone, Default)]" : "#[derive(Clone)]";
	let text = `/// The dictionary \`${options.idlName}\`.\n${host("dictionary")}\n${derive}\npub struct ${name} {\n`;
	for (const field of options.fields) {
		const rust = field.required ? field.rust : `Option<${field.rust}>`;
		if (field.ignored) text += "    /// Only some engines read it, which nothing detects: one that does not ignores it.\n";
		text += `    ${host(`member = "${field.idlName}"`)}\n    pub ${memberName(field.idlName)}: ${rust},\n`;
	}
	return `${text}}\n\n`;
}

/**
 * An enumeration: each value a variant, holding the token of the feature it is where only some
 * engines take it (`tokens`, by value).
 */
export function renderEnumeration(idlName: string, values: readonly string[], tokens: ReadonlyMap<string, string>): string {
	const name = typeName(idlName);
	const taken = new Set<string>();
	let text = `/// The enumeration \`${idlName}\`.\n${host("enumeration")}\n#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]\npub enum ${name} {\n`;
	for (const value of values) {
		let variant = variantName(value);
		while (taken.has(variant)) variant += "Value";
		taken.add(variant);
		const token = tokens.get(value);
		text += `    ${host(`value = ${JSON.stringify(value)}`)}\n    ${variant}${token === undefined ? "" : `(${WEB}::sys::features::${token})`},\n`;
	}
	return `${text}}\n\n`;
}

/** A union's enum, each variant holding one of its types, a `boxed` one in a `Box`. */
export function renderUnion(union: Union, variantType: (variant: Union["variants"][number]) => string, boxed: (variant: Union["variants"][number]) => boolean): string {
	let text = `/// One of the platform's types the union \`${union.name}\` holds.\n${host("union")}\n#[derive(Clone)]\npub enum ${union.name} {\n`;
	for (const variant of union.variants) {
		if (variant.test !== null) text += `    ${host(variant.test)}\n`;
		text += `    ${variant.name}(${boxed(variant) ? `Box<${variantType(variant)}>` : variantType(variant)}),\n`;
	}
	text += "}\n\n";
	// A value converts into the union where its type says which variant holds it.
	const held = union.variants.map(variantType);
	for (const variant of union.variants) {
		const type = variantType(variant);
		if (held.filter((other) => other === type).length > 1) continue;
		const value = boxed(variant) ? "Box::new(value)" : "value";
		text += `impl From<${type}> for ${union.name} {\n    fn from(value: ${type}) -> Self {\n        ${union.name}::${variant.name}(${value})\n    }\n}\n\n`;
		if (type === "String") {
			text += `impl From<&str> for ${union.name} {\n    fn from(value: &str) -> Self {\n        ${union.name}::${variant.name}(value.to_string())\n    }\n}\n\n`;
		}
	}
	return text;
}

/** The struct of one exception, which a binding that throws only it gives. */
export function renderException(exception: Exception, interfaces: ReadonlySet<string>): string {
	const name = exceptionTypeName(exception, interfaces);
	return exception.kind === "dom"
		? `/// A \`DOMException\` named \`${exception.name}\`.\n${host(`dom_exception = "${exception.name}"`)}\npub struct ${name}(pub DomException);\n\nimpl From<${name}> for ${WEB}::Error {\n    fn from(error: ${name}) -> Self {\n        ${WEB}::Error::Dom(error.0)\n    }\n}\n\n`
		: `/// A \`${exception.name}\`.\n${host(`error = "${exception.name}"`)}\npub struct ${name}(pub JsError);\n\nimpl From<${name}> for ${WEB}::Error {\n    fn from(error: ${name}) -> Self {\n        ${WEB}::Error::Js(error.0)\n    }\n}\n\n`;
}

/** The enum of the exceptions a binding throws, each variant holding one. */
export function renderExceptions(name: string, exceptions: readonly Exception[], interfaces: ReadonlySet<string>): string {
	let text = `/// What \`${name.replace(/Error$/, "")}\` throws.\n${host("exceptions")}\npub enum ${name} {\n`;
	let into = "";
	for (const exception of exceptions) {
		const variant = exceptionTypeName(exception, interfaces).replace(/Error$/, "") || exceptionTypeName(exception, interfaces);
		const held = exception.kind === "dom" ? "DomException" : "JsError";
		const test = exception.kind === "dom" ? `dom_exception = "${exception.name}"` : `error = "${exception.name}"`;
		text += `    ${host(test)}\n    ${variant}(${held}),\n`;
		into += `            ${name}::${variant}(error) => ${WEB}::Error::${exception.kind === "dom" ? "Dom" : "Js"}(error),\n`;
	}
	return `${text}}\n\nimpl From<${name}> for ${WEB}::Error {\n    fn from(error: ${name}) -> Self {\n        match error {\n${into}        }\n    }\n}\n\n`;
}

/** The token of a feature not every engine ships, and how it is detected where it is. */
export function renderFeature(options: {
	readonly name: string;
	readonly docs: readonly string[];
	readonly detect: string | null;
	readonly target: string;
	readonly parameter: "scope" | "target";
}): string {
	// A token is held by the enumerations whose values only some engines take, which compare it.
	const token = `${docs(options.docs, "")}${host("token")}\n#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]\npub struct ${options.name} {\n    _detected: (),\n}\n\n`;
	if (options.detect === null) return token;
	const what = options.parameter === "scope" ? "`scope` has the feature" : "`target`'s engine takes it there";
	return `${token}impl ${options.name} {\n    /// The token, if ${what}.\n    ${host(options.detect)}\n    pub fn detect(${options.parameter}: &${WEB}::sys::${options.target}) -> Option<Self> {\n        match ${options.parameter}.absent {}\n    }\n}\n\n`;
}
