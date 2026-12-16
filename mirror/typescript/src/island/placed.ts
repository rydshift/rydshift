// A mutable reference an island function gives back into what the call lent it to change. The
// island says where it is: the parameter, which of the places that parameter lends to change, in
// the order they were written, and the path of parts down to it, each by its position among the
// parts of what holds it in the order they cross; a slice or text by the part that holds it and
// the range of it. The program finds that place in its own value once what the island left is
// read back into it.

import { assignInPlace, isRef, ref, type Ref } from "../lang/ref.ts";
import { adopt } from "../vec/capacity.ts";
import { set } from "../vec/indexing.ts";
import { SliceMut } from "../vec/slice-mut.ts";
import { type Lent, misplaced, type Parted } from "./parts.ts";
import { readU8, readU32, readU64, type Reader, type Wire, type Writer } from "./wire.ts";

/** The places the parameter just written lends to change, in the order they were written. */
export function lentPlaces(writer: Writer): Lent[] {
  const lent = writer.lent;
  writer.lent = [];
  return lent;
}

/** How the program holds what a mutable reference lent or given back refers to. */
export type Holding = "place" | "object" | "vec" | "slice";

/** How the program holds what a mutable reference given back refers to. */
export type Answered = "place" | "object" | "elements" | "text";

/** Records the place `lent`, a parameter that is a mutable reference, among those it lends to change. */
export function lentPlace(writer: Writer, lent: unknown, holding: Holding, wire: Parted): undefined {
  writer.lent.push({ place: placeOf(lent, holding), wire });
}

function placeOf(lent: unknown, holding: Holding): Ref<unknown> {
  switch (holding) {
    case "place":
      if (isRef(lent)) return lent;
      break;
    case "object":
      if (lent instanceof Object) return ref(() => lent, (left) => { if (left instanceof Object) assignInPlace(lent, left); });
      break;
    case "vec":
      if (Array.isArray(lent)) return ref(() => lent, (left) => { if (Array.isArray(left)) adopt(lent, left); });
      break;
    case "slice":
      if (Array.isArray(lent) || lent instanceof SliceMut) {
        return ref(() => lent, (left) => {
          if (Array.isArray(left)) left.forEach((element, index) => set(lent, index, element));
        });
      }
      break;
  }
  return misplaced("a parameter it was not lent as");
}

/** What an empty slice or text given back is, which refers to no part. */
function nowhere(holding: Answered): unknown {
  switch (holding) {
    case "elements":
      return [];
    case "text":
      return ref(() => "", () => undefined);
    case "place":
    case "object":
      return misplaced("nothing");
  }
}

/**
 * The answer that is a mutable reference into what the call lent to change, found in `lent`, the
 * places of each parameter, and handed to the program as it holds it.
 */
export function placed(lent: readonly (readonly Lent[])[], holding: Answered): Wire<unknown> {
  return {
    encode() {
      throw new Error("a mutable reference given back is never written to an island");
    },
    decode(reader: Reader) {
      const tag = readU8(reader);
      if (tag === 0) return nowhere(holding);
      if (tag === 2) return misplaced("what it was not lent, which the program cannot reach");
      const parameter = readU32(reader);
      const index = readU32(reader);
      let current = lent[parameter]?.[index];
      const steps = readU32(reader);
      for (let step = 0; step < steps; step += 1) {
        const position = readU32(reader);
        const part = current?.wire.part;
        if (current === undefined || part === undefined) return misplaced("a value of no parts");
        current = part(current.place, position);
      }
      if (current === undefined) return misplaced("what the call did not lend");
      if (readU8(reader) === 1) {
        const start = Number(readU64(reader));
        const length = Number(readU64(reader));
        const range = current.wire.range;
        if (range === undefined) return misplaced("a value of no range");
        return range(current.place, start, length);
      }
      return holding === "place" ? current.place : current.place.v;
    },
  };
}
