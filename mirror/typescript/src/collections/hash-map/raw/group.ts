// A group of control bytes, as hashbrown reads one on the target the program stands in for. A
// control byte is a full bucket's tag (its hash's top seven bits), `EMPTY` or `DELETED`.

export const EMPTY = 0xff;
export const DELETED = 0x80;

/** hashbrown's implementation of a group on the target: how many bytes it reads and how it matches a tag. */
export interface Group {
  readonly width: 4 | 8 | 16;
  /**
   * Whether a tag matches exactly the bytes that hold it. The generic implementation matches by
   * word arithmetic, whose borrow also matches a byte one above a match that differs from the
   * tag in its lowest bit.
   */
  readonly exact: boolean;
}

/** SSE2 on x86 and x86-64, and LSX on LoongArch: sixteen bytes. */
export const WIDE: Group = { width: 16, exact: true };
/** NEON on little-endian AArch64: eight bytes. */
export const NEON: Group = { width: 8, exact: true };
/** The generic implementation over a 64-bit word. */
export const GENERIC: Group = { width: 8, exact: false };
/** The generic implementation over a 32-bit word, on a 32-bit target. */
export const GENERIC_NARROW: Group = { width: 4, exact: false };

function full(byte: number): boolean {
  return (byte & 0x80) === 0;
}

/** The bytes of the group at `position` that match `tag`, lowest first. */
export function matchTag(group: Group, ctrl: Uint8Array, position: number, tag: number): number[] {
  const matched: number[] = [];
  let borrow = 0;
  for (let offset = 0; offset < group.width; offset++) {
    const byte = ctrl[position + offset] ?? EMPTY;
    if (group.exact) {
      if (byte === tag) matched.push(offset);
      continue;
    }
    // `cmp.wrapping_sub(0x0101..) & !cmp & 0x8080..`, one byte at a time from the lowest.
    const compared = byte ^ tag;
    const difference = compared - 1 - borrow;
    borrow = difference < 0 ? 1 : 0;
    if ((difference & 0x80) !== 0 && (compared & 0x80) === 0) matched.push(offset);
  }
  return matched;
}

export function hasEmpty(group: Group, ctrl: Uint8Array, position: number): boolean {
  for (let offset = 0; offset < group.width; offset++) {
    if ((ctrl[position + offset] ?? EMPTY) === EMPTY) return true;
  }
  return false;
}

/** The lowest byte of the group that is `EMPTY` or `DELETED`, or -1. */
export function firstSpecial(group: Group, ctrl: Uint8Array, position: number): number {
  for (let offset = 0; offset < group.width; offset++) {
    if (!full(ctrl[position + offset] ?? EMPTY)) return offset;
  }
  return -1;
}

/** The full bytes of the group, lowest first. */
export function matchFull(group: Group, ctrl: Uint8Array, position: number): number[] {
  const matched: number[] = [];
  for (let offset = 0; offset < group.width; offset++) {
    if (full(ctrl[position + offset] ?? EMPTY)) matched.push(offset);
  }
  return matched;
}

/** How many bytes from the start of the group come before its first `EMPTY` one. */
export function leadingNonEmpty(group: Group, ctrl: Uint8Array, position: number): number {
  let count = 0;
  while (count < group.width && (ctrl[position + count] ?? EMPTY) !== EMPTY) count++;
  return count;
}

/** How many bytes from the end of the group come after its last `EMPTY` one. */
export function trailingNonEmpty(group: Group, ctrl: Uint8Array, position: number): number {
  let count = 0;
  while (count < group.width && (ctrl[position + group.width - 1 - count] ?? EMPTY) !== EMPTY) count++;
  return count;
}
