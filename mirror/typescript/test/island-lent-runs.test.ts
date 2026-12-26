import { describe, expect, it } from "vitest";
import { u32 } from "../src/island/codec.ts";
import { lentRowWhere } from "../src/island/lent-where.ts";
import { ownedVec, vec } from "../src/island/runs.ts";
import { PLACED_RUN, Reader } from "../src/island/wire.ts";
import { elementPlace, layElements, layGivenBack, PlaceAddress, reserved, rowAddress, runPlace } from "../src/lang/address.ts";
import { push } from "../src/vec/basics.ts";
import { capacity } from "../src/vec/capacity.ts";

/** A vector of `u32`s of the island's own at `at`, as the island gives it: its run, then its capacity and layout. */
function vector(at: bigint, elements: number[], cap: bigint): Reader {
  const view = new DataView(new ArrayBuffer(4 + 25 + elements.length * 4 + 24));
  view.setUint32(0, elements.length + PLACED_RUN, true);
  view.setUint8(4, 3);
  view.setBigUint64(5, at, true);
  view.setBigUint64(13, 4n, true);
  view.setBigUint64(21, 4n, true);
  let offset = 29;
  for (const element of elements) {
    view.setUint32(offset, element, true);
    offset += 4;
  }
  view.setBigUint64(offset, cap, true);
  view.setBigUint64(offset + 8, 4n, true);
  view.setBigUint64(offset + 16, 4n, true);
  return new Reader(new Uint8Array(view.buffer));
}

/** The words of a run of `u32`s as the island writes them: its length, where it is, its elements. */
function run(placement: [number, ...bigint[]] | undefined, elements: number[], lentAt?: bigint): Reader {
  const head = lentAt === undefined ? 0 : 24;
  const where = placement === undefined ? 0 : 1 + (placement.length - 1) * 8;
  const view = new DataView(new ArrayBuffer(head + 4 + where + elements.length * 4));
  let offset = 0;
  if (lentAt !== undefined) {
    view.setBigUint64(0, lentAt, true);
    view.setBigUint64(8, 4n, true);
    view.setBigUint64(16, 4n, true);
    offset = head;
  }
  view.setUint32(offset, elements.length + (placement === undefined ? 0 : PLACED_RUN), true);
  offset += 4;
  if (placement !== undefined) {
    const [tag, ...words] = placement;
    view.setUint8(offset, tag);
    offset += 1;
    for (const word of words) {
      view.setBigUint64(offset, word, true);
      offset += 8;
    }
  }
  for (const element of elements) {
    view.setUint32(offset, element, true);
    offset += 4;
  }
  return new Reader(new Uint8Array(view.buffer));
}

describe("a run of the island's own it lends a program that reads addresses", () => {
  it("lies where the island has it, laid out in its rows", () => {
    const elements = vec(u32).decode(run([3, 0x1000n, 4n, 4n], [5, 6]));
    expect(elements).toStrictEqual([5, 6]);
    expect(elementPlace(elements, 0)?.address).toBe(0x1000n);
    expect(elementPlace(elements, 1)?.address).toBe(0x1004n);
  });

  it("lies where it starts when empty", () => {
    const elements = vec(u32).decode(run([3, 0x2008n, 4n, 4n], []));
    expect(elements).toStrictEqual([]);
    expect(elementPlace(elements, 0)?.address).toBe(0x2008n);
  });

  it("keeps that place where the island lends it to a method", () => {
    const elements = lentRowWhere(run([3, 0x3000n, 4n, 4n], [1], 0x9000n), vec(u32));
    expect(elementPlace(elements, 0)?.address).toBe(0x3000n);
  });

  it("lies where the method is lent it where it says nothing of where it is", () => {
    const elements = lentRowWhere(run(undefined, [1, 2], 0x9000n), vec(u32));
    expect(elementPlace(elements, 1)?.address).toBe(0x9004n);
  });

  it("lies where the program has it where it is of what the call lent", () => {
    const storage = {};
    reserved(storage, 12n);
    const program = [7, 8, 9];
    layElements(program, 4n, 4n, new PlaceAddress(storage, 0n));
    const place = runPlace(program, 0, 4n);
    expect(place).toBeDefined();
    if (place === undefined) return;
    const reader = run([1, place.allocation, 1n], [8, 9], 0x9000n);
    reader.lent = { ...reader.lent, lentRuns: new Map([[place.allocation, place]]) };
    const found = lentRowWhere(reader, vec(u32));
    expect(found).toStrictEqual([8, 9]);
    expect(elementPlace(found, 0)?.address).toBe(place.base.address + 4n);
  });

  it("lies there where the program lays its run out only once it is given back", () => {
    const program = ["first", "second"];
    const place = runPlace(program, 0, 1n);
    if (place === undefined) throw new Error("a vector's elements are in no allocation");
    const given = ["first", "second"];
    layGivenBack(given, place, 0n);
    layElements(given, 16n, 8n, undefined);
    expect(rowAddress(given, 16n, 8n)).toBe(rowAddress(program, 16n, 8n));
    expect(elementPlace(given, 1)?.address).toBe(rowAddress(program, 16n, 8n) + 16n);
  });
});

describe("a vector of the island's own it hands a program that reads addresses", () => {
  it("has its buffer where the island has it, until it outgrows its capacity", () => {
    const numbers = ownedVec(u32).decode(vector(0x4000n, [1, 2], 3n));
    expect(numbers).toStrictEqual([1, 2]);
    expect(capacity(numbers)).toBe(3);
    expect(rowAddress(numbers, 4n, 4n)).toBe(0x4000n);
    // Room for one more keeps it there, as Rust's buffer stays.
    push(numbers, 3);
    expect(rowAddress(numbers, 4n, 4n)).toBe(0x4000n);
    // Past its capacity its elements move, as Rust's do when the buffer grows.
    push(numbers, 4);
    expect(rowAddress(numbers, 4n, 4n)).not.toBe(0x4000n);
  });

  it("with no room lies at the alignment of an element, as Rust's dangling buffer does", () => {
    const empty = ownedVec(u32).decode(vector(4n, [], 0n));
    expect(rowAddress(empty, 4n, 4n)).toBe(4n);
  });
});
