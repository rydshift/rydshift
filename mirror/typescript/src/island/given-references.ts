// Where each shared reference to a sized value an island gives back refers, in a crate that reads
// addresses: the program notes where it writes each value it lends behind one, and the island says
// after its answer where each reference in it refers (`rydshift_island`'s `wire/lent_values.rs`).

import type { Ref } from "../lang/ref.ts";
import type { Parted } from "./parts.ts";
import { Reader, readU32, readU64, readU8 } from "./wire.ts";

/**
 * A shared reference a call lends whose address the crate reads, by the type it refers to, with the
 * codec its parts are found by.
 */
export interface LentValue {
  readonly kind: string;
  readonly reference: Ref<unknown>;
  readonly wire: Parted;
}

/**
 * Where a shared reference an answer gives refers: to a value the call lent, or the part of it
 * `path` leads to, to the island's own memory, or into an allocation both sides share.
 */
export type GivenReference =
  | { readonly refers: "lent"; readonly noted: readonly LentValue[]; readonly path: readonly number[] }
  | { readonly refers: "island"; readonly at: bigint }
  | { readonly refers: "shared" };

/**
 * Takes off the end of an answer where each shared reference it gives refers, as the island writes
 * them (`lent_values.rs`): where in the answer its value is, and what of `lent`, the program's
 * references by where in the arguments each value was written, it is to or into, or where the
 * island has it. How many bytes they are is the last `u32`.
 */
export function readGivenReferences(reader: Reader, lent: ReadonlyMap<number, readonly LentValue[]>): undefined {
  const counted = reader.bytes.length - 4;
  const start = counted < reader.at ? -1 : counted - reader.view.getUint32(counted, true);
  if (start < reader.at) throw new Error("the island's answer does not say how many bytes say where its references refer");
  const entries = new Reader(reader.bytes.subarray(start, counted));
  const given = new Map<number, GivenReference[]>();
  while (entries.at < entries.bytes.length) {
    const at = readU32(entries);
    const reference = readGivenReference(entries, lent);
    const already = given.get(at);
    if (already === undefined) given.set(at, [reference]);
    else already.push(reference);
  }
  reader.bytes = reader.bytes.subarray(0, start);
  reader.view = new DataView(reader.bytes.buffer, reader.bytes.byteOffset, start);
  reader.givenReferences = given;
}

function readGivenReference(entries: Reader, lent: ReadonlyMap<number, readonly LentValue[]>): GivenReference {
  const refers = readU8(entries);
  switch (refers) {
    case 0: {
      const noted = lent.get(readU32(entries)) ?? [];
      const path = Array.from({ length: readU32(entries) }, () => readU32(entries));
      return { refers: "lent", noted, path };
    }
    case 1:
      return { refers: "island", at: readU64(entries) };
    case 2:
      return { refers: "shared" };
    default:
      throw new Error(`the island says a reference refers in no way there is: ${refers}`);
  }
}

/**
 * Where the reference whose value `reader` reads next refers, where the answer says. One inside
 * another may start where it does, so each reference read takes its own, the outer first.
 */
export function takeGivenReference(reader: Reader): GivenReference | undefined {
  return reader.givenReferences.get(reader.at)?.shift();
}

/** Adds `noted` to what `lent` has where a value starts `at`. */
export function noteLentValues(lent: Map<number, LentValue[]>, at: number, noted: readonly LentValue[]): undefined {
  const already = lent.get(at);
  if (already === undefined) lent.set(at, [...noted]);
  else already.push(...noted);
}
