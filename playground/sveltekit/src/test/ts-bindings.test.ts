/**
 * The playground's Rust crate, translated into `src/ts-bindings` (`npm run transpile`), run
 * against jsdom's DOM.
 */
import { describe, expect, it } from "vitest";
import { Tally } from "../ts-bindings/index";

describe("Tally", () => {
	it("builds its elements inside the root, counts clicks, and takes them down", () => {
		const root = document.createElement("section");
		document.body.append(root);
		const tally = Tally.mount(root);

		const output = root.querySelector("output");
		expect(output?.textContent).toBe("Clicks: 0");
		root.querySelector("button")?.click();
		root.querySelector("button")?.click();
		expect(output?.textContent).toBe("Clicks: 2");

		Tally.unmount(tally);
		expect(root.childNodes.length).toBe(0);
		root.remove();
	});
});
