import { describe, expect, it } from "vitest";
import type { Argument, IdlType, Member } from "./idl.ts";
import type { Model } from "./model.ts";
import { type MemberContext, memberFunctions } from "./signatures.ts";
import type { Access, Throws } from "./throws.ts";
import { TypeMapper } from "./types.ts";

const MODEL: Model = {
	interfaces: new Map(),
	dictionaries: new Map(),
	enums: new Map(),
	typedefs: new Map(),
	callbacks: new Map(),
	mixins: new Map(),
};

function named(name: string, generic = "", parts: readonly IdlType[] = []): IdlType {
	return { generic, nullable: false, union: false, name: generic === "" ? name : null, parts, extAttrs: [] };
}

function argument(name: string, type: IdlType, optional = false): Argument {
	return { name, type, optional, variadic: false };
}

function operation(name: string, type: IdlType, argumentsList: readonly Argument[]): Member {
	return { kind: "operation", name, type, arguments: argumentsList, isStatic: false, special: "", extAttrs: [] };
}

function context(throws: (member: string, access: Access, promise: boolean) => Throws = () => ({ kind: "none" }), promiseWhereShipped = false): MemberContext {
	return { interfaceName: "Element", types: new TypeMapper(MODEL, new Set(["Element"])), scope: "Window", token: null, throws, promiseWhereShipped };
}

const UNDEFINED = named("undefined");
const STRING = named("DOMString");
const LONG = named("long");

describe("memberFunctions", () => {
	it("gives an operation a function for each prefix of its optional arguments", () => {
		const member = operation("scrollTo", UNDEFINED, [argument("x", LONG), argument("y", LONG, true)]);
		const functions = memberFunctions(context(), member, 1);
		expect(functions.map((function_) => function_.name)).toEqual(["scroll_to", "scroll_to_with_y"]);
		expect(functions.map((function_) => function_.parameters.map((parameter) => parameter.rust))).toEqual([["i32"], ["i32", "i32"]]);
		expect(functions.every((function_) => function_.binding === 'method = "scrollTo"')).toBe(true);
	});

	it("tells an overload apart by the types it takes", () => {
		const text = memberFunctions(context(), operation("append", UNDEFINED, [argument("node", STRING)]), 2);
		const number = memberFunctions(context(), operation("append", UNDEFINED, [argument("node", LONG)]), 2);
		expect(text.map((function_) => function_.name)).toEqual(["append_with_str"]);
		expect(number.map((function_) => function_.name)).toEqual(["append_with_long"]);
	});

	it("gives an attribute a getter and a setter, each with what it throws", () => {
		const member: Member = { kind: "attribute", name: "id", type: STRING, readonly: false, isStatic: false, extAttrs: [] };
		const throws = (_member: string, access: Access): Throws =>
			access === "set" ? { kind: "named", exceptions: [{ kind: "dom", name: "SyntaxError" }, { kind: "dom", name: "InvalidStateError" }] } : { kind: "none" };
		const [getter, setter] = memberFunctions(context(throws), member, 1);
		expect(getter).toMatchObject({ name: "id", binding: 'getter = "id"', returns: "String", exceptionEnum: null });
		expect(setter).toMatchObject({ name: "set_id", binding: 'setter = "id", throws', returns: "Result<(), ElementSetIdError>" });
		expect(setter?.exceptionEnum?.name).toBe("ElementSetIdError");
	});

	it("gives a promise's result as a future, of a `Result` where it rejects", () => {
		const member = operation("load", named("", "Promise", [STRING]), []);
		const [rejecting] = memberFunctions(context(() => ({ kind: "unnamed" })), member, 1);
		expect(rejecting).toMatchObject({ binding: 'method = "load", throws, promise', returns: "Promised<Result<String, JsError>>" });
		const [settling] = memberFunctions(context(), member, 1);
		expect(settling).toMatchObject({ binding: 'method = "load", promise', returns: "Promised<String>" });
	});

	it("gives `None` of the future where engines that predate the promise give nothing", () => {
		const member = operation("scrollIntoView", named("", "Promise", [UNDEFINED]), []);
		const [scrolled] = memberFunctions(context(undefined, true), member, 1);
		expect(scrolled).toMatchObject({ binding: 'method = "scrollIntoView", promise', returns: "Option<Promised<()>>" });
	});

	it("leaves out a form that takes what is not generated", () => {
		const member = operation("adopt", UNDEFINED, [argument("node", named("Unknown"))]);
		expect(memberFunctions(context(), member, 1)).toEqual([]);
	});
});
