import { describe, expect, it } from "vitest";
import { DebugVariantName } from "../src/fmt/c-like-enum.ts";
import { Formatter, toString as toStringFormatter } from "../src/fmt/fmt.ts";
import { shown } from "../src/fmt/text.ts";
import { of } from "../src/hash/forwarding.ts";
import { ErrorKindHash, ErrorKindOrd, ErrorKindPartialOrd } from "../src/io/error.ts";
import { deref } from "../src/lang/ref.ts";
import { arrayOf } from "../src/vec/indexing.ts";

function padded(name: string, width: number): string {
	const formatter = new Formatter({ ...new Formatter().spec, width });
	DebugVariantName.fmt(name, formatter);
	return toStringFormatter(formatter);
}

describe("an enum held as its variant's name", () => {
	it("is written as its derived Debug writes it, unpadded", () => {
		expect(shown("Brace", DebugVariantName.fmt)).toBe("Brace");
		expect(padded("Joint", 12)).toBe("Joint");
	});
});

describe("io::ErrorKind", () => {
	it("orders kinds where ErrorKind declares them", () => {
		expect(ErrorKindOrd.cmp("NotFound", "Other")).toBe("Less");
		expect(ErrorKindOrd.cmp("Other", "Uncategorized")).toBe("Less");
		expect(ErrorKindOrd.cmp("InProgress", "AddrInUse")).toBe("Greater");
		expect(ErrorKindPartialOrd.partialCmp("WouldBlock", "WouldBlock")).toBe("Equal");
	});

	it("hashes a kind as its discriminant, an isize", () => {
		const calls: string[] = [];
		const hasher = of(calls, {
			write: (target, bytes) => { deref(target).push(`[${arrayOf(bytes).join(", ")}]`); return undefined; },
			finish: (target) => BigInt(deref(target).length),
		});
		ErrorKindHash.hash("NotFound", hasher);
		ErrorKindHash.hash("Other", hasher);
		ErrorKindHash.hash("Uncategorized", hasher);
		expect(calls).toEqual(["[0, 0, 0, 0, 0, 0, 0, 0]", "[42, 0, 0, 0, 0, 0, 0, 0]", "[43, 0, 0, 0, 0, 0, 0, 0]"]);
	});
});
