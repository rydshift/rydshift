// `any::TypeId`, held as rustc's 128-bit hash of the type written as 32 hex digits: the high word's,
// then the low word's, as Rust's holds the two words on a little-endian target.
import type { Clone, Debug, Hash, Ord, PartialEq, PartialOrd } from "./traits.ts";
import type { Ordering } from "../cmp/index.ts";
import type { Hasher } from "../hash/hash.ts";
import { writeU64 } from "../hash/hash.ts";
import { writeStrFormatter } from "../fmt/fmt.ts";

const lowWord = (identity: string): string => identity.slice(16);
const highWord = (identity: string): string => identity.slice(0, 16);

/** Fixed-width lowercase hex orders as the number it writes. */
function compareWords(left: string, right: string): Ordering {
  return left < right ? "Less" : left > right ? "Greater" : "Equal";
}

/** As Rust's derive orders the two words: the low half first. */
function compare(left: string, right: string): Ordering {
  const low = compareWords(lowWord(left), lowWord(right));
  return low === "Equal" ? compareWords(highWord(left), highWord(right)) : low;
}

export const PartialEqTypeId = { eq: (left: string, right: string) => left === right } satisfies PartialEq<string>;

export const PartialOrdTypeId = { partialCmp: compare } satisfies PartialOrd<string>;

export const OrdTypeId = { cmp: compare } satisfies Ord<string>;

/** Rust's hashes the second word alone, the high half. */
export const HashTypeId = {
  hash: (identity: string, state: Hasher) => writeU64(state, BigInt(`0x${highWord(identity)}`)),
  primitiveKey: true,
} satisfies Hash<string> & { primitiveKey: true };

export const CloneTypeId = { clone: (identity: string) => identity } satisfies Clone<string>;

/** `TypeId({:#034x})` of the hash, written whatever the formatter's flags. */
export const DebugTypeId = {
  fmt: (identity: string, formatter) => writeStrFormatter(formatter, `TypeId(0x${identity})`),
} satisfies Debug<string>;
