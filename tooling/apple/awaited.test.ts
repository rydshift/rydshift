import { describe, expect, it } from "vitest";
import { awaitedForm } from "./awaited.ts";
import type { Fragment } from "./graph.ts";
import { ALWAYS, type Declaration } from "./model.ts";

const text = (spelling: string): Fragment => ({ kind: "text", spelling, precise: null });
const named = (spelling: string, precise: string): Fragment => ({ kind: "typeIdentifier", spelling, precise });
const DATA = named("Data", "s:10Foundation4DataV");
const ERROR = named("Error", "s:s5ErrorP");

function method(precise: string, title: string, parameters: Declaration["parameters"]): Declaration {
	return {
		precise,
		kind: "swift.method",
		module: "Foundation",
		home: "Foundation",
		path: ["NSThing", title],
		fragments: [],
		parameters,
		returns: [text("()")],
		availability: { macos: ALWAYS, ios: ALWAYS, catalyst: ALWAYS },
		deprecated: false,
		generic: false,
		generics: { parameters: [], constraints: [] },
		access: "public",
		order: 0,
	};
}

describe("awaited", () => {
	it("awaits a method without its completion handler, giving what the handler is handed and throwing its error", () => {
		const declaration = method("c:objc(cs)NSThing(im)loadWithName:completionHandler:", "load(name:completionHandler:)", [
			{ name: "name", fragments: [{ kind: "internalParam", spelling: "name", precise: null }, text(": "), named("String", "s:SS")] },
			{ name: "completionHandler", fragments: [{ kind: "internalParam", spelling: "completionHandler", precise: null }, text(": @escaping ("), DATA, text("?, ("), { kind: "keyword", spelling: "any", precise: null }, text(" "), ERROR, text(")?) -> "), named("Void", "s:s4Voida")] },
		]);
		const awaited = awaitedForm(declaration);
		expect(awaited?.path).toEqual(["NSThing", "load(name:)"]);
		expect(awaited?.parameters?.map((parameter) => parameter.name)).toEqual(["name"]);
		expect(awaited?.returns).toEqual([DATA]);
		expect(awaited?.fragments.map((fragment) => fragment.spelling)).toEqual(["async", "throws"]);
	});

	it("awaits nothing of a method of Swift's, or of one whose last parameter is no completion handler", () => {
		const handler: NonNullable<Declaration["parameters"]>[number] = { name: "completionHandler", fragments: [{ kind: "internalParam", spelling: "completionHandler", precise: null }, text(": @escaping () -> "), named("Void", "s:s4Voida")] };
		expect(awaitedForm(method("s:10Foundation7NSThingC5reset", "reset(completionHandler:)", [handler]))).toBeNull();
		expect(awaitedForm(method("c:objc(cs)NSThing(im)resetWithBlock:", "reset(block:)", [{ ...handler, name: "block" }]))).toBeNull();
	});
});
