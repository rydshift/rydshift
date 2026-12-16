import type { Ordering } from "../cmp/cmp.ts";
import type { Hasher } from "../hash/hash.ts";
import type { Location } from "../lang/location.ts";
import type {
	Clone as CloneRecord,
	Debug as DebugRecord,
	Default as DefaultRecord,
	Display as DisplayRecord,
	Hash as HashRecord,
	Ord as OrdRecord,
	PartialEq as PartialEqRecord,
} from "../lang/traits.ts";

/** The standard `Deref` record handed to a derived `Pin` record. */
export interface DerefRecord<Pointer, Target> {
	deref(value: Pointer): Target;
}

interface PartialOrdAcross<Left, Right> {
	partialCmp(left: Left, right: Right, at?: Location): Ordering | null;
	lt?(left: Left, right: Right, at?: Location): boolean;
	le?(left: Left, right: Right, at?: Location): boolean;
	gt?(left: Left, right: Right, at?: Location): boolean;
	ge?(left: Left, right: Right, at?: Location): boolean;
}

/** `Pin<P>` clones as `P` does, its `clone_from` the provided one, as it derives `Clone`. */
export function Clone<Pointer>(pointer: CloneRecord<Pointer>): CloneRecord<Pointer> {
	return { clone: (value, at) => pointer.clone(value, at) };
}

export function Debug<Pointer>(pointer: DebugRecord<Pointer>): DebugRecord<Pointer> {
	return pointer;
}

/** `fmt::Pointer` of a pin: its pointer's, the address the pin holds. */
export function Pointer<Held>(pointer: DebugRecord<Held>): DebugRecord<Held> {
	return pointer;
}

export function Display<Pointer>(pointer: DisplayRecord<Pointer>): DisplayRecord<Pointer> {
	return pointer;
}

export function Default<Pointer>(pointer: DefaultRecord<Pointer>): DefaultRecord<Pointer> {
	return pointer;
}

/** Pinned pointers compare the values to which they dereference. */
export function PartialEq<Left, Right, LeftTarget, RightTarget>(
	leftView: DerefRecord<Left, LeftTarget>,
	rightView: DerefRecord<Right, RightTarget>,
	inner: PartialEqRecord<LeftTarget, RightTarget>,
): PartialEqRecord<Left, Right> {
	return {
		eq: (left, right, at) => inner.eq(leftView.deref(left), rightView.deref(right), at),
		ne: (left, right, at) => {
			const leftTarget = leftView.deref(left);
			const rightTarget = rightView.deref(right);
			return inner.ne !== undefined
				? inner.ne(leftTarget, rightTarget, at)
				: !inner.eq(leftTarget, rightTarget, at);
		},
	};
}

/** Every `PartialOrd` method of pinned pointers forwards to their targets. */
export function PartialOrd<Left, Right, LeftTarget, RightTarget>(
	leftView: DerefRecord<Left, LeftTarget>,
	rightView: DerefRecord<Right, RightTarget>,
	inner: PartialOrdAcross<LeftTarget, RightTarget>,
): PartialOrdAcross<Left, Right> {
	const targets = (left: Left, right: Right): [LeftTarget, RightTarget] =>
		[leftView.deref(left), rightView.deref(right)];
	return {
		partialCmp: (left, right, at): Ordering | null => {
			const [leftTarget, rightTarget] = targets(left, right);
			return inner.partialCmp(leftTarget, rightTarget, at);
		},
		lt: (left, right, at) => {
			const [leftTarget, rightTarget] = targets(left, right);
			return inner.lt !== undefined
				? inner.lt(leftTarget, rightTarget, at)
				: inner.partialCmp(leftTarget, rightTarget, at) === "Less";
		},
		le: (left, right, at) => {
			const [leftTarget, rightTarget] = targets(left, right);
			if (inner.le !== undefined) return inner.le(leftTarget, rightTarget, at);
			const ordering = inner.partialCmp(leftTarget, rightTarget, at);
			return ordering === "Less" || ordering === "Equal";
		},
		gt: (left, right, at) => {
			const [leftTarget, rightTarget] = targets(left, right);
			return inner.gt !== undefined
				? inner.gt(leftTarget, rightTarget, at)
				: inner.partialCmp(leftTarget, rightTarget, at) === "Greater";
		},
		ge: (left, right, at) => {
			const [leftTarget, rightTarget] = targets(left, right);
			if (inner.ge !== undefined) return inner.ge(leftTarget, rightTarget, at);
			const ordering = inner.partialCmp(leftTarget, rightTarget, at);
			return ordering === "Greater" || ordering === "Equal";
		},
	};
}

export function Ord<Pointer, Target>(
	view: DerefRecord<Pointer, Target>, inner: OrdRecord<Target>,
): OrdRecord<Pointer> {
	return { cmp: (left, right) => inner.cmp(view.deref(left), view.deref(right)) };
}

export function Hash<Pointer, Target>(
	view: DerefRecord<Pointer, Target>, inner: HashRecord<Target>,
): HashRecord<Pointer> {
	return { hash: (value, state: Hasher) => inner.hash(view.deref(value), state) };
}
