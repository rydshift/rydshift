import { afterEach, describe, expect, it, vi } from "vitest";

describe("where the standard library's panics are placed", () => {
	afterEach(() => {
		vi.resetModules();
	});

	/** The runtime as it loads, before anything places its sites. */
	async function loaded() {
		vi.resetModules();
		const source = await import("../src/lang/std-source.ts");
		const site = await import("../src/lang/std-site.ts");
		return { ...source, file: () => site.stdAt(site.librarySite("library/core/src/num/mod.rs", 1, 1)).file };
	}

	it("is below a package's source while no program places them", async () => {
		const runtime = await loaded();
		expect(runtime.file).toThrow("read before they were set");
		runtime.setStdSourceDefault("/rustc/package/");
		expect(runtime.file()).toBe("/rustc/package/library/core/src/num/mod.rs");
	});

	it("is below the program's source, whichever of it and a package loads first", async () => {
		for (const programFirst of [true, false]) {
			const runtime = await loaded();
			if (programFirst) runtime.setStdSource("/program/");
			runtime.setStdSourceDefault("/rustc/package/");
			if (!programFirst) runtime.setStdSource("/program/");
			expect(runtime.file()).toBe("/program/library/core/src/num/mod.rs");
		}
	});
});
