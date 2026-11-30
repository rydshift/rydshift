import type { Ordering } from "../cmp/cmp.ts";
import type { FmtResult, Formatter } from "../fmt/fmt.ts";
import type { Clone, Debug, Default, Hash, Ord, PartialEq, PartialOrd } from "./traits.ts";
import type { Hasher } from "../hash/hash.ts";
import { pad } from "../fmt/fmt.ts";

export const PartialEqUnit = { eq: (_left: undefined, _right: undefined) => true } satisfies PartialEq<undefined>;

export const PartialOrdUnit = { partialCmp: (_left: undefined, _right: undefined): Ordering => "Equal" } satisfies PartialOrd<undefined>;

export const OrdUnit = { cmp: (_left: undefined, _right: undefined): Ordering => "Equal" } satisfies Ord<undefined>;

export const HashUnit = { hash: (_value: undefined, _state: Hasher) => undefined } satisfies Hash<undefined>;

export const CloneUnit = { clone: (_value: undefined) => undefined } satisfies Clone<undefined>;

export const DefaultUnit = { default: () => undefined } satisfies Default<undefined>;

/** As Rust's: `()` padded to the width it is given. */
export const DebugUnit = { fmt: (_value: undefined, formatter: Formatter): FmtResult => pad(formatter, "()") } satisfies Debug<undefined>;
