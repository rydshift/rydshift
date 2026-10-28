// The Rust functions each member of an interface becomes: a getter and a setter for an
// attribute, a function for each way an operation can be called (its optional arguments left out
// or given, its overloads), with the scope a static or constructor runs in and the token of a
// feature not every engine ships.
import type { Argument, IdlType, Member } from "./idl.ts";
import { escaped, memberName, snakeCase, typeName } from "../bindings/names.ts";
import { type Access, type Exception, exceptionTypeName, type Throws } from "./throws.ts";
import type { TypeMapper } from "./types.ts";

/** A function of the bindings. */
export type RustFunction = {
	readonly name: string;
	/** The member it calls, in snake case: `tex_image_2d`, and `new` for a constructor. */
	readonly operation: string;
	/** What the host attribute says: `method = "x"`, `getter = "x"`, with its flags. */
	readonly binding: string;
	/** The receiver: `&self`, or the scope it runs in, or nothing. */
	readonly receiver: { readonly kind: "self" } | { readonly kind: "scope"; readonly scope: string } | { readonly kind: "none" };
	readonly token: string | null;
	readonly parameters: readonly { readonly name: string; readonly rust: string; readonly ts: string }[];
	readonly returns: string;
	readonly tsReturns: string;
	readonly docs: string[];
	/** The exceptions type it gives, where it throws more than one the specification names. */
	readonly exceptionEnum: { readonly name: string; readonly exceptions: readonly Exception[] } | null;
	/** The exception structs it names. */
	readonly exceptions: readonly Exception[];
	readonly promise: boolean;
};

export type MemberContext = {
	readonly interfaceName: string;
	readonly types: TypeMapper;
	/** The scope type a static or constructor of the interface runs in. */
	readonly scope: string;
	readonly token: string | null;
	readonly throws: (member: string, access: Access, promise: boolean) => Throws;
	/** Engines that predate the promise the member's operation gives give nothing. */
	readonly promiseWhereShipped: boolean;
};

/** The Rust type an error of `throws` is, and what it names. */
function errorType(context: MemberContext, member: string, throws: Throws): { rust: string; enumeration: RustFunction["exceptionEnum"]; exceptions: readonly Exception[] } | null {
	switch (throws.kind) {
		case "none":
			return null;
		case "unnamed":
			return { rust: "JsError", enumeration: null, exceptions: [] };
		case "named": {
			const [only] = throws.exceptions;
			if (throws.exceptions.length === 1 && only !== undefined) return { rust: exceptionTypeName(only, context.types.interfaces), enumeration: null, exceptions: throws.exceptions };
			const name = `${typeName(context.interfaceName)}${typeName(member)}Error`;
			return { rust: name, enumeration: { name, exceptions: throws.exceptions }, exceptions: throws.exceptions };
		}
	}
}

function isPromise(type: IdlType): boolean {
	return type.generic === "Promise";
}

/** The return of a binding: the value, in a `Result` where it throws, in a promise's future. */
function returned(
	context: MemberContext,
	member: string,
	access: Access,
	type: IdlType,
): { rust: string; ts: string; error: ReturnType<typeof errorType>; promise: boolean } | null {
	const promise = isPromise(type);
	const mapped = context.types.map(type, "result");
	if (mapped === null) return null;
	const error = errorType(context, member, context.throws(member, access, promise));
	// An engine that predates the promise gives nothing, which is `None` of its future.
	const given = (future: string) => (promise && context.promiseWhereShipped ? `Option<${future}>` : future);
	if (error === null) return { rust: given(mapped.rust), ts: mapped.ts, error, promise };
	if (promise) {
		const settled = mapped.rust.slice("Promised<".length, -1);
		return { rust: given(`Promised<Result<${settled}, ${error.rust}>>`), ts: mapped.ts, error, promise };
	}
	return { rust: `Result<${mapped.rust}, ${error.rust}>`, ts: mapped.ts, error, promise };
}

/** The ways an operation can be called: each prefix of its optional arguments. */
function callForms(argumentsList: readonly Argument[]): Argument[][] {
	// A variadic argument is a slice, which may be empty: no form leaves it out.
	const required = argumentsList.findIndex((argument) => argument.optional);
	if (required === -1) return [[...argumentsList]];
	const forms: Argument[][] = [];
	for (let length = required; length <= argumentsList.length; length += 1) forms.push(argumentsList.slice(0, length));
	return forms;
}

function parameter(context: MemberContext, argument: Argument): { name: string; rust: string; ts: string } | null {
	const mapped = context.types.map(argument.type, "argument");
	if (mapped === null) return null;
	if (argument.variadic) {
		const element = mapped.rust.startsWith("&") && mapped.rust !== "&str" ? mapped.rust.slice(1) : mapped.rust;
		return { name: memberName(argument.name), rust: `&[${element}]`, ts: `...${argument.name}: readonly ${mapped.ts}[]` };
	}
	return { name: memberName(argument.name), rust: mapped.rust, ts: mapped.ts };
}

/** A word for a type, which tells an overload taking it from one taking another. */
function typeWord(type: IdlType): string {
	if (type.union) return type.parts.map(typeWord).join("_or_");
	if (type.generic !== "") return `${type.parts.map(typeWord).join("_and_")}_${snakeCase(type.generic)}`;
	const name = type.name ?? "value";
	if (["DOMString", "USVString", "ByteString", "CSSOMString"].includes(name)) return "str";
	return snakeCase(name.replace(/ /g, "_"));
}

/**
 * The name of a call form: the operation's, then the arguments the form adds to the shortest,
 * by name. An overloaded operation's forms are told apart by the types of what they take.
 */
function formName(base: string, form: readonly Argument[], shortest: number, overloaded: boolean): string {
	if (overloaded) return escaped(form.length === 0 ? base : `${base}_with_${form.map((argument) => typeWord(argument.type)).join("_and_")}`);
	const named = form.slice(shortest);
	if (named.length === 0) return escaped(base);
	return escaped(`${base}_with_${named.map((argument) => snakeCase(argument.name)).join("_and_")}`);
}

export function memberFunctions(context: MemberContext, member: Member, overloads: number): RustFunction[] {
	switch (member.kind) {
		case "attribute":
			return attributeFunctions(context, member);
		case "operation":
			return operationFunctions(context, member, overloads);
		case "constructor":
			return constructorFunctions(context, member, overloads);
		case "const":
		case "iterable":
		case "maplike":
		case "setlike":
		case "async iterable":
			return [];
	}
}

function attributeFunctions(context: MemberContext, member: Extract<Member, { kind: "attribute" }>): RustFunction[] {
	const read = returned(context, member.name, "get", member.type);
	if (read === null) return [];
	const receiver: RustFunction["receiver"] = member.isStatic ? { kind: "scope", scope: context.scope } : { kind: "self" };
	const flags = `${read.error === null ? "" : ", throws"}${read.promise ? ", promise" : ""}`;
	const where = `${context.interfaceName}.${member.name}`;
	const functions: RustFunction[] = [{
		name: memberName(member.name),
		operation: memberName(member.name),
		binding: `${member.isStatic ? "static_getter" : "getter"} = "${member.isStatic ? `${context.interfaceName}.${member.name}` : member.name}"${flags}`,
		receiver,
		token: context.token,
		parameters: [],
		returns: read.rust,
		tsReturns: read.ts,
		docs: [`\`${where}\`.`],
		exceptionEnum: read.error?.enumeration ?? null,
		exceptions: read.error?.exceptions ?? [],
		promise: false,
	}];
	if (!member.readonly && !member.isStatic) {
		const written = context.types.map(member.type, "argument");
		const error = errorType(context, `set_${member.name}`, context.throws(member.name, "set", false));
		if (written !== null) {
			functions.push({
				name: `set_${memberName(member.name)}`,
				operation: memberName(member.name),
				binding: `setter = "${member.name}"${error === null ? "" : ", throws"}`,
				receiver,
				token: context.token,
				parameters: [{ name: "value", rust: written.rust, ts: written.ts }],
				returns: error === null ? "()" : `Result<(), ${error.rust}>`,
				tsReturns: "undefined",
				docs: [`\`${where}\`, written.`],
				exceptionEnum: error?.enumeration ?? null,
				exceptions: error?.exceptions ?? [],
				promise: false,
			});
		}
	}
	return functions;
}

function operationFunctions(context: MemberContext, member: Extract<Member, { kind: "operation" }>, overloads: number): RustFunction[] {
	if (member.name === "") return [];
	const result = returned(context, member.name, "call", member.type);
	if (result === null) return [];
	const forms = callForms(member.arguments);
	const shortest = Math.min(...forms.map((form) => form.length));
	const functions: RustFunction[] = [];
	for (const form of forms) {
		const parameters = form.map((argument) => parameter(context, argument));
		if (parameters.some((entry) => entry === null)) continue;
		const variadic = form.at(-1)?.variadic === true;
		const flags = `${result.error === null ? "" : ", throws"}${result.promise ? ", promise" : ""}${variadic ? ", variadic" : ""}`;
		const binding = member.isStatic
			? `static_method = "${context.interfaceName}.${member.name}"${flags}`
			: `method = "${member.name}"${flags}`;
		// The platform's copy of an object is not the handle's `Clone`, which is the same object.
		const base = member.name === "clone" && form.length === 0 ? `clone_${snakeCase(context.interfaceName)}` : snakeCase(member.name);
		functions.push({
			name: formName(base, form, shortest, overloads > 1),
			operation: snakeCase(member.name),
			binding,
			receiver: member.isStatic ? { kind: "scope", scope: context.scope } : { kind: "self" },
			token: context.token,
			parameters: parameters.flatMap((entry) => (entry === null ? [] : [entry])),
			returns: result.rust,
			tsReturns: result.ts,
			docs: [`\`${context.interfaceName}.${member.name}\`.`],
			exceptionEnum: result.error?.enumeration ?? null,
			exceptions: result.error?.exceptions ?? [],
			promise: result.promise,
		});
	}
	return functions;
}

function constructorFunctions(context: MemberContext, member: Extract<Member, { kind: "constructor" }>, overloads: number): RustFunction[] {
	const error = errorType(context, "constructor", context.throws("constructor", "call", false));
	const created = typeName(context.interfaceName);
	const forms = callForms(member.arguments);
	const shortest = Math.min(...forms.map((form) => form.length));
	const functions: RustFunction[] = [];
	for (const form of forms) {
		const parameters = form.map((argument) => parameter(context, argument));
		if (parameters.some((entry) => entry === null)) continue;
		functions.push({
			name: formName("new", form, shortest, overloads > 1),
			operation: "new",
			binding: `constructor = "${context.interfaceName}"${error === null ? "" : ", throws"}`,
			receiver: { kind: "scope", scope: context.scope },
			token: context.token,
			parameters: parameters.flatMap((entry) => (entry === null ? [] : [entry])),
			returns: error === null ? created : `Result<${created}, ${error.rust}>`,
			tsReturns: context.interfaceName,
			docs: [`\`new ${context.interfaceName}(..)\`.`],
			exceptionEnum: error?.enumeration ?? null,
			exceptions: error?.exceptions ?? [],
			promise: false,
		});
	}
	return functions;
}
