import type { Bound as BoundObject } from "./bound.ts";

export * as Range from "./namespaces/range.ts";
export * as RangeInclusive from "./namespaces/range-inclusive.ts";
export * as RangeFrom from "./namespaces/range-from.ts";
export * as RangeTo from "./namespaces/range-to.ts";
export * as RangeToInclusive from "./namespaces/range-to-inclusive.ts";
export * as RangeFull from "./namespaces/range-full.ts";

export type { RangeBounds } from "./range.ts";
export * as Bound from "./namespaces/bound.ts";
export type BoundType<T> = BoundObject<T>;
export type { RangeBoundsRecord } from "./bound.ts";
export type { Range as RangeType, RangeInclusive as RangeInclusiveType, RangeFrom as RangeFromType, RangeTo as RangeToType, RangeToInclusive as RangeToInclusiveType, RangeFull as RangeFullType } from "./range-types.ts";
