import { describe, expect, it } from "vitest";
import { u16, u8 } from "../src/island/codec.ts";
import { type LentValue, readGivenReferences } from "../src/island/given-references.ts";
import { addressed, givingLentValues, passed, referred } from "../src/island/held-wires.ts";
import { keyedParts } from "../src/island/parts.ts";
import { Reader, type Wire, Writer } from "../src/island/wire.ts";
import { cell, type Ref } from "../src/lang/ref.ts";
import { address } from "../src/ptr/ptr.ts";

/** The bytes of `numbers`, each a `u32` as the island writes it. */
function words(...numbers: number[]): number[] {
  const view = new DataView(new ArrayBuffer(numbers.length * 4));
  numbers.forEach((number, index) => view.setUint32(index * 4, number, true));
  return [...new Uint8Array(view.buffer)];
}

/** What the island writes of a reference whose value is `at` bytes into the answer: to what was written at `written`, down the parts `path`. */
function toLent(at: number, written: number, ...path: number[]): number[] {
  return [...words(at), 0, ...words(written, path.length, ...path)];
}

/** What it writes of one to its own memory, at `address`. */
function toOwn(at: number, address: number): number[] {
  return [...words(at), 1, ...words(address, 0)];
}

/** A reader of `answer`, whose references refer as each of `given` says, among those `lent`. */
function answered(answer: number[], given: number[][], lent: ReadonlyMap<number, readonly LentValue[]>): Reader {
  const said = given.flat();
  const reader = new Reader(new Uint8Array([...answer, ...said, ...words(said.length)]));
  readGivenReferences(reader, lent);
  return reader;
}

/** `&u16`, as a crate that reads its address writes it. */
const NUMBER = addressed(u16, "u16");

/** A point of one number, as the program holds it. */
interface Point {
  x: number;
}

/** The point of `x`. */
const POINT: Wire<Point> = {
  ...keyedParts([["x", u16]]),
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
    expect(lent?.get(1)).toEqual([{ kind: "u16", reference: first, wire: u16 }]);
    expect(lent?.get(3)).toEqual([{ kind: "u16", reference: second, wire: u16 }]);
    // A call whose answer gives none back notes none.
    const plain = new Writer();
    NUMBER.encode(plain, first);
    expect(plain.lentValues).toBeUndefined();
  });

  it("is the program's own reference, and one to the island's memory lies there", () => {
    const first = cell(7);
    const second = cell(8);
    const lent = lending(first, second).lentValues ?? new Map<number, LentValue[]>();
    const reader = answered([8, 0, 5, 0, 7, 0], [toLent(0, 3), toOwn(2, 4096), toLent(4, 1)], lent);
    expect(reader.bytes.length).toBe(6);
    expect(NUMBER.decode(reader)).toBe(second);
    const island = NUMBER.decode(reader);
    expect(island.v).toBe(5);
    expect(address(island)).toBe(4096n);
    expect(NUMBER.decode(reader)).toBe(first);
    expect(reader.at).toBe(reader.bytes.length);
  });

  it("takes its own of those whose values start where it does, the outer first", () => {
    const point = { x: 4 };
    const wire = referred(POINT, "Point");
    const writer = givingLentValues(new Writer());
    wire.encode(writer, point);
    const lent = writer.lentValues ?? new Map<number, LentValue[]>();
    const reader = answered([4, 0, 4, 0], [toOwn(0, 64), toOwn(0, 128), toLent(2, 0)], lent);
    // A reference the program keeps no place of takes what the island says of it all the same.
    const nested = passed(NUMBER).decode(reader);
    expect(address(nested)).toBe(128n);
    expect(wire.decode(reader)).toBe(point);
  });

  it("is the object in what was lent that the path leads to", () => {
    const inner = { x: 6 };
    const holder = { inner };
    const HOLDER: Wire<{ inner: Point }> = {
      ...keyedParts([["inner", POINT]]),
      encode: (writer, value) => POINT.encode(writer, value.inner),
      decode: (reader) => ({ inner: POINT.decode(reader) }),
    };
    const writer = givingLentValues(new Writer());
    referred(HOLDER, "Holder").encode(writer, holder);
    const reader = answered([6, 0], [toLent(0, 0, 0)], writer.lentValues ?? new Map());
    expect(referred(POINT, "Point").decode(reader)).toBe(inner);
  });

  it("lies where the island has it where it is an object of the island's own", () => {
    const reader = answered([3, 0], [toOwn(0, 256)], new Map());
    const point = referred(POINT, "Point").decode(reader);
    expect(point).toEqual({ x: 3 });
    expect(address(point)).toBe(256n);
  });

  it("has no address the program can read where it is into an allocation both sides share", () => {
    const reader = answered([7, 0], [[...words(0), 2]], new Map());
    const shared = NUMBER.decode(reader);
    expect(shared.v).toBe(7);
    expect(() => address(shared)).toThrow();
  });

  it("is refused where the answer says too little or what there is no way to refer", () => {
    expect(() => readGivenReferences(new Reader(new Uint8Array([1, 0])), new Map())).toThrow();
    expect(() => readGivenReferences(new Reader(new Uint8Array([7, 0, ...words(9)])), new Map())).toThrow();
    expect(() => answered([7, 0], [[...words(0), 9]], new Map())).toThrow();
  });

  it("is refused where the value it was lent is not of its type", () => {
    const lent = new Map<number, LentValue[]>([[0, [{ kind: "u16", reference: cell("seven"), wire: u16 }]]]);
    expect(() => NUMBER.decode(answered([7, 0], [toLent(0, 0)], lent))).toThrow();
  });
});
