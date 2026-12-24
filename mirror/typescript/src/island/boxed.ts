import { boxedCell, isRef, type Ref } from "../lang/ref.ts";
import { misplaced, type Parted } from "./parts.ts";
import type { Wire } from "./wire.ts";

/** The cell the box at `place` is. */
function cellAt(place: Ref<unknown>): Ref<unknown> {
  const cell = place.v;
  return isRef<unknown>(cell) ? cell : misplaced("a box");
}

/** A box that is a cell, by `inner`, the codec of what it holds: it crosses as that, as every box does. */
export function boxed<T>(inner: Wire<T>): Wire<Ref<T>> {
  const parts: Parted = {};
  if (inner.part !== undefined) {
    const part = inner.part.bind(inner);
    parts.part = (place, index) => part(cellAt(place), index);
  }
  if (inner.range !== undefined) {
    const range = inner.range.bind(inner);
    parts.range = (place, start, length) => range(cellAt(place), start, length);
  }
  const held: Pick<Wire<Ref<T>>, "letGo" | "extent"> = {};
  if (inner.letGo !== undefined) held.letGo = inner.letGo.bind(inner);
  if (inner.extent !== undefined) {
    const extent = inner.extent.bind(inner);
    held.extent = (cell) => extent(cell.v);
  }
  return {
    ...parts,
    ...held,
    encode: (writer, cell) => inner.encode(writer, cell.v),
    decode: (reader) => boxedCell(inner.decode(reader)),
  };
}
