import { describe, expect, it } from "vitest";
import { Formatter, toString as toStringFormatter } from "../src/fmt/fmt.ts";
import type { Clone, Debug } from "../src/lang/traits.ts";
import { chain, enumerate, enumerateWide, peekable, skip, stepBy, zip } from "../src/iter/adapters.ts";
import {
	adaptiveZip,
	chain as debugChain,
	charIndices as debugCharIndices,
	chars as debugChars,
	empty as debugEmpty,
	enumerate as debugEnumerate,
	opaqueZip,
	peekable as debugPeekable,
	repeatN as debugRepeatN,
	skip as debugSkip,
	sliceIter,
	sliceIterMut,
	stepBy as debugStepBy,
} from "../src/iter/debug.ts";
import { empty, repeatN } from "../src/iter/sources.ts";
import { Debug as DebugI32 } from "../src/num/integer/namespaces/i32.ts";
import { chars, charIndices, charIndicesWide } from "../src/str/iterators.ts";
import { iter, iterMut } from "../src/vec/indexing.ts";

function rendered<T>(value: T, record: Debug<T>): string {
	const formatter = new Formatter();
	record.fmt(value, formatter);
	return toStringFormatter(formatter);
}

const cloneNumber: Clone<number> = { clone: (value) => value };

describe("the Debug of the standard iterators", () => {
	it("writes what a slice's iterators still hold", () => {
		const items = iter([1, 2, 3]);
		items.next();
		expect(rendered(items, sliceIter(DebugI32))).toBe("Iter([2, 3])");
		const lent = iterMut([4, 5]);
		expect(rendered(lent, sliceIterMut(DebugI32))).toBe("IterMut([4, 5])");
	});

	it("writes text's characters and the offset past those given", () => {
		const characters = chars("aé");
		characters.next();
		expect(rendered(characters, debugChars)).toBe("Chars(['é'])");
		const indexed = charIndices("aé");
		indexed.next();
		expect(rendered(indexed, debugCharIndices)).toBe("CharIndices { front_offset: 1, iter: Chars(['é']) }");
		const wide = charIndicesWide("éa");
		wide.next();
		expect(rendered(wide, debugCharIndices)).toBe("CharIndices { front_offset: 2, iter: Chars(['a']) }");
	});

	it("writes an enumeration's count, whichever counter it keeps", () => {
		const counted = enumerate(chars("ab"));
		counted.next();
		expect(rendered(counted, debugEnumerate(debugChars))).toBe("Enumerate { iter: Chars(['b']), count: 1 }");
		const wide = enumerateWide(chars("ab"));
		expect(rendered(wide, debugEnumerate(debugChars))).toBe("Enumerate { iter: Chars(['a', 'b']), count: 0 }");
	});

	it("writes the state an adapter keeps", () => {
		const skipped = skip(iter([1, 2, 3]), 2);
		expect(rendered(skipped, debugSkip(sliceIter(DebugI32)))).toBe("Skip { iter: Iter([1, 2, 3]), n: 2 }");
		skipped.next();
		expect(rendered(skipped, debugSkip(sliceIter(DebugI32)))).toBe("Skip { iter: Iter([]), n: 0 }");
		const stepped = stepBy(iter([1, 2, 3, 4]), 2);
		stepped.next();
		expect(rendered(stepped, debugStepBy(sliceIter(DebugI32)))).toBe(
			"StepBy { iter: Iter([2, 3, 4]), step_minus_one: 1, first_take: false }",
		);
		const repeated = repeatN(9, 2, cloneNumber);
		repeated.next();
		expect(rendered(repeated, debugRepeatN(DebugI32))).toBe("RepeatN { count: 1, element: Some(9) }");
	});

	it("writes each side of a chain while it holds it", () => {
		const chained = chain(iter([1]), iter([2]));
		const record = debugChain(sliceIter(DebugI32), sliceIter(DebugI32));
		expect(rendered(chained, record)).toBe("Chain { a: Some(Iter([1])), b: Some(Iter([2])) }");
		chained.next();
		chained.next();
		chained.next();
		expect(rendered(chained, record)).toBe("Chain { a: None, b: Some(Iter([])) }");
	});

	it("writes what a peek took and the iterator has not given", () => {
		const peeking = peekable(iter([1]));
		const record = debugPeekable(sliceIter(DebugI32), DebugI32);
		expect(rendered(peeking, record)).toBe("Peekable { iter: Iter([1]), peeked: None }");
		peeking.peek();
		expect(rendered(peeking, record)).toBe("Peekable { iter: Iter([]), peeked: Some(Some(1)) }");
	});

	it("writes the name alone of an empty iterator and an opaque zip", () => {
		expect(rendered(empty<number>(), debugEmpty)).toBe("Empty");
		expect(rendered(zip(iter([1]), iter([2])), opaqueZip)).toBe("Zip");
	});

	it("selects zip output from handed trusted-random-access facts", () => {
		const trusted = { ...sliceIter(DebugI32), trustedRandomAccess: true };
		const ordinary = { ...sliceIter(DebugI32), trustedRandomAccess: false };
		expect(rendered(zip(iter([1]), iter([2])), adaptiveZip(trusted, trusted))).toBe("Zip");
		expect(rendered(zip(iter([1]), iter([2])), adaptiveZip(trusted, ordinary))).toBe(
			"Zip { a: Iter([1]), b: Iter([2]) }",
		);
	});
});
