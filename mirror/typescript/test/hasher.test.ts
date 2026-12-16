import { describe, expect, it } from "vitest";
import { type BuildHasher, hashOne } from "../src/hash/build.ts";
import { borrowedHasher, dynamic, type HasherRecord, of, record } from "../src/hash/forwarding.ts";
import type { Hasher } from "../src/hash/hash.ts";
import type { Hash } from "../src/lang/traits.ts";
import { CloneRandomState, newRandomState } from "../src/hash/random.ts";
import { cloneDefaultHasher, DebugDefaultHasher, DefaultHasher, keyedDefaultHasher } from "../src/hash/sip.ts";
import { shown } from "../src/fmt/text.ts";
import { cell, deref, type Ref } from "../src/lang/ref.ts";
import { arrayOf } from "../src/vec/indexing.ts";

/** A hasher that records each `write` and each `write_u32`, as the fixtures' `Recorder` does. */
function recorder(): { calls: string[]; hasher: Hasher } {
	const calls: string[] = [];
	const hasher = of(calls, {
		write: (target, bytes) => { deref(target).push(`[${arrayOf(bytes).join(", ")}]`); return undefined; },
		finish: (target) => BigInt(deref(target).length),
		writeU32: (target, value) => { deref(target).push(`u32 ${value}`); return undefined; },
	});
	return { calls, hasher };
}

describe("DefaultHasher", () => {
	// Each value is what Rust's `DefaultHasher` gives for the same writes.
	it("hashes nothing as Rust's does", () => {
		expect(new DefaultHasher().finish()).toBe(15130871412783076140n);
	});

	it("debugs its private SipHash state as Rust exposes it", () => {
		expect(shown(new DefaultHasher(), DebugDefaultHasher.fmt)).toBe("DefaultHasher(SipHasher13 { hasher: Hasher { k0: 0, k1: 0, length: 0, state: State { v0: 8317987319222330741, v2: 7816392313619706465, v1: 7237128888997146477, v3: 8387220255154660723 }, tail: 0, ntail: 0, _marker: PhantomData<core::hash::sip::Sip13Rounds> } })");
	});

	it("hashes integers as their bytes", () => {
		const byte = new DefaultHasher();
		byte.writeU8(0);
		expect(byte.finish()).toBe(7541581120933061747n);
		const word = new DefaultHasher();
		word.writeU64(1n);
		expect(word.finish()).toBe(2206609067086327257n);
	});

	it("hashes text with its terminator", () => {
		const text = new DefaultHasher();
		text.writeStr("hello");
		expect(text.finish()).toBe(16156531084128653017n);
	});

	it("takes its message as one stream however it is cut", () => {
		const message = Array.from(new TextEncoder().encode("a longer message that spans several words"));
		const whole = new DefaultHasher();
		whole.write([...message, 1, 2, 3]);
		const cut = new DefaultHasher();
		cut.write(message.slice(0, 5));
		cut.write(message.slice(5));
		cut.write([1, 2, 3]);
		expect(whole.finish()).toBe(16774654565325357621n);
		expect(cut.finish()).toBe(whole.finish());
	});

	it("clones what it has taken, and each goes on alone", () => {
		const source = new DefaultHasher();
		source.write([1, 2, 3, 4, 5, 6, 7, 8, 9]);
		const copy = cloneDefaultHasher(source);
		copy.writeU8(1);
		expect(copy.finish()).not.toBe(source.finish());
		source.writeU8(1);
		expect(copy.finish()).toBe(source.finish());
	});
});

describe("a hasher of the program's", () => {
	it("writes through its own methods, and Rust's defaults for the rest", () => {
		const { calls, hasher } = recorder();
		hasher.writeU8(1);
		hasher.writeUsize(2);
		hasher.writeI32(-3);
		hasher.writeU16(5);
		hasher.writeStr("ab");
		expect(calls).toEqual(["[1]", "[2, 0, 0, 0, 0, 0, 0, 0]", "u32 4294967293", "[5, 0]", "[97, 98]", "[255]"]);
		expect(hasher.finish()).toBe(6n);
	});

	it("writes a negative isize as its bits when it has no write_usize", () => {
		const { calls, hasher } = recorder();
		hasher.writeIsize(-2);
		hasher.writeI64(-2n);
		expect(calls).toEqual(["[254, 255, 255, 255, 255, 255, 255, 255]", "[254, 255, 255, 255, 255, 255, 255, 255]"]);
	});
});

describe("RandomState", () => {
	// Each value is what Rust's `SipHasher13::new_with_keys` gives for the same writes.
	it("hashes with SipHash-1-3 keyed with its keys", () => {
		const small = keyedDefaultHasher(1n, 2n);
		small.writeU32(5);
		expect(small.finish()).toBe(1826292973277708239n);
		const text = keyedDefaultHasher(0x0123456789abcdefn, 0xfedcba9876543210n);
		text.writeStr("text");
		expect(text.finish()).toBe(2674786965731485589n);
	});

	it("steps the first key for each state, and a clone holds the same keys", () => {
		const first = newRandomState();
		const second = newRandomState();
		expect(second.k0).toBe(BigInt.asUintN(64, first.k0 + 1n));
		expect(second.k1).toBe(first.k1);
		const cloned = CloneRandomState.clone(second);
		expect([cloned.k0, cloned.k1]).toEqual([second.k0, second.k1]);
	});
});

describe("a runtime hasher's record", () => {
	// A `dyn Hasher` made of a `DefaultHasher` writes through the record its vtable holds.
	it("hashes through an object made of a DefaultHasher as the hasher itself does", () => {
		const direct = new DefaultHasher();
		direct.writeU32(7);
		direct.writeStr("ab");
		const held = new DefaultHasher();
		const object = dynamic({ data: held, vtable: record });
		object.writeU32(7);
		object.writeStr("ab");
		expect(object.finish()).toBe(direct.finish());
		expect(held.finish()).toBe(direct.finish());
	});
	// An object of a trait whose supertrait `Hasher` is holds its record by the trait's name.
	it("hashes through the Hasher record an object of a subtrait holds by name", () => {
		const direct = new DefaultHasher();
		direct.writeU32(7);
		const held = new DefaultHasher();
		const object = dynamic({ data: held, vtable: { Mixer: {}, Hasher: record } });
		object.writeU32(7);
		expect(object.finish()).toBe(direct.finish());
	});
});

describe("Hasher of a borrow of a borrow", () => {
	it("reaches the hasher through each borrow, as `impl Hasher for &mut H` forwards", () => {
		const summed = { sum: 0 };
		const own: HasherRecord<{ sum: number }> = {
			write: (target, bytes) => { target.sum += arrayOf(bytes).length; return undefined; },
			finish: (target) => BigInt(target.sum),
		};
		const twice = borrowedHasher(borrowedHasher(own));
		const place: Ref<Ref<{ sum: number }>> = cell(cell(summed));
		twice.write(place, [1, 2, 3]);
		expect(summed.sum).toBe(3);
		expect(twice.finish(place)).toBe(3n);
	});
});

describe("BuildHasher::hash_one", () => {
	const hashing: Hash<number> = { hash: (value, hasher) => { hasher.writeU32(value); return undefined; } };
	it("is the record's own where it has one", () => {
		let ran = 0;
		const own: BuildHasher<null> = {
			buildHasher: () => new DefaultHasher(),
			hashOne: () => { ran += 1; return 99n; },
		};
		expect(hashOne(own, null, 5, hashing)).toBe(99n);
		expect(ran).toBe(1);
	});
	it("is Rust's, a hasher the state makes, where it has none", () => {
		const rusts: BuildHasher<null> = { buildHasher: () => new DefaultHasher() };
		const direct = new DefaultHasher();
		direct.writeU32(5);
		expect(hashOne(rusts, null, 5, hashing)).toBe(direct.finish());
	});
	it("drops the hasher it makes once it has finished", () => {
		const events: string[] = [];
		const made = new DefaultHasher();
		const dropping: BuildHasher<null> = {
			buildHasher: () => { events.push("built"); return made; },
			Hasher_drop: (hasher) => { events.push(hasher === made ? "dropped" : "another"); },
		};
		hashOne(dropping, null, 5, hashing);
		expect(events).toEqual(["built", "dropped"]);
	});
});
