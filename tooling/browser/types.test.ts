import { describe, expect, it } from "vitest";
import type { IdlType } from "./idl.ts";
import type { Callback, Interface, Model } from "./model.ts";
import { TypeMapper } from "./types.ts";

function named(name: string, nullable = false): IdlType {
	return { generic: "", nullable, union: false, name, parts: [], extAttrs: [] };
}

function union(...parts: readonly IdlType[]): IdlType {
	return { generic: "", nullable: false, union: true, name: null, parts, extAttrs: [] };
}

function sequence(element: IdlType): IdlType {
	return { generic: "sequence", nullable: false, union: false, name: null, parts: [element], extAttrs: [] };
}

function callback(storesAnyObject: boolean): Callback {
	return { type: named("undefined"), arguments: [], storesAnyObject };
}

const LISTENER: Interface = {
	name: "EventListener",
	kind: "callback interface",
	inherits: null,
	members: [{ member: { kind: "operation", name: "handleEvent", type: named("undefined"), arguments: [], isStatic: false, special: "", extAttrs: [] }, spec: "dom", exposure: new Set(), owner: "EventListener" }],
	exposure: new Set(),
	spec: "dom",
	globals: [],
	withoutObject: true,
};

const MODEL: Model = {
	interfaces: new Map([["EventListener", LISTENER]]),
	dictionaries: new Map(),
	enums: new Map(),
	typedefs: new Map(),
	callbacks: new Map([
		["VoidFunction", callback(false)],
		["EventHandlerNonNull", callback(true)],
		["CustomElementConstructor", callback(false)],
	]),
	mixins: new Map(),
};

function mapper(): TypeMapper {
	return new TypeMapper(MODEL, new Set(["Element"]));
}

describe("callbacks", () => {
	it("are handed as any function, and a callback interface as an object with its operation too", () => {
		expect(mapper().map(named("VoidFunction"), "argument")).toEqual({ rust: "&JsFunction", ts: "Function" });
		expect(mapper().map(named("EventListener"), "argument")).toEqual({ rust: "&JsFunction", ts: "Function | { handleEvent(...args: never[]): unknown }" });
	});

	it("are given as a function only where converting to the callback made sure of one", () => {
		expect(mapper().map(named("VoidFunction"), "result")).toEqual({ rust: "JsFunction", ts: "HostFunction" });
		expect(mapper().map(named("EventListener"), "result")).toEqual({ rust: "JsValue", ts: "unknown" });
		expect(mapper().map(named("EventHandlerNonNull"), "result")).toEqual({ rust: "JsValue", ts: "unknown" });
	});

	it("are any value where they must be constructors", () => {
		expect(mapper().map(named("CustomElementConstructor"), "argument")).toEqual({ rust: "&JsValue", ts: "unknown" });
	});
});

describe("(T or undefined)", () => {
	it("is given as an option the platform leaves undefined", () => {
		expect(mapper().map(union(named("Element"), named("undefined")), "result")).toEqual({ rust: "Option<Element>", ts: "Element | undefined" });
	});

	it("is not handed, where nothing would be null", () => {
		expect(mapper().map(union(named("Element"), named("undefined")), "argument")).toBeNull();
	});
});

describe("text and sequences", () => {
	it("hand the text of a URL as a URL too", () => {
		expect(mapper().map(named("USVString"), "argument")).toEqual({ rust: "&str", ts: "string | URL" });
		expect(mapper().map(named("USVString"), "result")).toEqual({ rust: "String", ts: "string" });
		expect(mapper().map(named("DOMString"), "argument")).toEqual({ rust: "&str", ts: "string" });
	});

	it("take and give a sequence as any iterable", () => {
		expect(mapper().map(sequence(named("Element")), "argument")).toEqual({ rust: "&[Element]", ts: "Iterable<Element>" });
		expect(mapper().map(sequence(named("Element")), "result")).toEqual({ rust: "Vec<Element>", ts: "Iterable<Element>" });
	});
});
