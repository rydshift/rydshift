// The records of `str` and `String`: how text compares, hashes, clones, parses and formats.
import type { Formatter } from "../fmt/fmt.ts";
import type { Clone, Debug, Default, Display, FromStr, Hash, Ord, PartialEq, PartialOrd } from "../lang/traits.ts";
import type { Hasher } from "../hash/hash.ts";
import type { Result } from "../result/index.ts";
import { ok } from "../result/result.ts";
import { escapeCharDebug } from "../char/char.ts";
import { pad as padFormatter, writeStrFormatter } from "../fmt/fmt.ts";
import { writeStr as writeStrHasher } from "../hash/hash.ts";
import { compare } from "./str.ts";

export const PartialEqStr = { eq: (left: string, right: string) => left === right } satisfies PartialEq<string>;

export const PartialOrdStr = { partialCmp: compare } satisfies PartialOrd<string>;

export const OrdStr = { cmp: compare } satisfies Ord<string>;

export const HashStr = { hash: (value: string, state: Hasher) => writeStrHasher(state, value), primitiveKey: true } satisfies Hash<string> & { primitiveKey: true };

export const CloneStr = { clone: (value: string) => value } satisfies Clone<string>;

export const DefaultStr = { default: () => "" } satisfies Default<string>;

/** `String::from_str`, which takes any text as it is. */
export function fromStr(value: string): Result<string, never> {
  return ok(value);
}

export const FromStrStr: FromStr<string, never> = { fromStr };

export const DisplayStr = { fmt: (value: string, formatter: Formatter) => padFormatter(formatter, value) } satisfies Display<string>;

export const DebugStr = { fmt: (value: string, formatter: Formatter) => writeStrFormatter(formatter, `"${[...value].map((character) => escapeCharDebug(character, "\"")).join("")}"`) } satisfies Debug<string>;
