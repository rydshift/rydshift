import { describe, expect, it } from "vitest";
import type { Fragment, Graph, Symbol } from "./graph.ts";
import { buildModel } from "./model.ts";
import { chooseTypes } from "./plan.ts";
import { chooseRequirements } from "./protocols.ts";
import { parseType } from "./types.ts";

const text = (spelling: string): Fragment => ({ kind: "text", spelling, precise: null });
const keyword = (spelling: string): Fragment => ({ kind: "keyword", spelling, precise: null });
const mainActor: Fragment[] = [{ kind: "attribute", spelling: "@", precise: null }, { kind: "attribute", spelling: "MainActor", precise: "s:ScM" }];
const window: Fragment = { kind: "typeIdentifier", spelling: "NSWindowish", precise: "c:objc(cs)NSWindowish" };
const bool: Fragment = { kind: "typeIdentifier", spelling: "Bool", precise: "s:Sb" };

function symbol(kind: string, precise: string, path: string[], fragments: Fragment[] = [], parameters: Symbol["parameters"] = null, returns: Fragment[] | null = null): Symbol {
	return { kind, precise, path, fragments, parameters, returns, availability: [], access: "public", extended: null, generics: { parameters: [], constraints: [] } };
}

/** A method of `NSWindowDelegatish` taking the window, `sender`. */
function asking(precise: string, title: string, isolated: boolean, returns: Fragment[]): Symbol {
	const sender = { name: "sender", fragments: [{ kind: "internalParam", spelling: "sender", precise: null }, text(": "), window] };
	return symbol("swift.method", precise, ["NSWindowDelegatish", title], [...(isolated ? mainActor : []), keyword("func"), text(" x(_ sender: "), window, text(")")], [sender], returns);
}

const shouldClose = "c:objc(pl)NSWindowDelegatish(im)windowShouldClose:";
const didResize = "c:objc(pl)NSWindowDelegatish(im)windowDidResize:";
const elsewhere = "c:objc(pl)NSWindowDelegatish(im)windowDidMove:";
const helper = "s:NSWindowDelegatish4mainyyFZ";

const graph: Graph = {
	module: "AppKit",
	symbols: [
		symbol("swift.class", "c:objc(cs)NSWindowish", ["NSWindowish"], mainActor),
		symbol("swift.protocol", "c:objc(pl)NSWindowDelegatish", ["NSWindowDelegatish"], [keyword("protocol"), text(" NSWindowDelegatish")]),
		asking(shouldClose, "windowShouldClose(_:)", true, [bool]),
		asking(didResize, "windowDidResize(_:)", true, [text("()")]),
		asking(elsewhere, "windowDidMove(_:)", false, [text("()")]),
		symbol("swift.type.method", helper, ["NSWindowDelegatish", "main()"], [...mainActor, keyword("static"), text(" "), keyword("func"), text(" main()")], [], [text("()")]),
	],
	relationships: [
		{ kind: "optionalRequirementOf", source: shouldClose, target: "c:objc(pl)NSWindowDelegatish", constraints: [] },
		{ kind: "requirementOf", source: didResize, target: "c:objc(pl)NSWindowDelegatish", constraints: [] },
		{ kind: "optionalRequirementOf", source: elsewhere, target: "c:objc(pl)NSWindowDelegatish", constraints: [] },
		// What an extension of the protocol adds, which no conforming type has to have.
		{ kind: "memberOf", source: helper, target: "c:objc(pl)NSWindowDelegatish", constraints: [] },
	],
};

const model = buildModel(new Map([["macos", [graph]], ["ios", []], ["catalyst", []]]));
const { types } = chooseTypes(model, { values: new Map(), rawTypes: new Map() });

describe("protocols", () => {
	it("binds `any` of a protocol as a handle, which a delegate property takes", () => {
		expect(types.get("AppKit:c:objc(pl)NSWindowDelegatish")?.kind).toEqual({ kind: "protocol", mainActor: false });
		const read = parseType([text("(any "), { kind: "typeIdentifier", spelling: "NSWindowDelegatish", precise: "c:objc(pl)NSWindowDelegatish" }, text(")?")]);
		expect(read).toEqual({ kind: "optional", inner: { kind: "named", precise: "c:objc(pl)NSWindowDelegatish", spelling: "NSWindowDelegatish", arguments: [] } });
	});

	it("makes each requirement of the main actor's a method of the trait, and nothing an extension adds", () => {
		const { requirements, unadoptable, skipped } = chooseRequirements(model, types);
		expect(unadoptable.size).toBe(0);
		expect(requirements.map((requirement) => [requirement.spelled, requirement.optional, requirement.output?.rust ?? null, requirement.parameters.map((parameter) => parameter.type.rust)])).toEqual([
			["windowShouldClose(_:)", true, "bool", ["NsWindowish"]],
			["windowDidResize(_:)", false, null, ["NsWindowish"]],
		]);
		// An optional requirement the platform may call elsewhere is left out, and the adapter
		// does not respond to it.
		expect(skipped.map((skip) => skip.what)).toEqual(["AppKit.NSWindowDelegatish.windowDidMove(_:)"]);
	});

	it("holds no type able to conform to a protocol one of whose required requirements is left out", () => {
		const isolated = buildModel(new Map([["macos", [{ ...graph, relationships: [...graph.relationships, { kind: "requirementOf", source: elsewhere, target: "c:objc(pl)NSWindowDelegatish", constraints: [] }].filter((relation) => !(relation.source === elsewhere && relation.kind === "optionalRequirementOf")) }]], ["ios", []], ["catalyst", []]]));
		const chosen = chooseTypes(isolated, { values: new Map(), rawTypes: new Map() });
		const { requirements, unadoptable } = chooseRequirements(isolated, chosen.types);
		expect([...unadoptable.values()]).toEqual(["its required `AppKit.NSWindowDelegatish.windowDidMove(_:)` is left out: a requirement not of the main actor, which the platform may call on another thread"]);
		expect(requirements).toEqual([]);
	});
});
