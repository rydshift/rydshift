import { describe, expect, it } from "vitest";
import { escaped, featureName, fileName, memberName, snakeCase, typeName, variantName, words } from "./names.ts";

describe("names", () => {
	it("splits an identifier into words, a run of capitals before a capitalised word being one", () => {
		expect(words("HTMLButtonElement")).toEqual(["HTML", "Button", "Element"]);
		expect(words("querySelectorAll")).toEqual(["query", "Selector", "All"]);
		expect(words("WebGL2RenderingContext")).toEqual(["Web", "GL", "2", "Rendering", "Context"]);
	});

	it("names a type in upper camel case", () => {
		expect(typeName("HTMLButtonElement")).toBe("HtmlButtonElement");
		expect(typeName("DOMException")).toBe("DomException");
		expect(typeName("XMLHttpRequest")).toBe("XmlHttpRequest");
	});

	it("names a member in snake case, past Rust's keywords", () => {
		expect(snakeCase("querySelector")).toBe("query_selector");
		expect(memberName("textContent")).toBe("text_content");
		expect(memberName("type")).toBe("type_");
		expect(memberName("continue")).toBe("continue_");
		expect(escaped("2d")).toBe("n2d");
		expect(escaped("")).toBe("value_");
	});

	it("names an enumeration's value as a variant", () => {
		expect(variantName("no-referrer-when-downgrade")).toBe("NoReferrerWhenDowngrade");
		expect(variantName("")).toBe("Empty");
		expect(variantName("self")).toBe("SelfValue");
		expect(variantName("2d")).toBe("Value2D");
	});

	it("names a feature's token by its interface and member", () => {
		expect(featureName("Navigator", "share")).toBe("NavigatorShare");
		expect(featureName("EyeDropper", null)).toBe("EyeDropper");
	});

	it("names a file in snake case, past Rust's keywords", () => {
		expect(fileName("HTMLButtonElement")).toBe("html_button_element");
		expect(fileName("Type")).toBe("type_");
	});
});
