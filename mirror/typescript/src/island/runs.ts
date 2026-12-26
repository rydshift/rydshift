// Where what a call lends is in the program's allocations, and the codecs of the runs that say so: a
// slice and a vector, whose elements the island reads where the program has them where the call
// places what it lends (`rydshift_island`'s `wire/lend/`).

import { elementsAt, fixedPlace, layElements, layGivenBack, runPlace } from "../lang/address.ts";
import type { RustLayout } from "../slice/sort/rust-layout.ts";
import { bufferOf, made } from "../vec/capacity.ts";
import type { Slice } from "../vec/indexing.ts";
import { SliceMut } from "../vec/slice-mut.ts";
import { elementParts } from "./parts.ts";
import {
  checkedLength, type Encoder, PLACED_RUN, type Reader, readU32, readU64, readU8, type Wire, writeLength, type Writer, writeU32, writeU64, writeU8,
} from "./wire.ts";

/** The byte before what is in no allocation the island keeps a copy of. */
export const UNPLACED = 0;
/** The byte before what is in one, which the allocation and where in it follow. */
const PLACED = 1;
/** The byte before an allocation the program let go of, which another placement follows. */
const RELEASED = 2;

/**
 * The byte before text or a run of the island's own it lends a program that reads addresses, which
 * where it lies there follows, and for a run the size and the alignment of each element.
 */
const ISLANDS = 3;

/**
 * Where the text that follows lies, where it says: in an allocation and where in it, or at an
 * address of the island's own.
 */
export function readTextPlacement(reader: Reader): [bigint, bigint] | bigint | undefined {
  const placement = readU8(reader);
  if (placement === PLACED) return [readU64(reader), readU64(reader)];
  if (placement === ISLANDS) return readU64(reader);
  if (placement !== UNPLACED) {
    throw new Error(`the island's answer says ${placement} of where it is`);
  }
  return undefined;
}

/** Where a run of the island's own lies, and the size and the alignment of each of its elements. */
interface IslandRun {
  readonly at: bigint;
  readonly size: bigint;
  readonly align: bigint;
}

/**
 * Where the elements of the run that follows lie, where it says: in an allocation and from which
 * of its elements, or at an address of the island's own, laid out in its rows.
 */
function readRunPlacement(reader: Reader): [bigint, bigint] | IslandRun | undefined {
  const placement = readTextPlacement(reader);
  if (typeof placement !== "bigint") return placement;
  return { at: placement, size: readU64(reader), align: readU64(reader) };
}

/** Writes that what follows is at `offset` in `allocation`, which `storage` is, after what of the others is gone. */
export function writePlaced(writer: Writer, storage: object, allocation: bigint, offset: bigint): undefined {
  for (const gone of (writer.running ? undefined : writer.releases?.collected()) ?? []) {
    writeU8(writer, RELEASED);
    writeU64(writer, gone);
  }
  writer.releases?.note(storage, allocation);
  writeU8(writer, PLACED);
  writeU64(writer, allocation);
  writeU64(writer, offset);
}

/** How many elements `run` has, with where they are where the call places what it lends. */
function writeRunLength(writer: Writer, run: Slice<unknown>, size = 1n): undefined {
  const place = writer.placesText && run.length > 0
    ? run instanceof SliceMut ? runPlace(run.array, run.start, size) : runPlace(run, 0, size)
    : undefined;
  if (place === undefined) {
    writeLength(writer, run.length);
    return;
  }
  writeU32(writer, checkedLength(run.length) + PLACED_RUN);
  writePlaced(writer, place.base.storage, place.allocation, place.first);
  writer.lentRuns.set(place.allocation, place);
}

/** The length of `run`, with where it is where the call places what it lends, then its elements. */
function writeRun<T>(writer: Writer, run: Slice<T>, element: Encoder<T> & { readonly plain?: bigint | undefined }): undefined {
  writeRunLength(writer, run, element.plain);
  const { running } = writer;
  writer.running = true;
  for (const item of run) element.encode(writer, item);
  writer.running = running;
}

/** A slice. */
export function vec<T, Input = T>(element: Wire<T, Input>): Wire<T[], Slice<Input>> {
  return {
    ...elementParts(element),
    encode(writer, value) {
      writeRun(writer, value, element);
    },
    decode(reader) {
      const written = readU32(reader);
      const placement = written < PLACED_RUN ? undefined : readRunPlacement(reader);
      const length = written % PLACED_RUN;
      const value: T[] = [];
      for (let index = 0; index < length; index += 1) {
        value.push(element.decode(reader));
      }
      if (Array.isArray(placement)) {
        // What it is of what the call lent lies where the program has it.
        const lent = reader.lent.lentRuns.get(placement[0]);
        if (lent !== undefined) layGivenBack(value, lent, placement[1]);
      } else if (placement !== undefined) {
        // One of the island's own it lends a program that reads addresses lies where it says.
        layElements(value, placement.size, placement.align, fixedPlace(placement.at));
      }
      return value;
    },
  };
}

const U64_MAX = (1n << 64n) - 1n;

/**
 * An owned `Vec<T>`: its elements, then its capacity and the layout of its elements, which its
 * growth reads. A vector made where nothing handed its layout keeps no cap, and crosses as one
 * of no more room than it holds and no layout, an alignment of 0, which no type has.
 */
export function ownedVec<T>(element: Wire<T>): Wire<T[]> {
  return {
    ...elementParts(element),
    encode(writer, value) {
      writeRun(writer, value, element);
      const buffer = bufferOf(value);
      if (buffer === undefined) {
        writeU64(writer, BigInt(value.length));
        writeU64(writer, 0n);
        writeU64(writer, 0n);
        return;
      }
      writeU64(writer, buffer.layout.size === 0 ? U64_MAX : BigInt(buffer.cap));
      writeU64(writer, BigInt(buffer.layout.size));
      writeU64(writer, BigInt(buffer.layout.align));
    },
    decode(reader) {
      const written = readU32(reader);
      const placement = written < PLACED_RUN ? undefined : readRunPlacement(reader);
      if (Array.isArray(placement)) {
        throw new Error("the island's answer places a vector it owns in what the call lent");
      }
      const length = written % PLACED_RUN;
      const value: T[] = [];
      for (let index = 0; index < length; index += 1) {
        value.push(element.decode(reader));
      }
      const cap = readU64(reader);
      const layout: RustLayout = {
        size: Number(readU64(reader)),
        align: Number(readU64(reader)),
      };
      const vector = layout.align === 0 ? value : made(value, layout, cap);
      // A buffer of the island's own it hands a program that reads addresses lies there, until the
      // vector outgrows it as Rust's moves when it grows.
      if (placement !== undefined) elementsAt(vector, placement.at, cap * placement.size);
      return vector;
    },
  };
}
