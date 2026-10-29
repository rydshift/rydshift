import { describe, expect, it } from "vitest";
import { ALWAYS, type Availability, NEVER, type Since, sinceOn } from "./model.ts";
import { availableText, needsToken, swiftAvailable, tokenName } from "./tokens.ts";
import type { Symbol } from "./graph.ts";

const since = (major: number, minor = 0): Since => ({ kind: "version", version: { major, minor } });

describe("availability", () => {
	it("reads a platform's availability from its own domain, Catalyst from iOS's where it has none", () => {
		const symbol: Symbol = {
			kind: "swift.property",
			precise: "c:objc(cs)NSDateComponents(py)repeatedDay",
			path: ["NSDateComponents", "isRepeatedDay"],
			fragments: [],
			parameters: null,
			returns: null,
			availability: [{ domain: "iOS", introduced: { major: 26, minor: 0 }, deprecated: false, unavailable: false }],
			access: "open",
			extended: null,
			generic: false,
			generics: { parameters: [], constraints: [] },
		};
		expect(sinceOn(symbol, "ios")).toEqual(since(26));
		expect(sinceOn(symbol, "catalyst")).toEqual(since(26));
		expect(sinceOn(symbol, "macos")).toEqual(ALWAYS);
		expect(sinceOn({ ...symbol, availability: [{ domain: "macCatalyst", introduced: null, deprecated: false, unavailable: true }] }, "catalyst")).toEqual(NEVER);
	});

	it("names a token by where it proves the platform has what it proves", () => {
		const everywhere: Availability = { macos: since(26), ios: since(26), catalyst: since(26) };
		expect(tokenName(everywhere)).toBe("Since26_0");
		expect(availableText(everywhere)).toBe("macOS 26.0, iOS 26.0, macCatalyst 26.0");
		const mac: Availability = { macos: since(15, 4), ios: NEVER, catalyst: NEVER };
		expect(tokenName(mac)).toBe("SinceMacos15_4");
		expect(swiftAvailable(mac)).toBe("macOS 15.4, *");
		// A platform whose baseline has it is written at its baseline.
		const later: Availability = { macos: since(26), ios: ALWAYS, catalyst: since(13) };
		expect(tokenName(later)).toBe("SinceMacos26_0Ios18_0Catalyst18_0");
	});

	it("takes a token only where something is newer than the baseline", () => {
		expect(needsToken({ macos: since(10, 15), ios: since(13), catalyst: since(13) })).toBe(false);
		expect(needsToken({ macos: since(15, 1), ios: ALWAYS, catalyst: ALWAYS })).toBe(true);
	});
});
