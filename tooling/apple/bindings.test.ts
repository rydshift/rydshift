import { describe, expect, it } from "vitest";
import { chooseBindings } from "./bindings.ts";
import { renderBinding } from "./render.ts";
import type { Fragment, Graph, Symbol } from "./graph.ts";
import { buildModel } from "./model.ts";
import { chooseTypes } from "./plan.ts";

const text = (spelling: string): Fragment => ({ kind: "text", spelling, precise: null });
const keyword = (spelling: string): Fragment => ({ kind: "keyword", spelling, precise: null });
const string: Fragment = { kind: "typeIdentifier", spelling: "String", precise: "s:SS" };

function symbol(kind: string, precise: string, path: string[], fragments: Fragment[] = [], parameters: Symbol["parameters"] = null): Symbol {
	return { kind, precise, path, fragments, parameters, returns: parameters === null ? null : [text("()")], availability: [], access: "public", extended: null, generics: { parameters: [], constraints: [] } };
}

const identify = "c:objc(pl)NSIdentifiable(im)setIdentifier:";
const encode = "c:objc(pl)NSCodingish(im)encodeName:";
const fetch = "c:objc(cs)NSViewish(im)fetch";
const reset = "c:objc(cs)NSViewish(im)resetWithCompletionHandler:";
const resetAwaited = "s:NSViewish5reset";

const graph: Graph = {
	module: "AppKit",
	symbols: [
		symbol("swift.class", "c:objc(cs)NSViewish", ["NSViewish"], [{ kind: "attribute", spelling: "@", precise: null }, { kind: "attribute", spelling: "MainActor", precise: "s:ScM" }]),
		symbol("swift.class", "c:objc(cs)NSButtonish", ["NSButtonish"]),
		symbol("swift.protocol", "c:objc(pl)NSIdentifiable", ["NSIdentifiable"]),
		symbol("swift.method", identify, ["NSIdentifiable", "setIdentifier(_:)"], [keyword("func"), text(" setIdentifier(_ identifier: "), string, text(")")], [{ name: "identifier", fragments: [{ kind: "internalParam", spelling: "identifier", precise: null }, text(": "), string] }]),
		{ ...symbol("swift.method", fetch, ["NSViewish", "fetch()"], [keyword("func"), text(" fetch() "), keyword("async"), text(" "), keyword("throws"), text(" -> "), string], []), returns: [string] },
		symbol("swift.method", reset, ["NSViewish", "reset(completionHandler:)"], [keyword("func"), text(" reset(completionHandler: "), keyword("@escaping"), text(" () -> "), { kind: "typeIdentifier", spelling: "Void", precise: "s:s4Voida" }, text(")")], [
			{ name: "completionHandler", fragments: [{ kind: "internalParam", spelling: "completionHandler", precise: null }, text(": () -> "), { kind: "typeIdentifier", spelling: "Void", precise: "s:s4Voida" }] },
		]),
		symbol("swift.method", resetAwaited, ["NSViewish", "reset()"], [keyword("func"), text(" reset() "), keyword("async")], []),
	],
	relationships: [
		{ kind: "inheritsFrom", source: "c:objc(cs)NSButtonish", target: "c:objc(cs)NSViewish", constraints: [] },
		{ kind: "conformsTo", source: "c:objc(cs)NSViewish", target: "c:objc(pl)NSIdentifiable", constraints: [] },
		{ kind: "conformsTo", source: "c:objc(cs)NSButtonish", target: "c:objc(pl)NSIdentifiable", constraints: [] },
		{ kind: "requirementOf", source: identify, target: "c:objc(pl)NSIdentifiable", constraints: [] },
		{ kind: "conformsTo", source: "c:objc(cs)NSViewish", target: "c:objc(pl)NSCodingish", constraints: [] },
		{ kind: "memberOf", source: fetch, target: "c:objc(cs)NSViewish", constraints: [] },
		{ kind: "memberOf", source: reset, target: "c:objc(cs)NSViewish", constraints: [] },
		{ kind: "memberOf", source: resetAwaited, target: "c:objc(cs)NSViewish", constraints: [] },
	],
};

/** Foundation's protocol, which AppKit's class conforms to. */
const foundation: Graph = {
	module: "Foundation",
	symbols: [
		symbol("swift.protocol", "c:objc(pl)NSCodingish", ["NSCodingish"]),
		symbol("swift.method", encode, ["NSCodingish", "encodeName(_:)"], [keyword("func"), text(" encodeName(_ name: "), string, text(")")], [{ name: "name", fragments: [{ kind: "internalParam", spelling: "name", precise: null }, text(": "), string] }]),
	],
	relationships: [{ kind: "requirementOf", source: encode, target: "c:objc(pl)NSCodingish", constraints: [] }],
};

const model = buildModel(new Map([["macos", [foundation, graph]], ["ios", []], ["catalyst", []]]));

describe("bindings", () => {
	it("binds a protocol's requirement on the class nearest the root that conforms to it", () => {
		const { types } = chooseTypes(model, { values: new Map(), rawTypes: new Map() });
		const { bindings } = chooseBindings(model, types);
		// What AppKit declares is identified within it.
		const required = bindings.filter((binding) => binding.precise.startsWith(`AppKit:${identify}`));
		expect(required.map((binding) => [binding.what, binding.owner, binding.precise])).toEqual([
			["AppKit.NSViewish.setIdentifier(_:)", "AppKit:c:objc(cs)NSViewish", `AppKit:${identify}@AppKit:c:objc(cs)NSViewish`],
		]);
		// The class's witness runs where the class does: on the main actor, as its receiver proves.
		expect(required.map((binding) => [binding.mainActor, binding.isolation, binding.proof])).toEqual([[true, null, null]]);
	});

	it("writes a requirement of an earlier module's protocol in its class's module, which names the class", () => {
		const { types } = chooseTypes(model, { values: new Map(), rawTypes: new Map() });
		const { bindings } = chooseBindings(model, types);
		const required = bindings.filter((binding) => binding.precise.startsWith(encode));
		expect(required.map((binding) => [binding.what, binding.module])).toEqual([["AppKit.NSViewish.encodeName(_:)", "appkit"]]);
	});

	it("binds what Swift awaits as a binding that gives a `Pending` of what it gives", () => {
		const { types } = chooseTypes(model, { values: new Map(), rawTypes: new Map() });
		const { bindings } = chooseBindings(model, types);
		const awaited = bindings.find((binding) => binding.precise.startsWith(`AppKit:${fetch}`));
		expect(awaited === undefined ? null : [awaited.awaited, awaited.throws]).toEqual([true, true]);
		if (awaited === undefined) return;
		const rendered = renderBinding(awaited, "fetch", "impl");
		expect(rendered).toContain("async");
		expect(rendered).toContain("-> Pending<Result<String, Error>>");
	});

	it("binds what Swift awaits in place of the member that hands it to a completion handler", () => {
		const { types } = chooseTypes(model, { values: new Map(), rawTypes: new Map() });
		const { bindings, skipped } = chooseBindings(model, types);
		const resets = bindings.filter((binding) => binding.base === "reset");
		expect(resets.map((binding) => [binding.what, binding.awaited])).toEqual([["AppKit.NSViewish.reset()", true]]);
		expect(skipped).toContainEqual({ what: "AppKit.NSViewish.reset(completionHandler:)", reason: "Swift awaits it too, which is bound" });
	});
});
