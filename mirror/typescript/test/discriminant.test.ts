import { describe, expect, it } from "vitest";
import { Formatter, toString } from "../src/fmt/fmt.ts";
import { I8 } from "../src/index.ts";
import { debugRecord, make } from "../src/mem/discriminant/discriminant.ts";

describe("a discriminant", () => {
	it("is written as Rust writes `mem::Discriminant`, its integer by that integer's Debug", () => {
		const formatter = new Formatter();
		debugRecord.fmt(make(-3, I8.Debug, I8.Hash), formatter);
		expect(toString(formatter)).toBe("Discriminant(-3)");
	});
});
