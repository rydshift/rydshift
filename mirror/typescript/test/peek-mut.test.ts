import { describe, expect, it } from "vitest";
import { Formatter, toString as toStringFormatter, writeStrFormatter } from "../src/fmt/fmt.ts";
import type { Debug, PartialOrd } from "../src/lang/traits.ts";
import {
  DebugPeekMut,
  dropPeekMut,
  from,
  len,
  newBinaryHeap,
  peekMut,
  place,
  popPeekMut,
  refresh,
} from "../src/collections/binary-heap/binary-heap.ts";

const NumberPartialOrd: PartialOrd<number> = {
  partialCmp: (left, right) => (left < right ? "Less" : left > right ? "Greater" : "Equal"),
};
const NumberDebug: Debug<number> = {
  fmt: (value, formatter) => writeStrFormatter(formatter, String(value)),
};

/** `[3, 1, 4, 1, 5]` rebuilt as Rust's `From<Vec<T>>` rebuilds it: `[5, 3, 4, 1, 1]`. */
function heap() {
  return from([3, 1, 4, 1, 5], NumberPartialOrd);
}

function guardOf(source: ReturnType<typeof heap>) {
  const guard = peekMut(source);
  if (guard === null) throw new Error("the heap holds values");
  return guard;
}

describe("PeekMut", () => {
  it("leaves the heap as it was when only read", () => {
    const source = heap();
    const guard = guardOf(source);
    expect(guard.v).toBe(5);
    dropPeekMut(guard);
    expect(source.values).toEqual([5, 3, 4, 1, 1]);
  });

  it("sets the rest aside when lent mutably and sifts the greatest as it drops", () => {
    const source = heap();
    const guard = guardOf(source);
    place(guard).v = 0;
    expect(len(source)).toBe(1);
    dropPeekMut(guard);
    expect(source.values).toEqual([4, 3, 0, 1, 1]);
  });

  it("says on a refresh whether another took the greatest's place", () => {
    const source = heap();
    const guard = guardOf(source);
    expect(refresh(guard)).toBe(false);
    place(guard).v = 0;
    expect(refresh(guard)).toBe(true);
    expect(guard.v).toBe(4);
    place(guard).v = 9;
    expect(refresh(guard)).toBe(false);
    dropPeekMut(guard);
    expect(source.values).toEqual([9, 3, 0, 1, 1]);
  });

  it("takes out the greatest as it was written on a pop", () => {
    const source = heap();
    const guard = guardOf(source);
    place(guard).v = 0;
    expect(popPeekMut(guard)).toBe(0);
    expect(len(source)).toBe(4);
  });

  it("leaves the greatest alone in a heap whose guard never drops", () => {
    const source = heap();
    place(guardOf(source)).v = 2;
    expect(source.values).toEqual([2]);
  });

  it("is none of an empty heap", () => {
    expect(peekMut(newBinaryHeap(NumberPartialOrd))).toBeNull();
  });

  it("writes its Debug as Rust's", () => {
    const formatter = new Formatter();
    DebugPeekMut(NumberDebug).fmt(guardOf(heap()), formatter);
    expect(toStringFormatter(formatter)).toBe("PeekMut(5)");
  });
});
