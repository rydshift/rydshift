import { describe, expect, it } from "vitest";
import { chooseBindings } from "./bindings.ts";
import type { Fragment, Graph, Symbol } from "./graph.ts";
import { buildModel } from "./model.ts";
import { chooseTypes } from "./plan.ts";

const text = (spelling: string): Fragment => ({ kind: "text", spelling, precise: null });
const keyword = (spelling: string): Fragment => ({ kind: "keyword", spelling, precise: null });
const named = (spelling: string, precise: string | null = null): Fragment => ({ kind: "typeIdentifier", spelling, precise });
const attribute = (spelling: string, precise: string | null = null): Fragment => ({ kind: "attribute", spelling, precise });
const identifier = (spelling: string): Fragment => ({ kind: "identifier", spelling, precise: null });

const VIEW = "s:7SwiftUI4ViewP";
const BODY = "s:7SwiftUI4ViewP4BodyQa";
const BUILDER = "s:7SwiftUI11ViewBuilderV";
const view = named("View", VIEW);
const viewBuilder = [attribute("@"), attribute("ViewBuilder", BUILDER)];
const mainActor = [attribute("@"), attribute("MainActor", "s:ScM"), text(" ")];

type Generics = Symbol["generics"];
const none: Generics = { parameters: [], constraints: [] };
const over = (name: string, depth = 0, bound: string | null = VIEW): Generics => ({
	parameters: [{ name, depth }],
	constraints: bound === null ? [] : [{ kind: "conformance", lhs: name, rhs: "View", rhsPrecise: bound }],
});

function symbol(kind: string, precise: string, path: string[], fragments: Fragment[], generics: Generics = none, parameters: Symbol["parameters"] = null, returns: Fragment[] | null = null): Symbol {
	return { kind, precise, path, fragments, parameters, returns, availability: [], access: "public", extended: null, generics };
}

const graph: Graph = {
	module: "SwiftUICore",
	symbols: [
		symbol("swift.protocol", VIEW, ["View"], [...mainActor, keyword("protocol"), text(" View")]),
		symbol("swift.associatedtype", BODY, ["View", "Body"], [keyword("associatedtype"), text(" "), identifier("Body"), text(" : "), view]),
		symbol("swift.property", "s:7SwiftUI4ViewP4body4BodyQzvp", ["View", "body"], [...viewBuilder, text(" "), ...mainActor, keyword("var"), text(" "), identifier("body"), text(": "), named("Self"), text("."), named("Body", BODY), text(" { "), keyword("get"), text(" }")]),
		symbol("swift.method", "s:7SwiftUI4ViewPAAE7padding", ["View", "padding(_:)"], [attribute("nonisolated"), text(" "), keyword("func"), text(" padding(_ length: "), named("Double", "s:Sd"), text(") -> "), keyword("some"), text(" "), view], none, [{ name: "length", fragments: [identifier("length"), text(": "), named("Double", "s:Sd")] }], [keyword("some"), text(" "), view]),
		symbol("swift.struct", BUILDER, ["ViewBuilder"], [keyword("struct"), text(" ViewBuilder")]),
		symbol("swift.type.method", "s:7SwiftUI11ViewBuilderV10buildBlockAA05EmptyB0VyFZ", ["ViewBuilder", "buildBlock()"], [keyword("static"), text(" "), keyword("func"), text(" buildBlock() -> "), named("EmptyView", "s:7SwiftUI9EmptyViewV")], none, [], [named("EmptyView", "s:7SwiftUI9EmptyViewV")]),
		symbol("swift.type.method", "s:7SwiftUI11ViewBuilderV10buildBlockyAA05TupleB0VyxxQp_tGxxQpRvzAA0B0RzlFZ", ["ViewBuilder", "buildBlock(_:)"], [keyword("static"), text(" "), keyword("func"), text(" buildBlock<"), keyword("each"), text(" Content>(_ content: "), keyword("repeat"), text(" "), keyword("each"), text(" Content) -> "), named("TupleView", "s:7SwiftUI9TupleViewV")], over("Content", 1), [], [named("TupleView", "s:7SwiftUI9TupleViewV"), text("<(repeat each Content)>")]),
		symbol("swift.struct", "s:7SwiftUI9EmptyViewV", ["EmptyView"], [keyword("struct"), text(" EmptyView")]),
		symbol("swift.struct", "s:7SwiftUI9TupleViewV", ["TupleView"], [keyword("struct"), text(" TupleView<T>")], over("T", 0, null)),
		symbol("swift.struct", "s:7SwiftUI6VStackV", ["VStack"], [keyword("struct"), text(" VStack<Content>")], over("Content")),
		symbol("swift.init", "s:7SwiftUI6VStackV7contentACyxGxyXE_tcfc", ["VStack", "init(content:)"], [keyword("init"), text("("), ...viewBuilder, text(" "), { kind: "externalParam", spelling: "content", precise: null }, text(": () -> "), named("Content"), text(")")], over("Content"), [{ name: "content", fragments: [...viewBuilder, text(" "), identifier("content"), text(": () -> "), named("Content")] }]),
		symbol("swift.struct", "s:7SwiftUI5StateV", ["State"], [keyword("struct"), text(" State<Value>")], over("Value", 0, null)),
		symbol("swift.property", "s:7SwiftUI5StateV12wrappedValuexvp", ["State", "wrappedValue"], [keyword("var"), text(" "), identifier("wrappedValue"), text(": "), named("Value"), text(" { "), keyword("get"), text(" "), keyword("nonmutating"), text(" "), keyword("set"), text(" }")]),
	],
	relationships: [
		{ kind: "requirementOf", source: BODY, target: VIEW, constraints: [] },
		{ kind: "requirementOf", source: "s:7SwiftUI4ViewP4body4BodyQzvp", target: VIEW, constraints: [] },
		{ kind: "memberOf", source: "s:7SwiftUI4ViewPAAE7padding", target: VIEW, constraints: [] },
		{ kind: "memberOf", source: "s:7SwiftUI11ViewBuilderV10buildBlockAA05EmptyB0VyFZ", target: BUILDER, constraints: [] },
		{ kind: "memberOf", source: "s:7SwiftUI11ViewBuilderV10buildBlockyAA05TupleB0VyxxQp_tGxxQpRvzAA0B0RzlFZ", target: BUILDER, constraints: [] },
		{ kind: "conformsTo", source: "s:7SwiftUI9EmptyViewV", target: VIEW, constraints: [] },
		{ kind: "conformsTo", source: "s:7SwiftUI9TupleViewV", target: VIEW, constraints: [] },
		{ kind: "conformsTo", source: "s:7SwiftUI6VStackV", target: VIEW, constraints: [] },
		{ kind: "memberOf", source: "s:7SwiftUI6VStackV7contentACyxGxyXE_tcfc", target: "s:7SwiftUI6VStackV", constraints: [] },
		{ kind: "memberOf", source: "s:7SwiftUI5StateV12wrappedValuexvp", target: "s:7SwiftUI5StateV", constraints: [] },
	],
};

const model = buildModel(new Map([["macos", [graph]], ["ios", [graph]], ["catalyst", [graph]]]));
const { types } = chooseTypes(model, { values: new Map(), rawTypes: new Map() });
const { bindings } = chooseBindings(model, types);
const binding = (what: string) => bindings.filter((found) => found.what === what);

describe("protocols a type conforms to itself", () => {
	it("binds `View` as a trait whose builder makes tuples a `TupleView` and `()` an `EmptyView`", () => {
		expect(types.get(VIEW)?.kind).toEqual({
			kind: "direct",
			mainActor: true,
			requirements: [{ access: "property", swift: "body", rust: "body", gives: VIEW, mainActor: true }],
			builder: { precise: BUILDER, tuple: "s:7SwiftUI9TupleViewV", empty: "s:7SwiftUI9EmptyViewV" },
		});
	});

	it("binds a structure generic over views with its parameter, conforming as the graph says", () => {
		expect(types.get("s:7SwiftUI6VStackV")?.kind).toEqual({ kind: "structure", parameters: [{ name: "Content", bound: VIEW }], conformances: [{ protocol: VIEW, bounds: new Map([["Content", [VIEW]]]) }] });
	});

	it("hands content a builder makes as the value Rust made", () => {
		const [made] = binding("SwiftUI.VStack.init(content:)");
		expect(made?.parameters).toEqual([{ name: "content", label: "content", type: { rust: "Content", swift: "Content" }, built: true }]);
		expect(made?.output).toEqual({ rust: "VStack<Content>", swift: "SwiftUI.VStack<Content>" });
		expect(made?.copied).toEqual([]);
	});

	it("makes what an extension of the protocol adds a method of any conformer, giving its opaque type", () => {
		const [padding] = binding("SwiftUI.View.padding(_:)");
		expect(padding?.receiver).toBe("owned");
		expect(padding?.proof).toBe("platform");
		expect(padding?.output).toEqual({ rust: "SomeView", swift: "some SwiftUI.View" });
	});

	it("holds a value of a parameter no protocol holds to `Copy`, written through a `nonmutating` setter", () => {
		const [read, written] = binding("SwiftUI.State.wrappedValue").concat(binding("SwiftUI.State.wrappedValue (set)"));
		expect(read?.copied).toEqual(["Value"]);
		expect(read?.output).toEqual({ rust: "Value", swift: "Value" });
		expect(written?.receiver).toBe("shared");
	});
});
