import { describe, expect, it } from "vitest";
import { u16, u8 } from "../src/island/codec.ts";
import { addressed, givingLentValues } from "../src/island/held-wires.ts";
import { type LentValue, Reader, readLentValues, type Wire, Writer } from "../src/island/wire.ts";
import { cell, type Ref } from "../src/lang/ref.ts";

/** The bytes of `numbers`, each a `u32` as the island writes it. */
function words(...numbers: number[]): number[] {
  const view = new DataView(new ArrayBuffer(numbers.length * 4));
  numbers.forEach((number, index) => view.setUint32(index * 4, number, true));
  return [...new Uint8Array(view.buffer)];
}

/** `&u16`, as a crate that reads its address writes it. */
const NUMBER = addressed(u16, "u16");

/** A point of one number, as the program holds it. */
interface Point {
  x: number;
}

/** The point of `x`. */
const POINT: Wire<Point> = {
  encode(writer, point) {
    u16.encode(writer, point.x);
  },
  decode(reader) {
    return { x: u16.decode(reader) };
  },
};

/** A call that lends a byte, then `first` and `second` behind references, at 1 and at 3. */
function lending(first: Ref<number>, second: Ref<number>): Writer {
  const writer = givingLentValues(new Writer());
  u8.encode(writer, 9);
  NUMBER.encode(writer, first);
  NUMBER.encode(writer, second);
  return writer;
}

describe("a shared reference an island gives back to what the call lent it", () => {
  it("is noted by where its value is written", () => {
    const first = cell(7);
    const second = cell(8);
    const lent = lending(first, second).lentValues;
    expect(lent?.get(1)).toEqual([{ kind: "u16", reference: first }]);
    expect(lent?.get(3)).toEqual([{ kind: "u16", reference: second }]);
    // A call whose answer gives none back notes none.
    const plain = new Writer();
    NUMBER.encode(plain, first);
    expect(plain.lentValues).toBeUndefined();
  });

  it("is the program's own reference, and any other one of no place", () => {
    const first = cell(7);
    const second = cell(8);
    const lent = lending(first, second).lentValues ?? new Map<number, LentValue[]>();
    const reader = new Reader(new Uint8Array([8, 0, 5, 0, 7, 0, ...words(0, 3, 4, 1, 2)]));
    readLentValues(reader, lent);
    expect(reader.bytes.length).toBe(6);
    expect(NUMBER.decode(reader)).toBe(second);
    const island = NUMBER.decode(reader);
    expect(island).not.toBe(first);
    expect(island).not.toBe(second);
    expect(island.v).toBe(5);
    expect(NUMBER.decode(reader)).toBe(first);
    expect(reader.at).toBe(reader.bytes.length);
  });

  it("is the one of its type where another's value starts where its own does", () => {
    // A point whose value is its number lends both where it starts.
    const number = cell(4);
    const point = cell<Point>({ x: 4 });
    const pointWire = addressed(POINT, "Point");
    const writer = givingLentValues(new Writer());
    pointWire.encode(writer, point);
    const lent = writer.lentValues ?? new Map<number, LentValue[]>();
    lent.get(0)?.push({ kind: "u16", reference: number });
    const reader = new Reader(new Uint8Array([4, 0, 4, 0, ...words(0, 0, 2, 0, 2)]));
    readLentValues(reader, lent);
    expect(pointWire.decode(reader)).toBe(point);
    expect(NUMBER.decode(reader)).toBe(number);
  });

  it("is said of none where the answer gives none back", () => {
    const reader = new Reader(new Uint8Array([7, 0, ...words(0)]));
    readLentValues(reader, new Map());
    expect(reader.bytes.length).toBe(2);
    expect(NUMBER.decode(reader).v).toBe(7);
  });

  it("is refused where the answer says too little", () => {
    expect(() => readLentValues(new Reader(new Uint8Array([1, 0])), new Map())).toThrow();
    expect(() => readLentValues(new Reader(new Uint8Array([7, 0, ...words(0, 1, 2)])), new Map())).toThrow();
  });

  it("is read as its wire reads it where the program noted none of its type there", () => {
    const noted = cell(7);
    const lent = new Map<number, LentValue[]>([[1, [{ kind: "Point", reference: noted }]]]);
    const reader = new Reader(new Uint8Array([7, 0, ...words(0, 1, 1)]));
    readLentValues(reader, lent);
    expect(reader.bytes.length).toBe(2);
    const given = NUMBER.decode(reader);
    expect(given).not.toBe(noted);
    expect(given.v).toBe(7);
  });

  it("is refused where the value it was lent is not of its type", () => {
    const lent = new Map<number, LentValue[]>([[0, [{ kind: "u16", reference: cell("seven") }]]]);
    const reader = new Reader(new Uint8Array([7, 0, ...words(0, 0, 1)]));
    readLentValues(reader, lent);
    expect(() => NUMBER.decode(reader)).toThrow();
  });
});
