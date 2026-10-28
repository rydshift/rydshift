import { describe, expect, it } from "vitest";
import { featureName } from "./tokens.ts";

describe("feature names", () => {
	it("names a feature's token by its interface and member", () => {
		expect(featureName("Navigator", "share")).toBe("NavigatorShare");
		expect(featureName("EyeDropper", null)).toBe("EyeDropper");
	});
});
