// Where the value of each `RefCell` or lock lies whose value's address the program reads: in the cell, at
// the offset Rust lays it out at, which its guards lend it at.
import { elementPlace, PlaceAddress, reserved, viewedOrigin } from "../lang/address.ts";

const valuePlaces = new WeakMap<object, PlaceAddress>();

/** `cell`, of `size` bytes, whose value lies `offset` bytes into it. */
export function laidOutCell<C extends object>(cell: C, size: bigint, offset: bigint): C {
  reserved(cell, size);
  valuePlaces.set(cell, new PlaceAddress(cell, offset));
  return cell;
}

/** `guard`, of a heap's greatest, lends the element of `values` at `index`, where its elements were laid out. */
export function placeElement(guard: object, values: readonly unknown[], index: number): undefined {
  const lying = elementPlace(values, index);
  if (lying !== undefined) valuePlaces.set(guard, lying);
}

/** Where the value of `cell` lies, where a borrow of it laid it out: a view's where the cell it views lies. */
export function valuePlace(cell: object): PlaceAddress | undefined {
  return valuePlaces.get(cell) ?? valuePlaces.get(viewedOrigin(cell));
}
