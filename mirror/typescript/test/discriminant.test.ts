import { describe, expect, it } from "vitest";
import { Formatter, toString } from "../src/fmt/fmt.ts";
import { I8 } from "../src/index.ts";
import { debugOf } from "../src/mem/discriminant/discriminant.ts";

describe("a discriminant", () => {
	it("is written as Rust writes `mem::Discriminant`, its integer by that integer's Debug", () => {
		const formatter = new Formatter();
		debugOf(I8.Debug).fmt(-3, formatter);
		expect(toString(formatter)).toBe("Discriminant(-3)");
	});
});
