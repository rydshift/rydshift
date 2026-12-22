import { describe, expect, it } from "vitest";
import { u32 } from "../src/island/codec.ts";
import { lentPlace, lentPlaces, placed } from "../src/island/placed.ts";
import { rustString } from "../src/island/text-wire.ts";
import { option, Reader, Writer } from "../src/island/wire.ts";
import { vec } from "../src/island/runs.ts";
import { isRef, ref } from "../src/lang/ref.ts";
import { some } from "../src/option/option.ts";

/** Where, as the island writes it: the parameter, the place, the path, then the run. */
function at(parameter: number, place: number, path: number[], range?: [number, number]): Reader {
  const bytes = new DataView(new ArrayBuffer(1 + 12 + path.length * 4 + 1 + (range === undefined ? 0 : 16)));
  let offset = 0;
  bytes.setUint8(offset, 1);
  offset += 1;
  for (const word of [parameter, place, path.length, ...path]) {
    bytes.setUint32(offset, word, true);
    offset += 4;
  }
  bytes.setUint8(offset, range === undefined ? 0 : 1);
  offset += 1;
  if (range !== undefined) {
    bytes.setBigUint64(offset, BigInt(range[0]), true);
    bytes.setBigUint64(offset + 8, BigInt(range[1]), true);
  }
  return new Reader(new Uint8Array(bytes.buffer));
}

describe("a mutable reference an island gives back into what it was lent to change", () => {
  it("is the element of a vector at its position", () => {
    const numbers = [1, 2, 3];
    const writer = new Writer();
    lentPlace(writer, numbers, "vec", vec(u32));
    const lent = [lentPlaces(writer)];
    const second = placed(lent, "place").decode(at(0, 0, [1]));
    if (!isRef(second)) throw new Error("the answer is no place");
    second.v = 20;
    expect(numbers).toEqual([1, 20, 3]);
  });

  it("is the payload of an option, by the parameter it was lent in", () => {
    const writer = new Writer();
    const first = [7];
    lentPlace(writer, first, "vec", vec(u32));
    const firstLent = lentPlaces(writer);
    const payload = [4, 5];
    let held: unknown = some(payload);
    lentPlace(writer, ref(() => held, (left) => { held = left; }), "place", option(vec(u32)));
    const lent = [firstLent, lentPlaces(writer)];
    const found = placed(lent, "place").decode(at(1, 0, [0, 1]));
    if (!isRef(found)) throw new Error("the answer is no place");
    found.v = 50;
    expect(payload).toEqual([4, 50]);
    expect(first).toEqual([7]);
  });

  it("is a run of elements, and a slice of none refers to no part", () => {
    const numbers = [1, 2, 3, 4];
    const writer = new Writer();
    lentPlace(writer, numbers, "vec", vec(u32));
    const lent = [lentPlaces(writer)];
    const middle = placed(lent, "elements").decode(at(0, 0, [], [1, 2]));
    expect(middle).toHaveLength(2);
    const empty = new Reader(new Uint8Array([0]));
    expect(placed(lent, "elements").decode(empty)).toEqual([]);
  });

  it("is refused where the island gave back what it was not lent", () => {
    const writer = new Writer();
    lentPlace(writer, [1], "vec", vec(u32));
    const lent = [lentPlaces(writer)];
    expect(() => placed(lent, "place").decode(new Reader(new Uint8Array([2])))).toThrow();
    expect(() => placed(lent, "place").decode(at(0, 1, []))).toThrow();
    expect(() => placed([[{ place: ref(() => 1, () => undefined), wire: rustString }]], "place").decode(at(0, 0, [0]))).toThrow();
  });
});
