// The records of `str` and `String`: how text compares, hashes, clones, parses and formats.
import type { FmtResult, Formatter } from "../fmt/fmt.ts";
import type { Clone, Debug, Default, Display, FromStr, Hash, Ord, PartialEq, PartialOrd } from "../lang/traits.ts";
import type { Hasher } from "../hash/hash.ts";
import type { Result } from "../result/result.ts";
import { ok } from "../result/result.ts";
import { escapeCharDebug } from "../char/char.ts";
import { failed, pad as padFormatter, writeChar as writeCharFormatter, writeStrFormatter } from "../fmt/fmt.ts";
import { writeStr as writeStrHasher } from "../hash/hash.ts";
import { compare } from "./str.ts";
import { from as fromRustString } from "../string/basics.ts";
import type { Location } from "../lang/location.ts";
import type { Integer } from "../num/integer/spec.ts";
import type { RangeBounds } from "../ops/range.ts";
import { sliceRange } from "./str.ts";

export const IndexStr = {
  index: (left: string, right: RangeBounds<Integer>, at?: Location): string => sliceRange(left, right, at),
};

export const PartialEqStr = { eq: (left: string, right: string) => left === right } satisfies PartialEq<string>;

export const PartialOrdStr = { partialCmp: compare } satisfies PartialOrd<string>;

export const OrdStr = { cmp: compare } satisfies Ord<string>;

export const HashStr = { hash: (value: string, state: Hasher): undefined => writeStrHasher(state, value), primitiveKey: true } satisfies Hash<string> & { primitiveKey: true };

export const CloneStr = { clone: (value: string) => value } satisfies Clone<string>;

export const DefaultStr = { default: () => "" } satisfies Default<string>;

/** `String::from_str`, which takes any text as it is. */
export function fromStr(value: string): Result<string, never> {
  return ok(value);
}

export const FromStrStr: FromStr<string, never> = { fromStr };

export const DisplayStr = {
  fmt: (value: string, formatter: Formatter): FmtResult => padFormatter(formatter, value),
  specToString: fromRustString,
} satisfies Display<string>;

/**
 * Between double quotes, each character as `char`'s `Debug` escapes it but for a single quote,
 * written as Rust's: the plain run before each escape, then the escape, each by `write_str`.
 */
export const DebugStr = {
  fmt: (value: string, formatter: Formatter): FmtResult => {
    const opened = writeCharFormatter(formatter, "\"");
    if (failed(opened)) return opened;
    let plain = "";
    for (const character of value) {
      const escaped = escapeCharDebug(character, "\"");
      if (escaped === character) {
        plain += character;
        continue;
      }
      const run = writeStrFormatter(formatter, plain);
      if (failed(run)) return run;
      plain = "";
      const escape = writeStrFormatter(formatter, escaped);
      if (failed(escape)) return escape;
    }
    const rest = writeStrFormatter(formatter, plain);
    return failed(rest) ? rest : writeCharFormatter(formatter, "\"");
  },
} satisfies Debug<string>;
