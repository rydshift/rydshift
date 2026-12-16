// `LinkedList::extract_if`: each node stepped past before its element is asked about, and
// unlinked where the closure picks it, as Rust's does.
import { debugStruct, fieldDebugStruct, finishNonExhaustiveDebugStruct } from "../../fmt/builders.ts";
import type { FmtResult, Formatter } from "../../fmt/fmt.ts";
import { Iter } from "../../iter/iter.ts";
import { drop as dropClosure } from "../../lang/closure.ts";
import type { Ref } from "../../lang/ref.ts";
import { LINKED_LIST_EXTRACT_IF_NEXT_CALLED } from "../../lang/std-locations.ts";
import { calledAt } from "../../lang/tracked.ts";
import type { Debug } from "../../lang/traits.ts";
import { Debug as DebugOption, type Option, some } from "../../option/option.ts";
import { type LinkedList, type ListNode, place } from "./linked-list.ts";

export class ListExtractIf<T, Place> extends Iter<T> {
  /** How many nodes it has stepped past, of the length the list had when it was made. */
  stepped = 0;
  readonly length: number;

  constructor(
    readonly list: LinkedList<T>,
    readonly picks: (value: Place) => boolean,
    readonly placed: (node: ListNode<T>) => Place,
    /** The node it asks about next. */
    public node: ListNode<T> | null,
  ) {
    super();
    this.length = list.len;
  }

  next(): Option<T> {
    while (this.node !== null) {
      const node = this.node;
      this.node = node.next;
      this.stepped += 1;
      if (calledAt(this.picks, LINKED_LIST_EXTRACT_IF_NEXT_CALLED, this.placed(node))) {
        if (node.prev === null) this.list.head = node.next;
        else node.prev.next = node.next;
        if (node.next === null) this.list.tail = node.prev;
        else node.next.prev = node.prev;
        this.list.len -= 1;
        return some(node.element);
      }
    }
    return null;
  }

  override sizeHint(): [number, Option<number>] {
    return [0, some(this.length - this.stepped)];
  }

  override drop(): undefined {
    return dropClosure(this.picks);
  }

  /** `ExtractIf { peek, .. }`: the element it asks about next. */
  debug(element: Debug<T>, formatter: Formatter): FmtResult {
    const peek = this.node === null ? null : some(this.node.element);
    return finishNonExhaustiveDebugStruct(fieldDebugStruct(debugStruct(formatter, "ExtractIf"), "peek", peek, DebugOption(element)));
  }
}

/** The `Debug` of a list's `ExtractIf`. */
export function debugListExtractIf<T>(element: Debug<T>): Debug<Iter<T>> {
  return {
    fmt: (extracting, formatter) => {
      if (extracting instanceof ListExtractIf) return extracting.debug(element, formatter);
      throw new Error("rydshift: the `Debug` of an `ExtractIf` no list's `extract_if` made");
    },
  };
}

/** `extract_if`, the closure handed the place of each element. */
export function extractIf<T>(list: LinkedList<T>, picks: (value: Ref<T>) => boolean): ListExtractIf<T, Ref<T>> {
  return new ListExtractIf(list, picks, place, list.head);
}

/** The same of a list of the runtime's objects, which the closure changes in place. */
export function extractIfValue<T>(list: LinkedList<T>, picks: (value: T) => boolean): ListExtractIf<T, T> {
  return new ListExtractIf(list, picks, (node) => node.element, list.head);
}
