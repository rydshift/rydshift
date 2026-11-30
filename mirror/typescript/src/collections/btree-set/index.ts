import type { BTreeSet as BTreeSetObject } from "./btree-set.ts";

export * as BTreeSet from "./namespaces/btree-set.ts";
export type BTreeSetType<T> = BTreeSetObject<T>;
export type {
	Difference as BTreeSetDifference,
	Intersection as BTreeSetIntersection,
	SymmetricDifference as BTreeSetSymmetricDifference,
	Union as BTreeSetUnion,
} from "./operations.ts";
