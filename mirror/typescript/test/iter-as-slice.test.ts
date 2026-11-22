import { describe, expect, it } from "vitest";
import { of } from "../src/iter/sources.ts";

describe("ArrayIter as a slice", () => {
  it("views the elements it has not given yet, from either end", () => {
    const iterator = of([1, 2, 3, 4]);
    expect(iterator.asSlice()).toEqual([1, 2, 3, 4]);
    iterator.next();
    iterator.nextBack();
    expect(iterator.asSlice()).toEqual([2, 3]);
    iterator.next();
    iterator.next();
    expect(iterator.asSlice()).toEqual([]);
  });
});
