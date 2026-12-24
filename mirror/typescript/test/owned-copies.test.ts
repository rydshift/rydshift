import { describe, expect, it } from "vitest";
import { rowAddress } from "../src/lang/address.ts";
import { from } from "../src/string/basics.ts";
import { bufferPlace } from "../src/string/buffer.ts";
import { CloneRustString, ToOwnedStr } from "../src/string/records.ts";
import { repeat } from "../src/string/remade.ts";
import { toVec } from "../src/vec/basics.ts";
import { type Cow, intoString } from "../src/borrow/cow.ts";
import { RustString } from "../src/string/rust-string.ts";
import { collectCows, collectOptionCows, collectResultCows } from "../src/string/collect.ts";
import { of } from "../src/iter/sources.ts";
import { inspect } from "../src/iter/adapters.ts";
import { type Option, some as someOf, unwrapSome } from "../src/option/option.ts";
import { err, ok, type Result } from "../src/result/result.ts";

/** Where the text of `text` lies. */
function lies(text: RustString): bigint {
	return bufferPlace(text).address;
}

describe("owned text and bytes made from borrowed ones", () => {
	it("gives a string made of text a buffer of its own each time", () => {
		const first = from("borrowed");
		const second = ToOwnedStr.toOwned("borrowed");
		const third = repeat("borrowed", 1);
		expect(lies(first)).not.toBe(lies(second));
		expect(lies(second)).not.toBe(lies(third));
		expect(third.text).toBe("borrowed");
	});

	it("gives a clone of a string a buffer of its own", () => {
		const source = from("cloned");
		const start = lies(source);
		const cloned = CloneRustString.clone(source);
		expect(cloned).not.toBe(source);
		expect(cloned.buffer).toBeUndefined();
		expect(lies(cloned)).not.toBe(start);
		expect(lies(source)).toBe(start);
	});

	it("makes a string of a Cow the string it owns, or one of the text it borrows", () => {
		const owned = new RustString("owned", 5, 32);
		const start = lies(owned);
		const kept = intoString({ tag: "Owned", 0: owned });
		expect(kept).toBe(owned);
		expect(kept.cap).toBe(32);
		expect(lies(kept)).toBe(start);
		const made = intoString({ tag: "Borrowed", 0: "borrowed" });
		expect(made.text).toBe("borrowed");
		expect(made.cap).toBe(8);
		expect(lies(made)).not.toBe(start);
	});

	it("gathers cows into a string that a borrowed first makes with room for exactly its text", () => {
		const borrowed: Cow<string, RustString> = { tag: "Borrowed", 0: "abc" };
		expect(collectCows(of([borrowed])).cap).toBe(3);
		const owned = new RustString("ab", 2, 16);
		const owning: Cow<string, RustString> = { tag: "Owned", 0: owned };
		expect(collectCows(of([owning]))).toBe(owned);
	});

	it("stops gathering cows into an option or a result at the first None or Err", () => {
		const first: Cow<string, RustString> = { tag: "Borrowed", 0: "ab" };
		const second: Cow<string, RustString> = { tag: "Borrowed", 0: "cd" };
		let pulled = 0;
		const options: Option<Cow<string, RustString>>[] = [someOf(first), null, someOf(second)];
		expect(collectOptionCows(inspect(of(options), () => { pulled += 1; }))).toBeNull();
		expect(pulled).toBe(2);
		const gathered = collectOptionCows(of([someOf(first), someOf(second)]));
		expect(unwrapSome(gathered).text).toBe("abcd");
		const results: Result<Cow<string, RustString>, number>[] = [ok(first), err(3), ok(second)];
		expect(collectResultCows(of(results))).toEqual(err(3));
		const made = collectResultCows(of([ok(first), ok(second)]));
		expect(made.ok ? made.value.text : undefined).toBe("abcd");
	});

	it("gives the vector of a slice's elements a row of its own", () => {
		const bytes = [0x62, 0x79, 0x74, 0x65];
		const made = toVec(bytes);
		expect(made).toEqual(bytes);
		expect(made).not.toBe(bytes);
		expect(rowAddress(made, 1n, 1n)).not.toBe(rowAddress(bytes, 1n, 1n));
	});
});
