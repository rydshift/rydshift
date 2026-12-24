import { deref, isRef, type Ref } from "../lang/ref.ts";
import { type Cow, plainGiven } from "./cow.ts";

/**
 * The records of the standard library's `Deref`, `AsRef` and `Borrow` of a `Cow` of a slice, as
 * generic code takes them beside an impl of the program's for every `Cow` that keeps where what its
 * `Cow` borrows lies: each reads the `Cow` of the value a `Ref` it is handed was placed as, and
 * lends a borrow where that `Ref` says it lies.
 */

/** A `Cow` as such generic code holds it. */
type KeptCow<B, O> = Cow<B | Ref<B>, O>;

/** A reference to one as generic code keeps it: the object it is, or the `Ref` of its place. */
type KeptHolder<B, O> = KeptCow<B, O> | Ref<KeptCow<B, O>>;

/**
 * Where what a `Cow` generic code keeps lends lies: a borrow's own `Ref`, and otherwise where
 * `lends`, the record's member that says so, has the plain `Cow`'s. A slice's lies in its row, so
 * no place of the holder is needed.
 */
function keptLends<B, O>(lends: (holder: Cow<B, O>) => Ref<B>): (holder: KeptHolder<B, O>) => Ref<B> {
	return (holder) => {
		const cow = deref<KeptCow<B, O>>(holder);
		if (cow.tag === "Borrowed") {
			const lent = cow[0];
			if (isRef(lent)) return lent;
		}
		return lends(plainGiven(cow));
	};
}

type DerefRecord<B, O> = {
	deref(value: Cow<B, O>): B;
	derefLent?(holder: Cow<B, O> | Ref<Cow<B, O>>): Ref<B>;
};

type KeptDeref<B, O> = {
	deref(value: KeptCow<B, O>): B;
	derefLent?(holder: KeptHolder<B, O>): Ref<B>;
};

export function keptDeref<B, O, R extends DerefRecord<B, O>>(
	record: R & DerefRecord<B, O>,
): Omit<R, keyof DerefRecord<B, O>> & KeptDeref<B, O> {
	const derefLent: DerefRecord<B, O>["derefLent"] = record.derefLent;
	return {
		...record,
		deref: (value: KeptCow<B, O>) => record.deref(plainGiven(value)),
		...(derefLent === undefined ? {} : {
			derefLent: keptLends<B, O>((holder) => derefLent.call(record, holder)),
		}),
	};
}

type AsRefRecord<B, O> = {
	asRef(value: Cow<B, O>): B;
	asRefLent?(holder: Cow<B, O> | Ref<Cow<B, O>>): Ref<B>;
};

type KeptAsRef<B, O> = {
	asRef(value: KeptCow<B, O>): B;
	asRefLent?(holder: KeptHolder<B, O>): Ref<B>;
};

export function keptAsRef<B, O, R extends AsRefRecord<B, O>>(
	record: R & AsRefRecord<B, O>,
): Omit<R, keyof AsRefRecord<B, O>> & KeptAsRef<B, O> {
	const asRefLent: AsRefRecord<B, O>["asRefLent"] = record.asRefLent;
	return {
		...record,
		asRef: (value: KeptCow<B, O>) => record.asRef(plainGiven(value)),
		...(asRefLent === undefined ? {} : {
			asRefLent: keptLends<B, O>((holder) => asRefLent.call(record, holder)),
		}),
	};
}

type BorrowRecord<B, O> = {
	borrow(value: Cow<B, O>): B;
	borrowLent?(holder: Cow<B, O> | Ref<Cow<B, O>>): Ref<B>;
};

type KeptBorrow<B, O> = {
	borrow(value: KeptCow<B, O>): B;
	borrowLent?(holder: KeptHolder<B, O>): Ref<B>;
};

export function keptBorrow<B, O, R extends BorrowRecord<B, O>>(
	record: R & BorrowRecord<B, O>,
): Omit<R, keyof BorrowRecord<B, O>> & KeptBorrow<B, O> {
	const borrowLent: BorrowRecord<B, O>["borrowLent"] = record.borrowLent;
	return {
		...record,
		borrow: (value: KeptCow<B, O>) => record.borrow(plainGiven(value)),
		...(borrowLent === undefined ? {} : {
			borrowLent: keptLends<B, O>((holder) => borrowLent.call(record, holder)),
		}),
	};
}
