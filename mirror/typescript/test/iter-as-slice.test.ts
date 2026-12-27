import { describe, expect, it } from "vitest";
import { of } from "../src/iter/sources.ts";
import { asPlacesSlice, asSlice } from "../src/iter/viewed.ts";
import { cloneArray } from "../src/iter/clone.ts";
import type { Ref } from "../src/lang/ref.ts";
import { address, laidOut } from "../src/ptr/ptr.ts";
import { placedSlice } from "../src/ptr/slices.ts";
import { SliceMut } from "../src/vec/slice-mut.ts";
import { intoIter, iter, iterAsSlice, iterMut, iterPlacesAsSlice } from "../src/vec/indexing.ts";

/** Where the first of the elements of `slice`, of four bytes each, lies. */
const lies = (slice: number[] | SliceMut<number>): bigint => address(placedSlice(slice, 4n, 4n));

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

  it("lies in the vector's buffer once that is given up", () => {
    const values = laidOut([1, 2, 3], 4n, 4n);
    const buffer = lies(values);
    const given = intoIter(values);
    expect(lies(iterAsSlice(given))).toBe(buffer);
    given.next();
    given.nextBack();
    const left = iterAsSlice(given);
    expect(left).toEqual([2]);
    expect(lies(left) - buffer).toBe(4n);
    values.push(4);
    expect(lies(values)).not.toBe(buffer);
  });

  it("lies in the slice it walks, a range of one included", () => {
    const row = laidOut([1, 2, 3, 4], 4n, 4n);
    const start = lies(row);
    const whole = iter(row);
    whole.next();
    expect(lies(iterAsSlice(whole)) - start).toBe(4n);
    const ranged = iter(new SliceMut(row, 1, 4));
    ranged.next();
    expect(iterAsSlice(ranged)).toEqual([3, 4]);
    expect(lies(iterAsSlice(ranged)) - start).toBe(8n);
  });

  it("views the slice whose places it lends, as a clone of it does", () => {
    const row = laidOut([1, 2, 3, 4], 4n, 4n);
    const start = lies(row);
    const places = iterMut(row);
    places.next();
    const copy = cloneArray<Ref<number>>().clone(places);
    copy.next();
    places.nextBack();
    expect([...iterPlacesAsSlice(places)]).toEqual([2, 3]);
    expect(lies(iterPlacesAsSlice(places)) - start).toBe(4n);
    expect([...iterPlacesAsSlice(copy)]).toEqual([3, 4]);
    expect(lies(iterPlacesAsSlice(copy)) - start).toBe(8n);
    expect(iterPlacesAsSlice(of([]))).toEqual([]);
  });
});
