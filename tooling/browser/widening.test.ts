import { describe, expect, it } from "vitest";
import type { IdlType, Member } from "./idl.ts";
import type { Interface, Model } from "./model.ts";
import type { Support } from "./support.ts";
import { covers, widened } from "./widening.ts";

function named(name: string, nullable = false): IdlType {
	return { generic: "", nullable, union: false, name, parts: [], extAttrs: [] };
}

function promise(type: IdlType): IdlType {
	return { generic: "Promise", nullable: false, union: false, name: null, parts: [type], extAttrs: [] };
}

function interfaceNamed(name: string, inherits: string | null): Interface {
	return { name, kind: "interface", inherits, members: [], exposure: new Set(["Window"]), spec: "test", globals: [], withoutObject: false };
}

const MODEL: Model = {
	interfaces: new Map([
		["CSSStyleDeclaration", interfaceNamed("CSSStyleDeclaration", null)],
		["CSSFontFaceDescriptors", interfaceNamed("CSSFontFaceDescriptors", "CSSStyleDeclaration")],
		["FileList", interfaceNamed("FileList", null)],
	]),
	dictionaries: new Map(),
	enums: new Map(),
	typedefs: new Map(),
	callbacks: new Map(),
	mixins: new Map(),
};

function shipped(key: string, widely: boolean, since: Record<string, number>): Support {
	return { key, widely, engines: [], versions: "", since: new Map(Object.entries(since)) };
}

const SUPPORT = new Map([
	["api.CSSStyleDeclaration", shipped("api.CSSStyleDeclaration", true, { chrome: 1, firefox: 1, safari: 1 })],
	// Blink has no `CSSFontFaceDescriptors`, and Gecko gave the plain declaration before it.
	["api.CSSFontFaceDescriptors", shipped("api.CSSFontFaceDescriptors", false, { firefox: 150, safari: 26 })],
	["api.FileList", shipped("api.FileList", true, { chrome: 2, firefox: 3, safari: 4 })],
]);
const TABLE = { of: (key: string) => SUPPORT.get(key) ?? null };

const STYLE = shipped("api.CSSFontFaceRule.style", true, { chrome: 1, firefox: 3, safari: 3 });

function attribute(name: string, type: IdlType, readonly = true): Member {
	return { kind: "attribute", name, type, readonly, isStatic: false, extAttrs: [] };
}

describe("covers", () => {
	it("holds where every browser that ships the member shipped the type no later", () => {
		const member = shipped("member", false, { chrome: 10, firefox: 20 });
		expect(covers(shipped("type", false, { chrome: 10, firefox: 5, safari: 1 }), member)).toBe(true);
		expect(covers(shipped("type", false, { chrome: 11, firefox: 5 }), member)).toBe(false);
		expect(covers(shipped("type", false, { firefox: 5 }), member)).toBe(false);
	});
});

describe("widened", () => {
	it("gives the interface every engine that ships the member gives", () => {
		const member = widened(MODEL, TABLE, attribute("style", named("CSSFontFaceDescriptors")), STYLE);
		expect(member.kind === "attribute" && member.type.name).toBe("CSSStyleDeclaration");
	});

	it("widens what a promise settles to, and keeps what may be null", () => {
		const operation: Member = { kind: "operation", name: "load", type: promise(named("CSSFontFaceDescriptors", true)), arguments: [], isStatic: false, special: "", extAttrs: [] };
		const member = widened(MODEL, TABLE, operation, STYLE);
		expect(member.kind === "operation" && member.type.parts[0]).toMatchObject({ name: "CSSStyleDeclaration", nullable: true });
	});

	it("keeps an interface every engine has had for 30 months, whatever the releases say", () => {
		const declared = attribute("files", named("FileList", true), false);
		expect(widened(MODEL, TABLE, declared, shipped("api.HTMLInputElement.files", true, { chrome: 2, firefox: 3, safari: 3 }))).toBe(declared);
	});

	it("refuses a setter of a type an engine that ships it does not give", () => {
		expect(() => widened(MODEL, TABLE, attribute("style", named("CSSFontFaceDescriptors"), false), STYLE)).toThrow("`style`");
	});
});
