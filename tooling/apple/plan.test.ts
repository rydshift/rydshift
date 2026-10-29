import { describe, expect, it } from "vitest";
import type { Fragment, Graph, Symbol } from "./graph.ts";
import { buildModel, isMainActor } from "./model.ts";
import { chooseTypes, rawCandidates } from "./plan.ts";

const text = (spelling: string): Fragment => ({ kind: "text", spelling, precise: null });

function symbol(kind: string, precise: string, path: string[], fragments: Fragment[] = []): Symbol {
	return { kind, precise, path, fragments, parameters: null, returns: null, availability: [], access: "public", extended: null, generics: { parameters: [], constraints: [] } };
}

const field = (precise: string, path: string[], type: Fragment): Symbol =>
	symbol("swift.property", precise, path, [{ kind: "keyword", spelling: "var", precise: null }, text(" "), { kind: "identifier", spelling: path.at(-1) ?? "", precise: null }, text(": "), type]);

const graph: Graph = {
	module: "Foundation",
	symbols: [
		symbol("swift.class", "c:objc(cs)NSResponderish", ["NSResponderish"], [{ kind: "attribute", spelling: "@", precise: null }, { kind: "attribute", spelling: "MainActor", precise: "s:ScM" }]),
		symbol("swift.class", "c:objc(cs)NSButtonish", ["NSButtonish"]),
		symbol("swift.enum", "c:@E@NSOrder", ["Order"]),
		symbol("swift.enum.case", "c:@E@NSOrder@NSOrderedSame", ["Order", "orderedSame"]),
		symbol("swift.struct", "c:@E@NSOptions", ["Options"]),
		symbol("swift.type.property", "c:@E@NSOptions@NSOptionsLoud", ["Options", "loud"]),
		symbol("swift.struct", "c:@S@_NSRange", ["NSRange"]),
		field("c:@S@_NSRange@FI@location", ["NSRange", "location"], { kind: "typeIdentifier", spelling: "Int", precise: "s:Si" }),
		field("c:@S@_NSRange@FI@length", ["NSRange", "length"], { kind: "typeIdentifier", spelling: "Int", precise: "s:Si" }),
		symbol("swift.enum", "s:10Foundation5StyleO", ["Style"]),
		symbol("swift.enum.case", "s:10Foundation5StyleO5plainyA2CmF", ["Style", "plain"]),
		symbol("swift.struct", "s:10Foundation3URLV", ["URL"]),
		symbol("swift.struct", "c:@T@NSNotificationName", ["NSNotification", "Name"]),
		symbol("swift.struct", "c:@T@CGPDFArrayRef", ["CGPDFArrayRef"]),
	],
	relationships: [
		{ kind: "inheritsFrom", source: "c:objc(cs)NSButtonish", target: "c:objc(cs)NSResponderish", constraints: [] },
		{ kind: "memberOf", source: "c:@E@NSOrder@NSOrderedSame", target: "c:@E@NSOrder", constraints: [] },
		{ kind: "memberOf", source: "c:@E@NSOptions@NSOptionsLoud", target: "c:@E@NSOptions", constraints: [] },
		{ kind: "conformsTo", source: "c:@E@NSOptions", target: "s:s9OptionSetP", constraints: [] },
		{ kind: "memberOf", source: "c:@S@_NSRange@FI@location", target: "c:@S@_NSRange", constraints: [] },
		{ kind: "memberOf", source: "c:@S@_NSRange@FI@length", target: "c:@S@_NSRange", constraints: [] },
		{ kind: "memberOf", source: "s:10Foundation5StyleO5plainyA2CmF", target: "s:10Foundation5StyleO", constraints: [] },
		{ kind: "conformsTo", source: "c:@T@NSNotificationName", target: "s:SY", constraints: [] },
	],
};

const model = buildModel(new Map([["macos", [graph]], ["ios", [graph]], ["catalyst", [graph]]]));

describe("plan", () => {
	it("follows a class's isolation to the class it inherits it from", () => {
		const button = model.declarations.get("c:objc(cs)NSButtonish");
		expect(button !== undefined && isMainActor(model, button)).toBe(true);
	});

	it("binds each type as what it is", () => {
		const raw = {
			values: new Map([["c:@E@NSOrder@NSOrderedSame", 0n], ["c:@E@NSOptions@NSOptionsLoud", 1n]]),
			rawTypes: new Map([["c:@E@NSOrder", "Swift.Int"], ["c:@E@NSOptions", "Swift.UInt"]]),
		};
		expect(rawCandidates(model).map((candidate) => candidate.precise)).toEqual(["c:@E@NSOrder", "c:@E@NSOptions"]);
		const { types } = chooseTypes(model, raw);
		const kinds = Object.fromEntries([...types.values()].map((type) => [type.rust, type.kind]));
		expect(kinds.NsButtonish).toEqual({ kind: "class", mainActor: true, superclass: "c:objc(cs)NSResponderish" });
		expect(kinds.Order).toMatchObject({ kind: "raw", options: false, rawType: "isize", constants: [{ rust: "ORDERED_SAME", swift: "orderedSame" }] });
		expect(kinds.Options).toMatchObject({ kind: "raw", options: true, rawType: "usize", constants: [{ rust: "LOUD" }] });
		expect(kinds.NsRange).toMatchObject({ kind: "record", fields: [{ rust: "location", type: { rust: "isize" } }, { rust: "length", type: { rust: "isize" } }] });
		expect(kinds.Style).toEqual({ kind: "cases", cases: [{ swift: "plain", rust: "Plain" }] });
		expect(kinds.Url).toEqual({ kind: "structure", parameters: [], conformances: [] });
	});

	it("binds a typed enumeration as a structure, and no other typedef of C's", () => {
		const { types, skipped } = chooseTypes(model, { values: new Map(), rawTypes: new Map() });
		expect(types.get("c:@T@NSNotificationName")?.kind).toEqual({ kind: "structure", parameters: [], conformances: [] });
		expect(types.has("c:@T@CGPDFArrayRef")).toBe(false);
		expect(skipped).toContainEqual({ what: "Foundation.CGPDFArrayRef", reason: "a typedef of C's that is no typed enumeration" });
	});

	it("leaves out a raw value whose raw type the probe did not read", () => {
		const { types, skipped } = chooseTypes(model, { values: new Map(), rawTypes: new Map() });
		expect(types.has("c:@E@NSOrder")).toBe(false);
		expect(skipped).toContainEqual({ what: "Foundation.Order", reason: "a raw value of `no type`" });
	});
});
