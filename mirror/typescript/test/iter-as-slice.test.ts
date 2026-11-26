import { describe, expect, it } from "vitest";
import { of } from "../src/iter/sources.ts";
import { asPlacesSlice, asSlice } from "../src/iter/viewed.ts";
import { iterMut } from "../src/vec/indexing.ts";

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

  it("views a slice's places as the values they hold", () => {
    const places = iterMut([5, 6]);
    places.next();
    expect(asPlacesSlice(places)).toEqual([6]);
    expect(asSlice(of([7, 8]))).toEqual([7, 8]);
  });
});
