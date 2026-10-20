import { invalidArgument } from "../lang/boundary.ts";
import type { Formatter } from "../fmt/fmt.ts";
import type {
  Clone,
  Debug,
  Default,
  Display,
  FromStr,
  Hash,
  Ord,
  PartialEq,
  PartialOrd,
} from "../lang/traits.ts";
import type { Hasher } from "../hash/hash.ts";
import type { Result } from "../result/index.ts";
import { pad as padFormatter, writeStrFormatter } from "../fmt/fmt.ts";
import { writeU8 as writeU8Hasher } from "../hash/hash.ts";

export class ParseBoolError extends Error {
  constructor() {
    super("provided string was not `true` or `false`");
    this.name = "ParseBoolError";
  }
}

export const DisplayParseBoolError: Display<ParseBoolError> = {
  fmt: (_value, formatter) =>
    writeStrFormatter(formatter, "provided string was not `true` or `false`"),
};

export const DebugParseBoolError: Debug<ParseBoolError> = {
  fmt: (_value, formatter) => writeStrFormatter(formatter, "ParseBoolError"),
};

const display = {
  fmt: (value: boolean, formatter: Formatter) =>
    padFormatter(formatter, value ? "true" : "false"),
};

/** Rejects a value from outside generated code that is not a `bool`. */
export function expect(value: unknown): undefined {
    if (typeof value !== "boolean") invalidArgument("bool", value);
  }

export function fromStr(value: string): Result<boolean, ParseBoolError> {
    if (value === "true") return { ok: true, value: true };
    if (value === "false") return { ok: true, value: false };
    return { ok: false, error: new ParseBoolError() };
  }

export const FromStrBool: FromStr<boolean, ParseBoolError> = { fromStr };

export const Not = { not: (value: boolean): boolean => !value };

export const BitAnd = { bitand: (left: boolean, right: boolean): boolean => left && right };

export const BitOr = { bitor: (left: boolean, right: boolean): boolean => left || right };

export const BitXor = { bitxor: (left: boolean, right: boolean): boolean => left !== right };

export const PartialEqBool = {
    eq: (left: boolean, right: boolean) => left === right,
  } satisfies PartialEq<boolean>;

export const PartialOrdBool = {
    partialCmp: (left: boolean, right: boolean) =>
      left === right ? "Equal" : left ? "Greater" : "Less",
  } satisfies PartialOrd<boolean>;

export const OrdBool = {
    cmp: (left: boolean, right: boolean) =>
      left === right ? "Equal" : left ? "Greater" : "Less",
  } satisfies Ord<boolean>;

export const HashBool = {
    hash: (value: boolean, state: Hasher) => writeU8Hasher(state, value ? 1 : 0),
    primitiveKey: true,
  } satisfies Hash<boolean> & { primitiveKey: true };

export const CloneBool = { clone: (value: boolean) => value } satisfies Clone<boolean>;

export const DefaultBool = { default: () => false } satisfies Default<boolean>;

export const DisplayBool = display satisfies Display<boolean>;

export const DebugBool = display satisfies Debug<boolean>;
