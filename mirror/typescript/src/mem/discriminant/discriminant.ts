import { debugTupleFieldsFinish } from "../../fmt/builders.ts";
import type { Debug } from "../../lang/traits.ts";

/**
 * The `Debug` of a `mem::Discriminant`: `Discriminant(3)`, the discriminant written by `inner`,
 * the `Debug` of the integer it is. Its other records are that integer's.
 */
export function debugOf<D>(inner: Debug<D>): Debug<D> {
	return { fmt: (value, formatter) => debugTupleFieldsFinish(formatter, "Discriminant", [value], [inner]) };
}
