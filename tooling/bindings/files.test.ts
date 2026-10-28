import { describe, expect, it } from "vitest";
import { grouped } from "./files.ts";

describe("files", () => {
	it("lists a module's includes in files of their own once there are too many for its root", () => {
		const few = new Map<string, string>();
		expect(grouped(few, "kit", "// header\n", ["kit/a.rs", "kit/b.rs"])).toEqual(["kit/a.rs", "kit/b.rs"]);
		expect(few.size).toBe(0);

		const files = new Map<string, string>();
		const paths = [...Array(401).keys()].map((index) => `kit/part_${index}.rs`);
		expect(grouped(files, "kit", "// header\n", paths)).toEqual(["kit/includes_1.rs", "kit/includes_2.rs"]);
		expect(files.get("kit/includes_2.rs")).toBe('// header\ninclude!("part_400.rs");\n');
		expect(files.get("kit/includes_1.rs")?.split("\n").length).toBe(402);
	});
});
