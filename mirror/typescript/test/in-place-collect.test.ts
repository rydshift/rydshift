import { describe, expect, it } from "vitest";
import { collectVec } from "../src/iter/collect.ts";
import { MapIter, TakeWhileIter } from "../src/iter/iter.ts";
import { RustPanic } from "../src/lang/panic.ts";
import { Vec } from "../src/index.ts";
import { UNREAD_IDENTITY } from "./layouts.ts";

describe("a vector's elements collected in its own buffer", () => {
  const layout = { size: 4, align: 4, copy: false, freeze: true, dropFree: false, name: "Tick", identity: UNREAD_IDENTITY };

  function source(dropped: number[]) {
    const values: number[] = Vec.withCapacity(5, layout);
    Vec.extend(values, [1, 2, 3, 4, 5]);
    return Vec.intoIter(values, (value: number) => {
      dropped.push(value);
    });
  }

  it("drops what the source still holds where the adapter stops early", () => {
    const dropped: number[] = [];
    const taken = new TakeWhileIter(source(dropped), (value: number) => value < 3, (value: number) => {
      dropped.push(value);
    });
    const gathered = collectVec(taken, (value: number) => {
      dropped.push(-value);
    }, layout);
    expect(gathered).toEqual([1, 2]);
    // The item that ended it, then the rest of the source's.
    expect(dropped).toEqual([3, 4, 5]);
  });

  it("drops what it gathered, then the iterator, when an item panics", () => {
    const dropped: number[] = [];
    const mapped = new MapIter(source(dropped), (value: number) => {
      if (value === 3) throw new RustPanic("third");
      return value * 10;
    });
    expect(() => collectVec(mapped, (value: number) => {
      dropped.push(value);
    }, layout)).toThrow(RustPanic);
    expect(dropped).toEqual([10, 20, 4, 5]);
  });
});
