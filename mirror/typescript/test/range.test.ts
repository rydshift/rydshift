import { describe, expect, it } from "vitest";
import { Formatter, toString as toStringFormatter } from "../src/fmt/fmt.ts";
import { DefaultHasher } from "../src/hash/sip.ts";
import type { Debug, PartialOrd } from "../src/lang/traits.ts";
import { Char, Str, Range, RangeFrom, RangeFull, RangeInclusive, RangeTo, RangeToInclusive, I8, I32, U8, U64 } from "../src/index.ts";
import { rev } from "../src/iter/adapters.ts";
import { collectVec } from "../src/iter/collect.ts";

function debug<T>(value: T, record: Debug<T>): string {
  const formatter = new Formatter();
  record.fmt(value, formatter);
  return toStringFormatter(formatter);
}

describe("range values", () => {
  it("iterates mutable exclusive ranges from both ends", () => {
    const range = Range.new<number>(1, 5);
    expect(range.next()).toBe(1);
    expect(range.start).toBe(2);
    expect(range.nextBack()).toBe(4);
    expect(range.end).toBe(4);
    expect(range.len()).toBe(2);
    range.start = 3;
    expect(collectVec(range)).toEqual([3]);
    expect(collectVec(rev(Range.new(1n, 4n)))).toEqual([3n, 2n, 1n]);
  });

  it("tracks inclusive exhaustion and clones iterator state", () => {
    const range = RangeInclusive.new(1, 2);
    expect(range.next()).toBe(1);
    const clone = RangeInclusive.Clone(I32.Clone).clone(range);
    expect(clone.next()).toBe(2);
    // As the toolchain's `RangeInclusive` is: stepping past the end is no exhaustion.
    expect(clone.exhausted).toBe(false);
    expect(range.exhausted).toBe(false);
    expect(RangeInclusive.start(range)).toBe(2);
    expect(RangeInclusive.end(range)).toBe(2);
    expect(RangeInclusive.intoInner(range)).toEqual([2, 2]);
    expect(debug(clone, RangeInclusive.Debug(I32.Debug))).toBe("3..=2");
    const maximum = RangeInclusive.new(U8.MAX, U8.MAX, U8);
    expect(maximum.next()).toBe(U8.MAX);
    expect(maximum.start).toBe(U8.MIN);
    // Only stepping past the type's last value is.
    expect(maximum.exhausted).toBe(true);
    expect(maximum.next()).toBeNull();
    const counted = RangeInclusive.new(1, 3, I32);
    expect(counted.nth(5)).toBeNull();
    expect(debug(counted, RangeInclusive.Debug(I32.Debug))).toBe("7..=3");
    const minimum = RangeInclusive.new(I8.MIN, I8.MIN, I8);
    expect(minimum.nextBack()).toBe(I8.MIN);
    expect(minimum.end).toBe(I8.MAX);
    expect(debug(RangeInclusive.new(4, 2, I32), RangeInclusive.Debug(I32.Debug))).toBe("4..=2");
  });

  it("models every unbounded range type", () => {
    const from = RangeFrom.new(3, 5);
    expect(from.next()).toBe(3);
    expect(from.start).toBe(4);
    expect(() => RangeFrom.new(5, 5).next()).toThrow("attempt to add with overflow");
    const to = RangeTo.new(4);
    to.end = 3;
    expect(RangeTo.contains(to, 2)).toBe(true);
    const toInclusive = RangeToInclusive.new(4);
    expect(RangeToInclusive.contains(toInclusive, 4)).toBe(true);
    expect(debug(to, RangeTo.Debug(I32.Debug))).toBe("..3");
    expect(debug(toInclusive, RangeToInclusive.Debug(I32.Debug))).toBe("..=4");
    expect(debug(RangeFull.new(), RangeFull.Debug)).toBe("..");
  });

  it("steps chars across the surrogate gap", () => {
    expect(collectVec(Range.chars("a", "e"))).toEqual(["a", "b", "c", "d"]);
    expect(collectVec(RangeInclusive.chars("\u{d7fe}", "\u{e001}")))
      .toEqual(["\u{d7fe}", "\u{d7ff}", "\u{e000}", "\u{e001}"]);
    const from = RangeFrom.chars("\u{10fffe}");
    expect(from.next()).toBe("\u{10fffe}");
    expect(() => from.next()).toThrow("overflow in `Step::forward`");
    const final = RangeInclusive.chars("\u{10ffff}", "\u{10ffff}");
    expect(final.next()).toBe("\u{10ffff}");
    expect(final.start).toBe("\u{10ffff}");
    expect(debug(Range.chars("b", "k"), Range.Debug(Char.Debug))).toBe("'b'..'k'");
  });

  it("orders non-stepping strings through PartialOrd records", () => {
    const words = Range.bounds("b", "k");
    expect(Range.containsWith(words, "c", Str.PartialOrd)).toBe(true);
    expect(Range.isEmptyWith(Range.bounds("z", "a"), Str.PartialOrd)).toBe(true);
    expect(debug(words, Range.Debug(Str.Debug))).toBe('"b".."k"');
    const unordered: PartialOrd<number> = { partialCmp: () => null };
    expect(Range.containsWith(Range.bounds(1, 3), 2, unordered)).toBe(false);
  });

  it("provides records for every range type", () => {
    expect(Range.PartialEq(I32.PartialEq).eq(Range.new(1, 3), Range.new(1, 3))).toBe(true);
    expect(RangeInclusive.PartialEq(I32.PartialEq).eq(RangeInclusive.new(1, 3), RangeInclusive.new(1, 4))).toBe(false);
    expect(RangeFrom.PartialEq(I32.PartialEq).eq(RangeFrom.new(1, 5), RangeFrom.new(1, 9))).toBe(true);
    expect(RangeTo.PartialEq(I32.PartialEq).eq(RangeTo.new(3), RangeTo.new(3))).toBe(true);
    expect(RangeToInclusive.PartialEq(I32.PartialEq).eq(RangeToInclusive.new(3), RangeToInclusive.new(3))).toBe(true);
    expect(RangeFull.PartialEq.eq(RangeFull.new(), RangeFull.new())).toBe(true);
    expect(Range.Default(I32.Default).default().start).toBe(0);
    expect(RangeFull.Default.default()).toEqual(RangeFull.new());

    const original = Range.new(2, 5);
    const clone = Range.Clone(I32.Clone).clone(original);
    clone.start = 3;
    expect(original.start).toBe(2);
    expect(collectVec(clone)).toEqual([3, 4]);
    expect(RangeTo.Clone(I32.Clone).clone(RangeTo.new(4))).toEqual(RangeTo.new(4));
    expect(RangeToInclusive.Clone(I32.Clone).clone(RangeToInclusive.new(4))).toEqual(RangeToInclusive.new(4));
    expect(RangeFull.Clone.clone(RangeFull.new())).toEqual(RangeFull.new());

    const hashes = [
      Range.Hash(I32.Hash).hash(Range.new(1, 2), new DefaultHasher()),
      RangeInclusive.Hash(I32.Hash).hash(RangeInclusive.new(1, 2), new DefaultHasher()),
      RangeFrom.Hash(I32.Hash).hash(RangeFrom.new(1, 2), new DefaultHasher()),
      RangeTo.Hash(I32.Hash).hash(RangeTo.new(2), new DefaultHasher()),
      RangeToInclusive.Hash(I32.Hash).hash(RangeToInclusive.new(2), new DefaultHasher()),
      RangeFull.Hash.hash(RangeFull.new(), new DefaultHasher()),
    ];
    expect(hashes).toEqual([undefined, undefined, undefined, undefined, undefined, undefined]);
    expect(debug(Range.new(1n, 3n), Range.Debug(U64.Debug))).toBe("1..3");
  });
});
