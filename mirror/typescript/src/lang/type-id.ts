// `any::TypeId`, held as rustc's 128-bit hash of the type written as 32 hex digits: the high word's,
// then the low word's, as Rust's holds the two words on a little-endian target.
import type { Clone, Debug, Hash, Ord, PartialEq, PartialOrd } from "./traits.ts";
import type { Ordering } from "../cmp/cmp.ts";
import type { Hasher } from "../hash/hash.ts";
import { writeU64 } from "../hash/hash.ts";
import { type FmtResult, type Formatter, writeStrFormatter } from "../fmt/fmt.ts";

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

/** An entry of the program's table of composed identities: the template, its atoms' identities, and the instance's. */
export type ComposedIdentityEntry = readonly [string, readonly string[], string];

const composedKey = (template: string, atoms: readonly string[]): string => `${template}:${atoms.join(",")}`;

const composedTable = new Map<string, string>();

/** Adds rustc's identity of each instance of a composed type to the program's, whose build, and that of each package it imports, tabulates its own. */
export function setComposedIdentities(entries: readonly ComposedIdentityEntry[]): undefined {
  for (const [template, atoms, identity] of entries) composedTable.set(composedKey(template, atoms), identity);
}

/**
 * rustc's identity of an instance of a composed type: the program's table's, of rustc's hash of the type as its item writes it
 * and of its atoms' identities, as no hash of parts is rustc's.
 */
export function composedIdentity(template: string, atoms: readonly string[]): string {
  const identity = tabulatedIdentity(template, atoms);
  if (identity === undefined) throw new Error(UNTABULATED_IDENTITY);
  return identity;
}

/** What reading the identity of an instance of a composed type the program's build did not tabulate fails with. */
export const UNTABULATED_IDENTITY = "rydshift: an instance of a composed type the program's build did not tabulate";

/** The program's table's identity of an instance of a composed type, where its build tabulated it. */
export function tabulatedIdentity(template: string, atoms: readonly string[]): string | undefined {
  return composedTable.get(composedKey(template, atoms));
}

export const PartialEqTypeId = { eq: (left: string, right: string) => left === right } satisfies PartialEq<string>;

export const PartialOrdTypeId = { partialCmp: compare } satisfies PartialOrd<string>;

export const OrdTypeId = { cmp: compare } satisfies Ord<string>;

/** Rust's hashes the second word alone, the high half. */
export const HashTypeId = {
  hash: (identity: string, state: Hasher): undefined => writeU64(state, BigInt(`0x${highWord(identity)}`)),
  primitiveKey: true,
} satisfies Hash<string> & { primitiveKey: true };

export const CloneTypeId = { clone: (identity: string) => identity } satisfies Clone<string>;

/** `TypeId({:#034x})` of the hash, written whatever the formatter's flags. */
export const DebugTypeId = {
  fmt: (identity: string, formatter: Formatter): FmtResult => writeStrFormatter(formatter, `TypeId(0x${identity})`),
} satisfies Debug<string>;
