import type { Formatter } from "../../fmt/fmt.ts";
import { writeStrFormatter } from "../../fmt/fmt.ts";
import { writeIsize as writeIsizeHasher } from "../../hash/hash.ts";
import type { Clone, Debug, Hash, PartialEq } from "../../lang/traits.ts";
import type { AtomicOrdering } from "./atomic.ts";

export const Relaxed: AtomicOrdering = "Relaxed";
export const Release: AtomicOrdering = "Release";
export const Acquire: AtomicOrdering = "Acquire";
export const AcqRel: AtomicOrdering = "AcqRel";
export const SeqCst: AtomicOrdering = "SeqCst";
export const DebugOrdering: Debug<AtomicOrdering> = {
	fmt: (value, formatter: Formatter) => writeStrFormatter(formatter, value),
};
export const CloneOrdering: Clone<AtomicOrdering> = { clone: (value) => value };
export const PartialEqOrdering: PartialEq<AtomicOrdering> = { eq: (left, right) => left === right };
export const HashOrdering: Hash<AtomicOrdering> = {
	hash: (value, state) => writeIsizeHasher(state, [Relaxed, Release, Acquire, AcqRel, SeqCst].indexOf(value)),
};
