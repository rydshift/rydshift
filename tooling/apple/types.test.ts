import { describe, expect, it } from "vitest";
import type { Fragment } from "./graph.ts";
import { type Bound, mapType, parameterType, parseType } from "./types.ts";

const text = (spelling: string): Fragment => ({ kind: "text", spelling, precise: null });
const named = (spelling: string, precise: string): Fragment => ({ kind: "typeIdentifier", spelling, precise });
const STRING = named("String", "s:SS");
const INT = named("Int", "s:Si");

const handles: Record<string, Bound> = {
	"c:objc(cs)NSString": { rust: "NsString", swift: "Foundation.NSString", handle: true, class: true, opaque: false, parameters: 0 },
	"c:@S@_NSRange": { rust: "NsRange", swift: "Foundation.NSRange", handle: false, class: false, opaque: false, parameters: 0 },
	"c:objc(cs)NSObject": { rust: "NsObject", swift: "ObjectiveC.NSObject", handle: true, class: true, opaque: false, parameters: 0 },
};
const bound = (precise: string) => handles[precise] ?? null;

describe("types", () => {
	it("reads optionals, arrays and nested names", () => {
		expect(parseType([text("["), STRING, text("]?")])).toEqual({ kind: "optional", inner: { kind: "array", element: { kind: "named", precise: "s:SS", spelling: "String", arguments: [] } } });
		expect(parseType([named("NSString", "c:objc(cs)NSString"), text("."), named("CompareOptions", "c:@E@NSStringCompareOptions")])).toEqual({
			kind: "named",
			precise: "c:@E@NSStringCompareOptions",
			spelling: "CompareOptions",
			arguments: [],
		});
	});

	it("reads a parameter's type after its name", () => {
		expect(parameterType([{ kind: "identifier", spelling: "separator", precise: null }, text(": "), STRING])).toEqual({ kind: "named", precise: "s:SS", spelling: "String", arguments: [] });
	});

	it("says why a type does not cross", () => {
		expect(parseType([text("["), STRING, text(" : "), INT, text("]")])).toEqual({ kind: "unsupported", reason: "a dictionary" });
		expect(parseType([text("("), INT, text(") throws -> "), INT])).toEqual({ kind: "unsupported", reason: "a closure that throws" });
		expect(parseType([{ kind: "keyword", spelling: "inout", precise: null }, text(" "), INT])).toEqual({ kind: "unsupported", reason: "a parameter Swift writes back to (`inout`)" });
	});

	it("maps text, bytes and handles as a binding takes and gives them", () => {
		const string = parseType([STRING]);
		expect(mapType(string, "parameter", bound)).toEqual({ rust: "&str", swift: "Swift.String" });
		expect(mapType(string, "output", bound)).toEqual({ rust: "String", swift: "Swift.String" });
		const handle = parseType([named("NSString", "c:objc(cs)NSString")]);
		expect(mapType(handle, "parameter", bound)).toEqual({ rust: "&NsString", swift: "Foundation.NSString" });
		const record = parseType([named("NSRange", "c:@S@_NSRange")]);
		expect(mapType(record, "parameter", bound)).toEqual({ rust: "NsRange", swift: "Foundation.NSRange" });
		expect(mapType(parseType([text("["), STRING, text("]")]), "parameter", bound)).toEqual({ rust: "&[&str]", swift: "Swift.Array<Swift.String>" });
	});

	it("maps a tuple as a tuple of its parts, inside which Swift converts no CGFloat", () => {
		const pair = parseType([text("("), STRING, text(", "), named("NSString", "c:objc(cs)NSString"), text(")")]);
		expect(mapType(pair, "output", bound)).toEqual({ rust: "(String, NsString)", swift: "(Swift.String, Foundation.NSString)" });
		expect(mapType(pair, "parameter", bound)).toEqual({ rust: "(&str, &NsString)", swift: "(Swift.String, Foundation.NSString)" });
		const measured = parseType([text("("), named("CGFloat", "s:14CoreFoundation7CGFloatV"), text(", "), INT, text(")")]);
		expect(mapType(measured, "output", bound)).toEqual({ skipped: "a `CGFloat` inside an optional, an array or a tuple, which Swift does not convert" });
	});

	it("takes a CGFloat as a Double only where Swift converts it", () => {
		const float = named("CGFloat", "s:14CoreFoundation7CGFloatV");
		expect(mapType(parseType([float]), "output", bound)).toEqual({ rust: "f64", swift: "Swift.Double" });
		expect(mapType(parseType([float, text("?")]), "output", bound)).toEqual({ skipped: "a `CGFloat` inside an optional, an array or a tuple, which Swift does not convert" });
	});

	it("leaves out what no Rust type crosses as", () => {
		expect(mapType(parseType([named("UInt", "s:Su")]), "output", bound)).toEqual({ skipped: "a `UInt`, which no Rust integer crosses as" });
		expect(mapType(parseType([text("["), named("UInt8", "s:s5UInt8V"), text("]")]), "output", bound)).toEqual({ skipped: "an array of `UInt8`, which `[u8]` crosses as `Data`" });
		expect(mapType(parseType([named("NSCoder", "c:objc(cs)NSCoder")]), "parameter", bound)).toEqual({ skipped: "`NSCoder`, which is not bound" });
	});

	it("takes an object where Swift takes `Any`, and gives none back", () => {
		const any = parseType([{ kind: "keyword", spelling: "Any", precise: null }, text("?")]);
		expect(mapType(any, "parameter", bound)).toEqual({ rust: "Option<&NsObject>", swift: "Swift.Optional<ObjectiveC.NSObject>" });
		expect(mapType(any, "output", bound)).toEqual({ skipped: "`Any`" });
	});

	it("takes a closure as a boxed `FnMut`, called when its type says", () => {
		const word = (spelling: string): Fragment => ({ kind: "attribute", spelling, precise: null });
		const during = parseType([text("("), STRING, text(") -> "), INT]);
		expect(during).toMatchObject({ kind: "function", delivery: "during" });
		expect(mapType(during, "parameter", bound)).toEqual({ rust: "Box<dyn FnMut(String) -> isize>", swift: "(Swift.String) -> Swift.Int" });
		const hopped = parseType([word("@escaping"), text(" "), word("@Sendable"), text(" () -> "), named("Void", "s:s4Voida")]);
		expect(hopped).toMatchObject({ kind: "function", delivery: "hopped" });
		const main = parseType([word("@escaping"), text(" ("), named("NSString", "c:objc(cs)NSString"), text(") -> ()")]);
		expect(mapType(main, "parameter", bound)).toEqual({ rust: "Box<dyn FnMut(NsString)>", swift: "@escaping (Foundation.NSString) -> ()" });
		const sent = parseType([word("@escaping"), text(" "), word("@Sendable"), text(" ("), named("NSString", "c:objc(cs)NSString"), text(") -> ()")]);
		expect(mapType(sent, "parameter", bound)).toEqual({ skipped: "a closure called on another thread that takes `NsString`, a class's" });
	});
});
