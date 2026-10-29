import { describe, expect, it } from "vitest";
import type { Binding } from "./bindings.ts";
import { ALWAYS } from "./model.ts";
import type { BoundType, RustModule } from "./plan.ts";
import { scopedTypes } from "./scope.ts";

const presence = { macos: ALWAYS, ios: ALWAYS, catalyst: ALWAYS };

function type(precise: string, module: RustModule, swift: string, superclass: string | null = null): BoundType {
	return { precise, rust: swift.split(".").at(-1) ?? swift, module, swift, presence, kind: { kind: "class", mainActor: false, superclass } };
}

function binding(owner: string | null, module: RustModule, references: string[]): Binding {
	return {
		precise: `${owner}.member`,
		what: `${owner}.member`,
		owner,
		module,
		operation: "method",
		spelled: "member()",
		base: "member",
		labels: [],
		set: false,
		throws: false,
		awaited: false,
		mainActor: false,
		isolation: null,
		availability: presence,
		declaredIn: null,
		receiver: "shared",
		proof: null,
		token: null,
		delivery: null,
		parameters: [],
		copied: [],
		output: null,
		references: new Set(references),
	};
}

describe("scope", () => {
	it("binds Foundation's services and what the other frameworks name, and none of the rest of it", () => {
		const types = new Map(
			[
				type("panel", "appkit", "AppKit.NSOpenPanel"),
				type("url", "foundation", "Foundation.NSURL", "object"),
				type("object", "foundation", "ObjectiveC.NSObject"),
				type("session", "foundation", "Foundation.URLSession"),
				type("date", "foundation", "Foundation.NSDate"),
				type("calendar", "foundation", "Foundation.NSCalendar"),
			].map((bound) => [bound.precise, bound]),
		);
		// What a type of Foundation's that is reached names reaches nothing more.
		const bindings = [binding("panel", "appkit", ["url"]), binding("url", "foundation", ["date"]), binding("date", "foundation", ["calendar"])];
		const { types: kept, skipped } = scopedTypes(types, bindings);
		expect([...kept.keys()].sort()).toEqual(["object", "panel", "session", "url"]);
		expect(skipped.map((skip) => skip.what).sort()).toEqual(["Foundation.NSCalendar", "Foundation.NSDate"]);
	});
});
