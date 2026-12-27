import type { Ordering } from "../cmp/cmp.ts";
import { FORMATTED, LITERAL, unwinding, withCleanup } from "../lang/panic.ts";
import type { Location } from "../lang/location.ts";
import type { Buffer } from "../vec/capacity.ts";
import type { SliceMut } from "../vec/slice-mut.ts";
import { stdAt, StdSite } from "../lang/std-site.ts";
import {
	BOX_IS_EMPTY_IS_EMPTY,
	BOX_LAST_SOURCE,
	BOX_LEN_LEN,
	BOX_NEXT_BACK_NEXT_BACK,
	BOX_NEXT_NEXT,
	BOX_NTH_BACK_NTH_BACK,
	BOX_NTH_NTH,
	BOX_SIZE_HINT_SIZE_HINT,
	CHAIN_ADVANCE_BACK_BY_ADVANCE_BACK_BY_A2,
	CHAIN_ADVANCE_BACK_BY_ADVANCE_BACK_BY_B1,
	CHAIN_ADVANCE_BY_ADVANCE_BY_A1,
	CHAIN_ADVANCE_BY_ADVANCE_BY_B2,
	CHAIN_COUNT_FIRST,
	CHAIN_COUNT_SECOND,
	CHAIN_FIND_FIND_A1,
	CHAIN_FIND_FIND_INNER2,
	CHAIN_FOLD_FOLD_A1,
	CHAIN_FOLD_FOLD_B2,
	CHAIN_LAST_FIRST,
	CHAIN_LAST_SECOND,
	CHAIN_NEXT_BACK_NEXT_BACK_B1,
	CHAIN_NEXT_BACK_NEXT_BACK_INNER2,
	CHAIN_NEXT_NEXT,
	CHAIN_NTH_ADVANCE_BY,
	CHAIN_NTH_BACK_ADVANCE_BACK_BY,
	CHAIN_NTH_BACK_NEXT_BACK,
	CHAIN_NTH_BACK_NTH_BACK,
	CHAIN_NTH_NEXT,
	CHAIN_NTH_NTH,
	CHAIN_RFIND_RFIND_B1,
	CHAIN_RFIND_RFIND_INNER2,
	CHAIN_RFOLD_RFOLD_A2,
	CHAIN_RFOLD_RFOLD_B1,
	CHAIN_SIZE_HINT_SIZE_HINT_A1,
	CHAIN_SIZE_HINT_SIZE_HINT_A4,
	CHAIN_SIZE_HINT_SIZE_HINT_B2,
	CHAIN_SIZE_HINT_SIZE_HINT_B3,
	CHAIN_TRY_FOLD_TRY_FOLD_A1,
	CHAIN_TRY_FOLD_TRY_FOLD_B2,
	CHAIN_TRY_RFOLD_TRY_RFOLD_A2,
	CHAIN_TRY_RFOLD_TRY_RFOLD_B1,
	CLONED_FOLD_CLONE,
	CLONED_IS_EMPTY_IS_EMPTY,
	CLONED_ITEM_CLONE,
	CLONED_LEN_LEN,
	CLONED_NEXT_BACK_NEXT_BACK,
	CLONED_NEXT_NEXT,
	CLONED_OPTION_CLONE,
	CLONED_RFOLD_CLONE,
	CLONED_SIZE_HINT_SIZE_HINT,
	CLONED_TRY_FOLD_CLONE,
	CLONED_TRY_FOLD_TRY_FOLD,
	CLONED_TRY_RFOLD_TRY_RFOLD,
	COPIED_ADVANCE_BACK_BY_ADVANCE_BACK_BY,
	COPIED_ADVANCE_BY_ADVANCE_BY,
	COPIED_COUNT_SOURCE,
	COPIED_FOLD_FOLD,
	COPIED_IS_EMPTY_IS_EMPTY,
	COPIED_LAST_SOURCE,
	COPIED_LEN_LEN,
	COPIED_NEXT_BACK_NEXT_BACK,
	COPIED_NEXT_NEXT,
	COPIED_NTH_NTH,
	COPIED_RFOLD_RFOLD,
	COPIED_SIZE_HINT_SIZE_HINT,
	COPIED_TRY_FOLD_TRY_FOLD,
	COPIED_TRY_RFOLD_TRY_RFOLD,
	CYCLE_ADVANCE_BY_ADVANCE_BY_ITER1,
	CYCLE_ADVANCE_BY_ADVANCE_BY_ITER2,
	CYCLE_ADVANCE_BY_CLONE,
	CYCLE_NEXT_CLONE,
	CYCLE_NEXT_NEXT_ITER1,
	CYCLE_NEXT_NEXT_ITER2,
	CYCLE_SIZE_HINT_SIZE_HINT,
	CYCLE_TRY_FOLD_CLONE,
	CYCLE_TRY_FOLD_TRY_FOLD_ITER1,
	CYCLE_TRY_FOLD_TRY_FOLD_ITER2,
	CYCLE_TRY_FOLD_TRY_FOLD_ITER3,
	ENUMERATE_ADVANCE_BACK_BY_ADVANCE_BACK_BY,
	ENUMERATE_ADVANCE_BY_ADVANCE_BY,
	ENUMERATE_COUNT_SOURCE,
	ENUMERATE_FOLD_FOLD,
	ENUMERATE_IS_EMPTY_IS_EMPTY,
	ENUMERATE_LEN_LEN,
	ENUMERATE_NEXT_BACK_LEN,
	ENUMERATE_NEXT_BACK_NEXT_BACK,
	ENUMERATE_NEXT_NEXT,
	ENUMERATE_NTH_BACK_LEN,
	ENUMERATE_NTH_BACK_NTH_BACK,
	ENUMERATE_NTH_NTH,
	ENUMERATE_RFOLD_LEN,
	ENUMERATE_RFOLD_RFOLD,
	ENUMERATE_SIZE_HINT_SIZE_HINT,
	ENUMERATE_TRY_FOLD_TRY_FOLD,
	ENUMERATE_TRY_RFOLD_LEN,
	ENUMERATE_TRY_RFOLD_TRY_RFOLD,
	EXACT_SIZE_ADVANCE_BACK_BY,
	EXACT_SIZE_ITERATOR_LEN,
	FILTER_COUNT_SIZE_HINT,
	FILTER_FOLD_FOLD,
	FILTER_MAP_FOLD_FOLD,
	FN_MUT_CALL_MUT,
	FILTER_MAP_NEXT_BACK_TRY_RFOLD,
	FILTER_MAP_NEXT_FIND_MAP,
	FILTER_MAP_RFOLD_RFOLD,
	FILTER_MAP_SIZE_HINT_SIZE_HINT,
	FILTER_MAP_TRY_FOLD_TRY_FOLD,
	FILTER_MAP_TRY_RFOLD_TRY_RFOLD,
	FILTER_NEXT_BACK_RFIND,
	FILTER_NEXT_FIND,
	FILTER_RFOLD_RFOLD,
	FILTER_SIZE_HINT_SIZE_HINT,
	FILTER_TRY_FOLD_TRY_FOLD,
	FILTER_TRY_RFOLD_TRY_RFOLD,
	FLATTEN_COMPAT_ADVANCE_BACK_BY_ADVANCE_BACK_BY,
	FLATTEN_COMPAT_ADVANCE_BY_ADVANCE_BY,
	FLATTEN_COMPAT_FOLD_FOLD,
	FLATTEN_COMPAT_NEXT_BACK_NEXT_BACK_B1,
	FLATTEN_COMPAT_NEXT_BACK_NEXT_BACK_F2,
	FLATTEN_COMPAT_RFOLD_RFOLD,
	FLATTEN_COMPAT_TRY_FOLD_TRY_FOLD,
	FLATTEN_COMPAT_TRY_RFOLD_TRY_RFOLD,
	FLATTEN_COUNT_INNER,
	FLATTEN_LAST_INNER,
	FN_SHIM_NEXT,
	FN_SHIM_SIZE_HINT,
	FUSED_IMPL_ADVANCE_BY_ADVANCE_BY,
	FUSED_IMPL_FIND_FIND,
	FUSED_IMPL_NEXT_BACK_NEXT_BACK,
	FUSED_IMPL_NEXT_NEXT,
	FUSED_IMPL_NTH_BACK_NTH_BACK,
	FUSED_IMPL_NTH_NTH,
	FUSED_IMPL_RFIND_RFIND,
	FUSED_IMPL_TRY_FOLD_TRY_FOLD,
	FUSED_IMPL_TRY_RFOLD_TRY_RFOLD,
	FUSE_COUNT_SOURCE,
	FUSE_FOLD_FOLD,
	FUSE_IMPL_ADVANCE_BY_ADVANCE_BY,
	FUSE_IMPL_FIND_FIND,
	FUSE_IMPL_NEXT_BACK_NEXT_BACK,
	FUSE_IMPL_NTH_BACK_NTH_BACK,
	FUSE_IMPL_NTH_NTH,
	FUSE_IMPL_RFIND_RFIND,
	FUSE_IMPL_TRY_FOLD_TRY_FOLD,
	FUSE_IMPL_TRY_RFOLD_TRY_RFOLD,
	FUSE_IS_EMPTY_IS_EMPTY,
	FUSE_LAST_SOURCE,
	FUSE_LEN_LEN,
	FUSE_RFOLD_RFOLD,
	FUSE_SIZE_HINT_SIZE_HINT,
	INSPECT_FOLD_FOLD,
	INSPECT_IS_EMPTY_IS_EMPTY,
	INSPECT_LEN_LEN,
	INSPECT_NEXT_BACK_NEXT_BACK,
	INSPECT_NEXT_NEXT,
	INSPECT_RFOLD_RFOLD,
	INSPECT_SIZE_HINT_SIZE_HINT,
	INSPECT_TRY_FOLD_TRY_FOLD,
	INSPECT_TRY_RFOLD_TRY_RFOLD,
	ITERATOR_ADVANCE_BACK_BY_TRY_RFOLD,
	ITERATOR_ADVANCE_BY_TRY_FOLD,
	ITERATOR_COUNT_FOLD,
	ITERATOR_FIND_MAP_TRY_FOLD,
	ITERATOR_FIND_TRY_FOLD,
	ITERATOR_FOLD_NEXT,
	ITERATOR_IS_EMPTY_LEN,
	ITERATOR_LAST_FOLD,
	ITERATOR_LEN_SIZE_HINT,
	ITERATOR_NTH_ADVANCE_BY,
	ITERATOR_NTH_BACK_ADVANCE_BACK_BY,
	ITERATOR_NTH_BACK_NEXT_BACK,
	ITERATOR_NTH_NEXT,
	ITERATOR_RFIND_TRY_RFOLD,
	ITERATOR_RFOLD_NEXT_BACK,
	ITERATOR_TRY_FIND_TRY_FOLD,
	ITERATOR_TRY_FOLD_NEXT,
	ITERATOR_TRY_FOR_EACH_TRY_FOLD,
	ITERATOR_TRY_REDUCE_NEXT,
	ITERATOR_TRY_REDUCE_TRY_FOLD,
	ITERATOR_TRY_RFOLD_NEXT_BACK,
	MAP_CLOSURE_CALL,
	MAP_FOLD_CLOSURE_CALL,
	MAP_FOLD_FOLD,
	MAP_ITEM_CLOSURE_CALL,
	MAP_TRY_FOLD_CLOSURE_CALL,
	MAP_IS_EMPTY_IS_EMPTY,
	MAP_LEN_LEN,
	MAP_NEXT_BACK_NEXT_BACK,
	MAP_NEXT_NEXT,
	MAP_RFOLD_RFOLD,
	MAP_SIZE_HINT_SIZE_HINT,
	MAP_TRY_FOLD_TRY_FOLD,
	MAP_TRY_RFOLD_TRY_RFOLD,
	MAP_WHILE_NEXT_NEXT,
	MAP_WHILE_SIZE_HINT_SIZE_HINT,
	MAP_WHILE_TRY_FOLD_TRY_FOLD,
	MUT_REF_ADVANCE_BACK_BY_ADVANCE_BACK_BY,
	MUT_REF_ADVANCE_BY_ADVANCE_BY,
	MUT_REF_IS_EMPTY_IS_EMPTY,
	MUT_REF_LEN_LEN,
	MUT_REF_NEXT_BACK_NEXT_BACK,
	MUT_REF_NEXT_NEXT,
	MUT_REF_NTH_BACK_NTH_BACK,
	MUT_REF_NTH_NTH,
	MUT_REF_SIZE_HINT_SIZE_HINT,
	MUT_REF_TRY_FOLD_TRY_FOLD,
	MUT_REF_TRY_RFOLD_TRY_RFOLD,
	PEEKABLE_COUNT_PEEKED,
	PEEKABLE_COUNT_SOURCE,
	PEEKABLE_FOLD_FOLD,
	PEEKABLE_LAST_SOURCE,
	PEEKABLE_NEXT_BACK_NEXT_BACK_ITER1,
	PEEKABLE_NEXT_BACK_NEXT_BACK_ITER2,
	PEEKABLE_NEXT_IF_EQ,
	PEEKABLE_NEXT_NEXT,
	PEEKABLE_NTH_NTH_ITER1,
	PEEKABLE_NTH_NTH_ITER2,
	PEEKABLE_PEEK_MUT_NEXT,
	PEEKABLE_PEEK_NEXT,
	PEEKABLE_RFOLD_RFOLD_ITER1,
	PEEKABLE_RFOLD_RFOLD_ITER2,
	PEEKABLE_SIZE_HINT_SIZE_HINT,
	PEEKABLE_TRY_FOLD_TRY_FOLD,
	PEEKABLE_TRY_RFOLD_TRY_RFOLD_ITER1,
	PEEKABLE_TRY_RFOLD_TRY_RFOLD_ITER2,
	REPEAT_NEXT_CLONE,
	REPEAT_NNEXT_CLONE,
	REV_ADVANCE_BACK_BY_ADVANCE_BY,
	REV_ADVANCE_BY_ADVANCE_BACK_BY,
	REV_FIND_RFIND,
	REV_FOLD_RFOLD,
	REV_IS_EMPTY_IS_EMPTY,
	REV_LEN_LEN,
	REV_NEXT_BACK_NEXT,
	REV_NEXT_NEXT_BACK,
	REV_NTH_BACK_NTH,
	REV_NTH_NTH_BACK,
	REV_RFIND_FIND,
	REV_RFOLD_FOLD,
	REV_SIZE_HINT_SIZE_HINT,
	REV_TRY_FOLD_TRY_RFOLD,
	REV_TRY_RFOLD_TRY_FOLD,
	SCAN_NEXT_NEXT,
	SCAN_SIZE_HINT_SIZE_HINT,
	SCAN_TRY_FOLD_TRY_FOLD,
	SKIP_ADVANCE_BACK_BY_ADVANCE_BACK_BY,
	SKIP_ADVANCE_BY_ADVANCE_BY_ITER1,
	SKIP_ADVANCE_BY_ADVANCE_BY_ITER2,
	SKIP_COUNT_NTH,
	SKIP_COUNT_SOURCE,
	SKIP_FOLD_FOLD,
	SKIP_FOLD_NTH,
	SKIP_LAST_NTH,
	SKIP_LAST_SOURCE,
	SKIP_NEXT_BACK_NEXT_BACK,
	SKIP_NEXT_NEXT,
	SKIP_NEXT_NTH,
	SKIP_NTH_BACK_NTH_BACK_ITER1,
	SKIP_NTH_BACK_NTH_BACK_ITER2,
	SKIP_NTH_NTH_ITER1,
	SKIP_NTH_NTH_ITER2,
	SKIP_NTH_NTH_ITER3,
	SKIP_SIZE_HINT_SIZE_HINT,
	SKIP_TRY_FOLD_NTH,
	SKIP_TRY_FOLD_TRY_FOLD,
	SKIP_TRY_RFOLD_TRY_RFOLD,
	SKIP_WHILE_FOLD_FOLD,
	SKIP_WHILE_NEXT_FIND,
	SKIP_WHILE_SIZE_HINT_SIZE_HINT,
	SKIP_WHILE_TRY_FOLD_TRY_FOLD,
	STEP_BY_BACK_IMPL_NEXT_BACK_NTH_BACK,
	STEP_BY_BACK_IMPL_NTH_BACK_NTH_BACK,
	STEP_BY_BACK_IMPL_RFOLD_NTH_BACK,
	STEP_BY_BACK_IMPL_TRY_RFOLD_NTH_BACK,
	STEP_BY_IMPL_FOLD_NEXT,
	STEP_BY_IMPL_FOLD_NTH,
	STEP_BY_IMPL_NEXT_NTH,
	STEP_BY_IMPL_NTH_NEXT,
	STEP_BY_IMPL_NTH_NTH_ITER1,
	STEP_BY_IMPL_NTH_NTH_ITER2,
	STEP_BY_IMPL_NTH_NTH_ITER3,
	STEP_BY_IMPL_SIZE_HINT_SIZE_HINT,
	STEP_BY_IMPL_TRY_FOLD_NEXT,
	STEP_BY_IMPL_TRY_FOLD_NTH,
	STEP_BY_NEXT_BACK_INDEX_LEN,
	TAKE_ADVANCE_BACK_BY_ADVANCE_BACK_BY,
	TAKE_ADVANCE_BACK_BY_LEN,
	TAKE_ADVANCE_BY_ADVANCE_BY,
	TAKE_COUNT_ADVANCE_BY,
	TAKE_FOR_EACH_TRY_FOLD,
	TAKE_NEXT_BACK_LEN,
	TAKE_NEXT_BACK_NTH_BACK,
	TAKE_NEXT_NEXT,
	TAKE_NTH_BACK_LEN,
	TAKE_NTH_BACK_NTH_BACK_ITER1,
	TAKE_NTH_BACK_NTH_BACK_ITER2,
	TAKE_NTH_NTH_ITER1,
	TAKE_NTH_NTH_ITER2,
	TAKE_RFOLD_LEN,
	TAKE_RFOLD_NTH_BACK,
	TAKE_RFOLD_RFOLD,
	TAKE_SIZE_HINT_SIZE_HINT,
	TAKE_TRY_FOLD_TRY_FOLD,
	TAKE_TRY_RFOLD_LEN,
	TAKE_TRY_RFOLD_NTH_BACK,
	TAKE_TRY_RFOLD_TRY_RFOLD,
	TAKE_WHILE_NEXT_NEXT,
	TAKE_WHILE_SIZE_HINT_SIZE_HINT,
	TAKE_WHILE_TRY_FOLD_TRY_FOLD,
	ZIP_GET_UNCHECKED_LEN,
	ZIP_GET_UNCHECKED_NEXT,
	ZIP_GET_UNCHECKED_NEXT_BACK,
	ZIP_IMPL_SIZE_HINT_SIZE_HINT_A1,
	ZIP_IMPL_SIZE_HINT_SIZE_HINT_B2,
	ZIP_NEXT_BACK_MISMATCH,
	ARRAY_FOLD_CALLED,
	ARRAY_RFOLD_CALLED,
	CHAIN_FOLD_FIRST_CALLED,
	CHAIN_RFOLD_FIRST_CALLED,
	COPIED_FOLD_CALLED,
	COPIED_RFOLD_CALLED,
	FILTER_COUNT_CALLED,
	FILTER_FOLD_CALLED,
	FILTER_MAP_FOLD_CALLED,
	FILTER_MAP_NEXT_BACK_CALLED,
	FILTER_MAP_NEXT_CALLED,
	FILTER_MAP_RFOLD_CALLED,
	FILTER_MAP_TRY_FOLD_CALLED,
	FILTER_MAP_TRY_RFOLD_CALLED,
	FILTER_NEXT_BACK_CALLED,
	FILTER_NEXT_CALLED,
	FILTER_RFOLD_CALLED,
	FILTER_TRY_FOLD_CALLED,
	FILTER_TRY_RFOLD_CALLED,
	FROM_FN_NEXT_CALLED,
	INSPECT_FOLD_CALLED,
	INSPECT_NEXT_BACK_CALLED,
	INSPECT_NEXT_CALLED,
	INSPECT_RFOLD_CALLED,
	INSPECT_TRY_FOLD_CALLED,
	INSPECT_TRY_RFOLD_CALLED,
	MAP_WHILE_NEXT_CALLED,
	MAP_WHILE_TRY_FOLD_CALLED,
	SCAN_NEXT_CALLED,
	SCAN_TRY_FOLD_CALLED,
	SKIP_WHILE_NEXT_CALLED,
	SUCCESSORS_NEXT_CALLED,
	TAKE_WHILE_NEXT_CALLED,
	TAKE_WHILE_TRY_FOLD_CALLED,
} from "../lang/std-locations.ts";
import type { Clone, PartialEq } from "../lang/traits.ts";
import type { Option } from "../option/option.ts";
import { some, unwrapSome } from "../option/option.ts";
import type { Result } from "../result/result.ts";
import type { Ref } from "../lang/ref.ts";
import { cell, deref, held, ref } from "../lang/ref.ts";
import { panic } from "../lang/panic.ts";
import { from } from "./sources.ts";
import { drop as dropClosure } from "../lang/closure.ts";
import { at, calledAt, trackedOf, type Tracked } from "../lang/tracked.ts";

export interface DoubleEndedIter<T> {
  nextBack(): Option<T>;
}

/** What a sum adds with, from what. */
export interface SumOps<T> {
  readonly sumIdentity: T;
  add(left: T, right: T, at?: Location): T;
  /** Where the sum overflows, for a type whose sum can. */
  sumAt?(): Location;
}

/** What a product multiplies with, from what. */
export interface ProductOps<T> {
  readonly productIdentity: T;
  mul(left: T, right: T, at?: Location): T;
  /** Where the product overflows, for a type whose product can. */
  productAt?(): Location;
}

/** The record of an iterator of the program's; `P` is how the program holds a `usize`. */
export interface IteratorRecord<I, T, P extends number | bigint = number> {
  /** `at` is where the standard library calls it, which one that tracks its caller reports, as is each `at` below. */
  next(iterator: I, at?: Location): Option<T>;
  /** An iterator that overrides `size_hint` hands its own. */
  readonly sizeHint?: ((iterator: I, at?: Location) => [P, Option<P>]) | undefined;
  /** A double-ended iterator hands its `next_back`. */
  readonly nextBack?: ((iterator: I, at?: Location) => Option<T>) | undefined;
  /** An exact-size iterator that overrides `len` hands its own. */
  readonly len?: ((iterator: I, at?: Location) => P) | undefined;
  /** One that overrides `is_empty` hands its own. */
  readonly isEmpty?: ((iterator: I, at?: Location) => boolean) | undefined;
  /** An iterator whose impl writes its own `count`, `last` or `nth` hands it. */
  readonly count?: ((iterator: I, at?: Location) => P) | undefined;
  readonly last?: ((iterator: I, at?: Location) => Option<T>) | undefined;
  readonly nth?: ((iterator: I, index: P, at?: Location) => Option<T>) | undefined;
  /**
   * An iterator whose impl writes its own `fold`, which Rust's other defaults run through, hands
   * it; a call from the program hands the codecs the impl needs of what its type parameters
   * build, and one of the runtime's own hands none. `at` is where the standard library calls it,
   * which one that tracks its caller reports, as is each `at` below.
   */
  fold?<A>(iterator: I, initial: A, folder: (accumulated: A, value: T) => A, codecs?: FoldCodecs, at?: Location): A;
  /** A double-ended iterator whose impl writes its own `rfold`, which Rust's `rev` folds run through, hands it. */
  rfold?<A>(iterator: I, initial: A, folder: (accumulated: A, value: T) => A, at?: Location): A;
  /** One whose impl writes its own `try_rfold`, which Rust's short-circuiting folds from the back use. */
  readonly tryRfold?: (<A, B>(
    iterator: I,
    initial: A,
    folder: (accumulated: A, value: T) => ControlFlow<B, A>,
    at?: Location,
  ) => ControlFlow<B, A>) | undefined;
  /** An iterator whose impl writes its own `try_fold`, which Rust's short-circuiting defaults use. */
  readonly tryFold?: (<A, B>(
    iterator: I,
    initial: A,
    folder: (accumulated: A, value: T) => ControlFlow<B, A>,
    codecs?: FoldCodecs,
    at?: Location,
  ) => ControlFlow<B, A>) | undefined;
  /** One whose impl writes its own `try_for_each`, which Rust calls wherever the call is made. */
  readonly tryForEach?: (<B>(
    iterator: I,
    visitor: (value: T) => ControlFlow<B, undefined>,
  ) => ControlFlow<B, undefined>) | undefined;
  /** One whose impl writes its own `try_find`, the same. */
  readonly tryFind?: (<B>(
    iterator: I,
    predicate: (value: T) => ControlFlow<B, boolean>,
  ) => ControlFlow<B, Option<T>>) | undefined;
  /** One whose impl writes its own `try_reduce`, the same. */
  readonly tryReduce?: (<B>(
    iterator: I,
    reducer: (accumulated: T, value: T) => ControlFlow<B, T>,
  ) => ControlFlow<B, Option<T>>) | undefined;
  /**
   * An iterator whose impl writes its own of a provided consumer hands it, which Rust calls in
   * place of the default wherever the call is made, generic code's among them.
   */
  all?(iterator: I, predicate: (value: T) => boolean, at?: Location): boolean;
  any?(iterator: I, predicate: (value: T) => boolean, at?: Location): boolean;
  find?(iterator: I, predicate: (value: T) => boolean, at?: Location): Option<T>;
  rfind?(iterator: I, predicate: (value: T) => boolean, at?: Location): Option<T>;
  position?(iterator: I, predicate: (value: T) => boolean): Option<P>;
  rposition?(iterator: I, predicate: (value: T) => boolean): Option<P>;
  forEach?(iterator: I, visitor: (value: T) => void, at?: Location): undefined;
  reduce?(iterator: I, reducer: (accumulator: T, value: T) => T, at?: Location): Option<T>;
  maxBy?(iterator: I, compare: (left: T, right: T) => Ordering): Option<T>;
  minBy?(iterator: I, compare: (left: T, right: T) => Ordering): Option<T>;
  nthBack?(iterator: I, index: P, at?: Location): Option<T>;
  /**
   * An iterator whose impl writes its own `advance_by` or `advance_back_by` hands it, which `nth`
   * and `nth_back` step past what they skip by: how many of `count` it could not step past, where
   * it could not step past them all.
   */
  advanceBy?(iterator: I, count: P, at?: Location): Result<undefined, P>;
  advanceBackBy?(iterator: I, count: P, at?: Location): Result<undefined, P>;
  findMap?<U>(iterator: I, mapper: (value: T) => Option<U>, at?: Location): Option<U>;
  /** The glue of its items, where they have some, which generic code drops them with. */
  readonly Item_drop?: ((value: T) => void) | undefined;
}

/** The codecs a call of `fold` or `try_fold` hands an impl's own, in the order it needs them. */
export type FoldCodecs = readonly unknown[];

/** A function whose parameters are checked both ways, as one called across a trait object's erased boundary is. */
type ErasedCall<Args extends unknown[], Output> = {
  call(...args: Args): Output;
}["call"];

type ErasedFold<T> = {
  call<A>(iterator: unknown, initial: A, folder: (accumulated: A, value: T) => A, codecs?: FoldCodecs, at?: Location): A;
}["call"];

type ErasedRfold<T> = {
  call<A>(iterator: unknown, initial: A, folder: (accumulated: A, value: T) => A, at?: Location): A;
}["call"];

type ErasedTryRfold<T> = {
  call<A, B>(
    iterator: unknown,
    initial: A,
    folder: (accumulated: A, value: T) => ControlFlow<B, A>,
    at?: Location,
  ): ControlFlow<B, A>;
}["call"];

type ErasedTryForEach<T> = {
  call<B>(iterator: unknown, visitor: (value: T) => ControlFlow<B, undefined>): ControlFlow<B, undefined>;
}["call"];

type ErasedTryFind<T> = {
  call<B>(iterator: unknown, predicate: (value: T) => ControlFlow<B, boolean>): ControlFlow<B, Option<T>>;
}["call"];

type ErasedTryReduce<T> = {
  call<B>(iterator: unknown, reducer: (accumulated: T, value: T) => ControlFlow<B, T>): ControlFlow<B, Option<T>>;
}["call"];

type ErasedTryFold<T> = {
  call<A, B>(
    iterator: unknown,
    initial: A,
    folder: (accumulated: A, value: T) => ControlFlow<B, A>,
    codecs?: FoldCodecs,
    at?: Location,
  ): ControlFlow<B, A>;
}["call"];

export interface ErasedIteratorRecord<T, P extends number | bigint = number> {
  next(iterator: unknown, at?: Location): Option<T>;
  readonly sizeHint?: ErasedCall<[unknown, Location?], [P, Option<P>]> | undefined;
  readonly nextBack?: ErasedCall<[unknown, Location?], Option<T>> | undefined;
  readonly len?: ErasedCall<[unknown, Location?], P> | undefined;
  readonly isEmpty?: ErasedCall<[unknown, Location?], boolean> | undefined;
  readonly count?: ErasedCall<[unknown, Location?], P> | undefined;
  readonly last?: ErasedCall<[unknown, Location?], Option<T>> | undefined;
  readonly nth?: ErasedCall<[unknown, P, Location?], Option<T>> | undefined;
  readonly fold?: ErasedFold<T> | undefined;
  readonly rfold?: ErasedRfold<T> | undefined;
  readonly tryFold?: ErasedTryFold<T> | undefined;
  readonly tryForEach?: ErasedTryForEach<T> | undefined;
  readonly tryFind?: ErasedTryFind<T> | undefined;
  readonly tryReduce?: ErasedTryReduce<T> | undefined;
  readonly tryRfold?: ErasedTryRfold<T> | undefined;
  readonly any?: ErasedCall<[unknown, (value: T) => boolean, Location?], boolean> | undefined;
  readonly all?: ErasedCall<[unknown, (value: T) => boolean, Location?], boolean> | undefined;
  readonly find?: ErasedCall<[unknown, (value: T) => boolean, Location?], Option<T>> | undefined;
  readonly rfind?: ErasedCall<[unknown, (value: T) => boolean, Location?], Option<T>> | undefined;
  readonly position?: ErasedCall<[unknown, (value: T) => boolean], Option<P>> | undefined;
  readonly rposition?: ErasedCall<[unknown, (value: T) => boolean], Option<P>> | undefined;
  readonly forEach?: ErasedCall<[unknown, (value: T) => void, Location?], undefined> | undefined;
  readonly reduce?: ErasedCall<[unknown, (accumulator: T, value: T) => T, Location?], Option<T>> | undefined;
  readonly maxBy?: ErasedCall<[unknown, (left: T, right: T) => Ordering], Option<T>> | undefined;
  readonly minBy?: ErasedCall<[unknown, (left: T, right: T) => Ordering], Option<T>> | undefined;
  readonly nthBack?: ErasedCall<[unknown, P, Location?], Option<T>> | undefined;
  readonly advanceBy?: ErasedCall<[unknown, P, Location?], Result<undefined, P>> | undefined;
  readonly advanceBackBy?: ErasedCall<[unknown, P, Location?], Result<undefined, P>> | undefined;
  findMap?<U>(iterator: unknown, mapper: (value: T) => Option<U>): Option<U>;
  readonly Item_drop?: ((value: T) => void) | undefined;
}

/** How the runtime holds `usize::MAX`. */
export const USIZE_MAX = 2 ** 64;

/** `usize::saturating_add`. */
export function saturatingAdd(left: number, right: number): number {
  return left >= USIZE_MAX || right >= USIZE_MAX || left + right >= USIZE_MAX ? USIZE_MAX : left + right;
}

/** `usize::checked_add`. */
export function checkedAdd(left: number, right: number): Option<number> {
  if (left >= USIZE_MAX) return right === 0 ? some(left) : null;
  if (right >= USIZE_MAX) return left === 0 ? some(right) : null;
  return left + right > USIZE_MAX ? null : some(left + right);
}

/** `usize::saturating_sub`. */
export function saturatingSub(left: number, right: number): number {
  return left > right ? left - right : 0;
}

export type ControlFlow<B, C> =
  | { readonly tag: "Break"; readonly "0": B }
  | { readonly tag: "Continue"; readonly "0": C };

/** What a `try_fold` goes on with. */
export function proceed<B, C>(value: C): ControlFlow<B, C> {
  return { tag: "Continue", "0": value };
}

/** What stops a `try_fold`. */
export function stop<B, C>(value: B): ControlFlow<B, C> {
  return { tag: "Break", "0": value };
}

/**
 * `Try::branch` of a fold's flow: the `ControlFlow` of what it goes on with or what stops it,
 * held as a `Result` is, `Continue` first.
 */
export function branched<B, C>(flow: ControlFlow<B, C>): Result<C, B> {
  return flow.tag === "Continue" ? { ok: true, value: flow[0] } : { ok: false, error: flow[0] };
}

/** What a fold that cannot stop ends with. */
export function folded<A>(flow: ControlFlow<never, A>): A {
  return flow[0];
}

/**
 * `impl_fold_via_try_fold!`: the `fold` of `iterator`, which runs its `try_fold` and drops what is
 * left of it, as the `fold` that takes it by value does, on an unwind too.
 */
function foldedThroughTryFold<T, A>(iterator: Iter<T>, initial: A, folder: (accumulated: A, value: T) => A): A {
  const accumulated = owning(iterator, () =>
    folded(iterator.tryFold<A, never>(initial, (held, value) => proceed(folder(held, value)))));
  iterator.drop();
  return accumulated;
}

/**
 * How the standard library may read an iterator by position, as `TrustedRandomAccess` lets it,
 * which changes which of its items are read: not at all, only where it is not coerced
 * (`TrustedRandomAccessNoCoerce`), or wherever.
 */
export type Access = "sequential" | "positional" | "coercible";

const ACCESS_RANK: Readonly<Record<Access, number>> = { sequential: 0, positional: 1, coercible: 2 };

/** Whether `access` lets the standard library read by position at least as `wanted` does. */
export function reads(access: Access, wanted: Access): boolean {
  return ACCESS_RANK[access] >= ACCESS_RANK[wanted];
}

/** The lesser of two ways of reading by position. */
function lesser(left: Access, right: Access): Access {
  return ACCESS_RANK[left] <= ACCESS_RANK[right] ? left : right;
}

/**
 * How many items each item a flattening flattens holds, as Rust's `FlattenCompat` tells from its
 * type: any number; as many as an array's length (`ConstSizeIntoIterator`); or at most one
 * (`OneShot`: an option or a result, or an array of no item or one), which it reads without
 * holding the inner iterator.
 */
export type Holds =
  | { readonly kind: "many" }
  | { readonly kind: "fixed"; readonly size: number }
  | { readonly kind: "atMostOne"; readonly size?: number };

export function isPresent<T>(value: Option<T>): boolean {
  return value !== null;
}

export function isDoubleEnded<T>(
  iterator: Iter<T>,
): iterator is Iter<T> & DoubleEndedIter<T> {
  return iterator.nextBack !== Iter.prototype.nextBack;
}

/** `site` placed, where it is one of the library's, as it is called. */
function placed(site: StdSite | Location | undefined): Location | undefined {
  return site instanceof StdSite ? stdAt(site) : site;
}

export function pullBack<T>(iterator: Iter<T>, site?: StdSite | Location): Option<T> {
  if (!isDoubleEnded(iterator)) {
    throw new TypeError("nextBack requires a DoubleEndedIter");
  }
  return iterator.nextBack(site);
}

/**
 * Calls `call` with `value`, which the caller holds and lends it: a panic that ends the call
 * drops the value before it goes on, as Rust drops the local that held it.
 */
export function lend<T, R>(value: T, drop: (value: T) => void, call: (value: T) => R): R {
  try {
    return call(value);
  } catch (error) {
    unwinding(error, () => drop(value));
    throw error;
  }
}

/**
 * A vector's `IntoIter` whose buffer an in-place `collect` reuses: the buffer, and the drop of
 * the elements it still holds, which Rust's `forget_allocation_drop_remaining` is.
 */
export interface InPlaceSource {
  readonly buffer: Buffer;
  /** The elements of the buffer as its vector gave them up, which lie where they did. */
  readonly origin: unknown;
  dropRemaining(): undefined;
}

/**
 * Calls `call` in a method that took `self` by value: a panic that ends the call drops `held`,
 * then what `self` still holds, before it goes on, as Rust unwinds the method's frame.
 */
export function owning<T, R>(self: Iter<T>, call: () => R, held?: () => void): R {
  try {
    return call();
  } catch (error) {
    unwinding(error, () => {
      held?.();
      self.drop();
    });
    throw error;
  }
}


/**
 * Drops `source`, then `closure`, as an adapter's fields drop in the order Rust declares them: a panic of the first
 * still drops the second. A closure that owns nothing has nothing to drop, and one already dropped is not again.
 */
function droppedWith(source: { drop(): undefined }, closure: unknown): undefined {
  return withCleanup(() => source.drop(), () => dropClosure(closure));
}

/**
 * An iterator of the standard library's: each adapter and source is a subclass, which overrides
 * the methods of `Iterator` its Rust type overrides, as it does; every other method is Rust's
 * default. A method that takes the iterator by value (`count`, `last`, `fold`) drops what it
 * still holds once it is done, and as a panic unwinds out of it.
 */
export abstract class Iter<T> implements Iterable<T> {
  /** The program's value the iterator steps, which its `Debug` writes: the iterator itself, or what a record steps. */
  get programIterator(): unknown {
    return this;
  }
  /**
   * `next`. `_site` is where the standard library calls it, which only an impl's own that tracks
   * its caller reports: the site itself, as a call is made of each item, placed only where an
   * impl's own is called, or a location already placed, which a call through an object hands on.
   */
  abstract next(_site?: StdSite | Location): Option<T>;

  /** Drops an item this iterator yielded that nothing took. */
  discard(_value: T): undefined {
    return undefined;
  }

  /**
   * Drops the iterator. One that owns the values it has not yielded drops them; no closure of
   * it runs. One that borrows or computes its items has nothing to drop.
   */
  drop(): undefined {
    return undefined;
  }

  /** Drops an item it took that nothing else will, with the glue a caller hands or its own. */
  release(value: T, dropItem?: (value: T) => void): undefined {
    if (dropItem === undefined) return this.discard(value);
    dropItem(value);
    return undefined;
  }

  nextBack(_site?: StdSite | Location): Option<T> {
    throw new TypeError("nextBack requires a DoubleEndedIter");
  }

  /** `size_hint`; `_at` is where the standard library calls it, which only an impl's own reports. */
  sizeHint(_at?: Location): [number, Option<number>] {
    return [0, null];
  }

  /** `ExactSizeIterator::len`: the hint, which must be exact. `_at` is as `sizeHint`'s. */
  len(_at?: Location): number {
    const [lower, upper] = this.sizeHint(stdAt(ITERATOR_LEN_SIZE_HINT));
    if (!isPresent(upper) || unwrapSome(upper) !== lower) {
      const left = isPresent(upper) ? `Some(${unwrapSome(upper)})` : "None";
      panic(`assertion \`left == right\` failed\n  left: ${left}\n right: Some(${lower})`, FORMATTED, "report", stdAt(EXACT_SIZE_ITERATOR_LEN));
    }
    return lower;
  }

  /** `ExactSizeIterator::is_empty`: whether its `len` is none. `_at` is as `sizeHint`'s. */
  isEmpty(_at?: Location): boolean {
    return this.len(stdAt(ITERATOR_IS_EMPTY_LEN)) === 0;
  }

  /**
   * The vector's `IntoIter` it is or adapts, through adapters that are `InPlaceIterable`, whose
   * buffer a `collect` of it into a vector may reuse as Rust's does.
   */
  get inPlace(): InPlaceSource | undefined {
    return undefined;
  }

  /** Whether it is `TrustedLen`: its hint is exact, or says it holds more than a `usize` counts. */
  get trustedLen(): boolean {
    return false;
  }

  /** How the standard library may read it by position. */
  get access(): Access {
    return "sequential";
  }

  /** `MAY_HAVE_SIDE_EFFECT`: whether reading an item by position runs code of the program's. */
  get sideEffects(): boolean {
    return true;
  }

  /** `__iterator_get_unchecked`: the item at `index` from its front, which leaves it where it is. */
  itemAt(_index: number): T {
    throw new TypeError("itemAt requires an iterator read by position");
  }

  /**
   * `advance_by`: what is left of `count` once it has stepped past as many as it holds, each
   * dropped. `_at` is where the standard library calls it, which an impl's own that tracks its
   * caller reports.
   */
  advanceBy(count: number, dropItem?: (value: T) => void, _at?: Location): number {
    // Rust's steps past them by `try_fold`, which an impl's own answers.
    if (count === 0) return 0;
    const flow = this.tryFold<number, undefined>(count, (left, value) => {
      this.release(value, dropItem);
      return left === 1 ? stop(undefined) : proceed(left - 1);
    }, undefined, stdAt(ITERATOR_ADVANCE_BY_TRY_FOLD));
    return flow.tag === "Break" ? 0 : flow[0];
  }

  advanceBackBy(count: number, dropItem?: (value: T) => void, _at?: Location): number {
    // Rust's steps back past them by `try_rfold`, which an impl's own answers.
    if (count === 0) return 0;
    const flow = this.tryRfold<number, undefined>(count, (left, value) => {
      this.release(value, dropItem);
      return left === 1 ? stop(undefined) : proceed(left - 1);
    }, stdAt(ITERATOR_ADVANCE_BACK_BY_TRY_RFOLD));
    return flow.tag === "Break" ? 0 : flow[0];
  }

  /** The item `index` places on, each one before it dropped with `dropItem` or as the source would. */
  nth(index: number, dropItem?: (value: T) => void, _at?: Location): Option<T> {
    return this.advanceBy(index, dropItem, stdAt(ITERATOR_NTH_ADVANCE_BY)) === 0 ? this.next(ITERATOR_NTH_NEXT) : null;
  }

  /** As `nth`, from the back. */
  nthBack(index: number, dropItem?: (value: T) => void, _at?: Location): Option<T> {
    return this.advanceBackBy(index, dropItem, stdAt(ITERATOR_NTH_BACK_ADVANCE_BACK_BY)) === 0
      ? pullBack(this, ITERATOR_NTH_BACK_NEXT_BACK)
      : null;
  }

  /** `count`; `at` is where it is called, which an infinite iterator panics at. */
  /** The impl's own of a provided consumer, where the iterator is the program's and has one. */
  ownAll(_predicate: (value: T) => boolean, _at?: Location): boolean | undefined {
    return undefined;
  }
  ownAny(_predicate: (value: T) => boolean, _at?: Location): boolean | undefined {
    return undefined;
  }
  ownFind(_predicate: (value: T) => boolean, _at?: Location): Option<T> | undefined {
    return undefined;
  }
  ownRfind(_predicate: (value: T) => boolean, _at?: Location): Option<T> | undefined {
    return undefined;
  }
  ownPosition(_predicate: (value: T) => boolean): Option<number> | undefined {
    return undefined;
  }
  ownRposition(_predicate: (value: T) => boolean): Option<number> | undefined {
    return undefined;
  }
  /** Whether the impl's own `for_each` ran, which gives nothing to tell from no such method. */
  ownForEach(_visitor: (value: T) => void, _at?: Location): boolean {
    return false;
  }
  ownReduce(_reducer: (accumulator: T, value: T) => T, _at?: Location): Option<T> | undefined {
    return undefined;
  }
  ownMaxBy(_compare: (left: T, right: T) => Ordering): Option<T> | undefined {
    return undefined;
  }
  ownMinBy(_compare: (left: T, right: T) => Ordering): Option<T> | undefined {
    return undefined;
  }
  ownNthBack(_index: number, _at?: Location): Option<T> | undefined {
    return undefined;
  }
  ownFindMap<U>(_mapper: (value: T) => Option<U>, _at?: Location): Option<U> | undefined {
    return undefined;
  }
  count(dropItem?: (value: T) => void, _at?: Location): number {
    return this.fold(0, (counted, value) => {
      this.release(value, dropItem);
      return counted + 1;
    }, undefined, stdAt(ITERATOR_COUNT_FOLD));
  }

  /** `last`; `at` is where it is called, which an infinite iterator panics at. */
  last(dropItem?: (value: T) => void, _at?: Location): Option<T> {
    let held = false;
    return this.fold<Option<T>>(null, (previous, value) => {
      if (held) this.release(unwrapSome(previous), dropItem);
      held = true;
      return some(value);
    }, undefined, stdAt(ITERATOR_LAST_FOLD));
  }

  /**
   * Rust's `fold` over `next`; the codecs a call hands, and where the standard library calls it,
   * are an impl's own `fold`'s alone.
   */
  fold<A>(initial: A, folder: (accumulated: A, value: T) => A, _codecs?: FoldCodecs, _at?: Location): A {
    let accumulated = initial;
    while (true) {
      const value = owning(this, () => this.next(ITERATOR_FOLD_NEXT));
      if (!isPresent(value)) {
        this.drop();
        return accumulated;
      }
      const item = unwrapSome(value);
      accumulated = owning(this, () => folder(accumulated, item));
    }
  }

  rfold<A>(initial: A, folder: (accumulated: A, value: T) => A, _at?: Location): A {
    let accumulated = initial;
    while (true) {
      const value = owning(this, () => pullBack(this, ITERATOR_RFOLD_NEXT_BACK));
      if (!isPresent(value)) {
        this.drop();
        return accumulated;
      }
      const item = unwrapSome(value);
      accumulated = owning(this, () => folder(accumulated, item));
    }
  }

  /** Rust's default `try_for_each`: `try_fold` of nothing, which an impl's own `try_fold` answers. */
  tryForEach<B>(visitor: (value: T) => ControlFlow<B, undefined>): ControlFlow<B, undefined> {
    return this.tryFold<undefined, B>(undefined, (_unit, value) => visitor(value), undefined, stdAt(ITERATOR_TRY_FOR_EACH_TRY_FOLD));
  }

  /**
   * Rust's default `try_find`: the first item the predicate's flow goes on with `true` for, each
   * other dropped, and the one it judges as it panics or stops.
   */
  tryFind<B>(predicate: (value: T) => ControlFlow<B, boolean>, dropItem?: (value: T) => void): ControlFlow<B, Option<T>> {
    const flow = this.tryFold<undefined, ControlFlow<B, T>>(undefined, (_unit, value) => {
      const judged = lend(value, (held) => this.release(held, dropItem), predicate);
      if (judged.tag === "Continue" && judged[0]) return stop(proceed(value));
      this.release(value, dropItem);
      return judged.tag === "Continue" ? proceed(undefined) : stop(stop(judged[0]));
    }, undefined, stdAt(ITERATOR_TRY_FIND_TRY_FOLD));
    if (flow.tag === "Continue") return proceed(null);
    const found = flow[0];
    return found.tag === "Continue" ? proceed(some(found[0])) : stop(found[0]);
  }

  /** Rust's default `try_reduce`: `next`, then `try_fold` of the rest from it. */
  tryReduce<B>(reducer: (accumulated: T, value: T) => ControlFlow<B, T>): ControlFlow<B, Option<T>> {
    const first = this.next(ITERATOR_TRY_REDUCE_NEXT);
    if (!isPresent(first)) return proceed(null);
    const flow = this.tryFold<T, B>(unwrapSome(first), reducer, undefined, stdAt(ITERATOR_TRY_REDUCE_TRY_FOLD));
    return flow.tag === "Continue" ? proceed(some(flow[0])) : stop(flow[0]);
  }

  tryFold<A, B>(
    initial: A,
    folder: (accumulated: A, value: T) => ControlFlow<B, A>,
    _codecs?: FoldCodecs,
    _at?: Location,
  ): ControlFlow<B, A> {
    let accumulated = initial;
    while (true) {
      const value = this.next(ITERATOR_TRY_FOLD_NEXT);
      if (!isPresent(value)) return proceed(accumulated);
      const flow = folder(accumulated, unwrapSome(value));
      if (flow.tag === "Break") return flow;
      accumulated = flow[0];
    }
  }

  tryRfold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>, _at?: Location): ControlFlow<B, A> {
    let accumulated = initial;
    while (true) {
      const value = pullBack(this, ITERATOR_TRY_RFOLD_NEXT_BACK);
      if (!isPresent(value)) return proceed(accumulated);
      const flow = folder(accumulated, unwrapSome(value));
      if (flow.tag === "Break") return flow;
      accumulated = flow[0];
    }
  }

  [Symbol.iterator](): Iterator<T> {
    return {
      next: (): IteratorResult<T> => {
        const value = this.next();
        return isPresent(value)
          ? { done: false, value: unwrapSome(value) }
          : { done: true, value: undefined };
      },
    };
  }

  peek(): Option<T> {
    throw new TypeError("peek requires a Peekable");
  }
}

/**
 * The elements of an array, a vector or a slice, from both ends. How the standard library may
 * read it by position is its Rust type's: a slice's iterator wherever, a vector's or an array's
 * where its elements are `Copy`, any other not at all.
 */
export class ArrayIter<T> extends Iter<T> implements DoubleEndedIter<T> {
  front = 0;
  back: number;
  /** The buffer of the vector it gives up the elements of, where it is a `vec::IntoIter`. */
  buffer: Buffer | undefined = undefined;
  /** The slice it walks, or what that vector gave up, which lies where it did: where what it has left lies. */
  origin: readonly T[] | SliceMut<T> | undefined = undefined;
  /** Whether it is that vector's own `IntoIter`, not a clone of one. */
  direct = false;
  /** The buffer of the deque it gives up the elements of, which a deque collected from it keeps. */
  dequeBuffer: Buffer | undefined = undefined;
  /** Where that deque began in its buffer, which a deque collected from it keeps. */
  dequeHead = 0n;
  /**
   * Where a clone of it clones its elements, and whether it clones them, where a clone made it:
   * what the copy of a cycle in a worker's message remakes its source by.
   */
  cloned: { readonly site: Location | undefined; readonly elements: boolean } | undefined = undefined;
  readonly values: readonly { readonly value: T }[];
  constructor(
    values: readonly T[],
    /** Checked both ways, so an iterator is one of any type its items are of too. */
    readonly dropValue?: ErasedCall<[T], void>,
    readonly reading: Access = "sequential",
  ) {
    super();
    this.values = values.map((value) => ({ value }));
    this.back = values.length;
  }
  /** The elements it has not given yet, from either end: `AsRef<[T]>` of a vector's `IntoIter`. */
  asSlice(): T[] {
    return this.values.slice(this.front, this.back).map((entry) => entry.value);
  }
  next(): Option<T> {
    if (this.front >= this.back) return null;
    const entry = this.values[this.front];
    if (entry === undefined) return null;
    this.front += 1;
    return some(entry.value);
  }
  override nextBack(): Option<T> {
    if (this.front >= this.back) return null;
    this.back -= 1;
    const entry = this.values[this.back];
    return entry === undefined ? null : some(entry.value);
  }
  override sizeHint(): [number, Option<number>] {
    const remaining = this.back - this.front;
    return [remaining, some(remaining)];
  }
  override len(): number {
    return this.back - this.front;
  }
  override get trustedLen(): boolean {
    return true;
  }
  override get access(): Access {
    return this.reading;
  }
  override get inPlace(): InPlaceSource | undefined {
    const buffer = this.buffer;
    return buffer === undefined ? undefined : { buffer, origin: this.origin, dropRemaining: () => this.drop() };
  }
  /** An iterator of `values`, what this one still holds, made as this one is: a clone keeps
   * what its kind knows beside its items. */
  remade(values: readonly T[]): ArrayIter<T> {
    return new ArrayIter(values, this.dropValue, this.reading);
  }
  /** An iterator of what `each` makes of the elements it still holds, which steps as this one does. */
  mapped<U>(each: (value: T) => U): ArrayIter<U> {
    return new ArrayIter(this.asSlice().map(each), undefined, this.reading);
  }
  /** Whether it has given up any of its elements from the front. */
  get advanced(): boolean {
    return this.front !== 0;
  }
  /** The elements it still holds, which it gives up whole. */
  takeRest(): T[] {
    const rest = this.values.slice(this.front, this.back).map((entry) => entry.value);
    this.front = this.back;
    return rest;
  }
  override get sideEffects(): boolean {
    return false;
  }
  override itemAt(index: number): T {
    const entry = this.values[this.front + index];
    if (entry === undefined) throw new RangeError("an item read past an iterator's end");
    return entry.value;
  }
  /** As a slice's and a vector's: it steps past the items it skips, dropping what it owns of them. */
  /** As the base's, with the folder called where Rust's array `IntoIter` folds by `try_fold`. */
  override fold<A>(initial: A, folder: (accumulated: A, value: T) => A, codecs?: FoldCodecs, site?: Location): A {
    return super.fold(initial, at(folder, ARRAY_FOLD_CALLED), codecs, site);
  }
  override rfold<A>(initial: A, folder: (accumulated: A, value: T) => A, site?: Location): A {
    return super.rfold(initial, at(folder, ARRAY_RFOLD_CALLED), site);
  }
  override advanceBy(count: number, dropItem?: (value: T) => void): number {
    const step = Math.min(count, this.back - this.front);
    const end = this.front + step;
    while (this.front < end) {
      const entry = this.values[this.front];
      this.front += 1;
      if (entry !== undefined) this.release(entry.value, dropItem);
    }
    return count - step;
  }
  override advanceBackBy(count: number, dropItem?: (value: T) => void): number {
    const step = Math.min(count, this.back - this.front);
    const end = this.back - step;
    while (this.back > end) {
      this.back -= 1;
      const entry = this.values[this.back];
      if (entry !== undefined) this.release(entry.value, dropItem);
    }
    return count - step;
  }
  override discard(value: T): undefined {
    this.dropValue?.(value);
    return undefined;
  }
  /** Drops what is left, in order; once one panics, the rest drop as it unwinds, as a slice does. */
  override drop(): undefined {
    const dropValue = this.dropValue;
    if (dropValue === undefined) return undefined;
    while (this.front < this.back) {
      const entry = this.values[this.front];
      this.front += 1;
      if (entry === undefined) continue;
      try {
        dropValue(entry.value);
      } catch (error) {
        unwinding(error, () => this.drop());
        throw error;
      }
    }
    return undefined;
  }
}

/**
 * An iterator that, as a search's or a tree range's does in Rust, does not say how many it holds.
 * A search by a closure owns it, which it drops with what it has left.
 */
export class UncountedIter<T> extends ArrayIter<T> {
  override remade(values: readonly T[]): ArrayIter<T> {
    return new UncountedIter(values, this.dropValue);
  }
  override mapped<U>(each: (value: T) => U): ArrayIter<U> {
    return new UncountedIter(this.asSlice().map(each));
  }
  override sizeHint(): [number, Option<number>] {
    return [0, null];
  }
  override get trustedLen(): boolean {
    return false;
  }
  override get access(): Access {
    return "sequential";
  }
}

/**
 * The characters of a string, or what is read off each, with the size hint Rust's `Chars`
 * gives: from the bytes left, a character is at most four of them and at least one.
 */
export class TextIter<T> extends Iter<T> implements DoubleEndedIter<T> {
  front = 0;
  back: number;
  bytesLeft: number;
  constructor(
    readonly items: readonly T[],
    readonly widths: readonly number[],
  ) {
    super();
    this.back = items.length;
    this.bytesLeft = widths.reduce((total, width) => total + width, 0);
  }
  next(): Option<T> {
    if (this.front >= this.back) return null;
    const index = this.front;
    this.front += 1;
    return this.taken(index);
  }
  override nextBack(): Option<T> {
    if (this.front >= this.back) return null;
    this.back -= 1;
    return this.taken(this.back);
  }
  override sizeHint(): [number, Option<number>] {
    return [Math.ceil(this.bytesLeft / 4), some(this.bytesLeft)];
  }
  override len(): number {
    return this.back - this.front;
  }
  private taken(index: number): Option<T> {
    const item = this.items[index];
    const bytes = this.widths[index];
    if (item === undefined || bytes === undefined) return null;
    this.bytesLeft -= bytes;
    return some(item);
  }
}

export class SpliceIter<T> extends Iter<T> {
  nextIndex = 0;
  finished = false;
  readonly removed: readonly { readonly value: T }[];
  /**
   * `vec::Splice`: the elements it took, given up one by one, and `place`, which puts the
   * replacements in as its drop does once it has dropped those it still holds.
   */
  constructor(
    removed: T[],
    readonly place: () => undefined,
    readonly dropValue?: (value: T) => void,
  ) {
    super();
    this.removed = removed.map((value) => ({ value }));
  }
  override sizeHint(): [number, Option<number>] {
    const remaining = this.removed.length - this.nextIndex;
    return [remaining, some(remaining)];
  }
  next(): Option<T> {
    const entry = this.removed[this.nextIndex];
    if (entry === undefined) return null;
    this.nextIndex += 1;
    return some(entry.value);
  }
  override discard(value: T): undefined {
    this.dropValue?.(value);
    return undefined;
  }
  override drop(): undefined {
    if (this.finished) return undefined;
    this.finished = true;
    while (this.nextIndex < this.removed.length) {
      const entry = this.removed[this.nextIndex];
      if (entry !== undefined) this.discard(entry.value);
      this.nextIndex += 1;
    }
    return this.place();
  }
}

/**
 * A `Box` of an iterator, as Rust's `impl Iterator for Box<I>`: what it forwards to the iterator
 * it holds, `next`, `size_hint`, `nth`, `last`, `next_back` and `len`, and Rust's defaults over
 * its own `next` for the rest. It drops what it holds as the box does.
 */
export class BoxedIter<T> extends Iter<T> {
  constructor(readonly source: Iter<T>) {
    super();
  }
  next(): Option<T> {
    return this.source.next(BOX_NEXT_NEXT);
  }
  override nextBack(): Option<T> {
    return pullBack(this.source, BOX_NEXT_BACK_NEXT_BACK);
  }
  override sizeHint(): [number, Option<number>] {
    return this.source.sizeHint(stdAt(BOX_SIZE_HINT_SIZE_HINT));
  }
  override len(): number {
    return this.source.len(stdAt(BOX_LEN_LEN));
  }
  override isEmpty(): boolean {
    return this.source.isEmpty(stdAt(BOX_IS_EMPTY_IS_EMPTY));
  }
  override nth(index: number, dropItem?: (value: T) => void): Option<T> {
    return this.source.nth(index, dropItem, stdAt(BOX_NTH_NTH));
  }
  override nthBack(index: number, dropItem?: (value: T) => void): Option<T> {
    return this.source.nthBack(index, dropItem, stdAt(BOX_NTH_BACK_NTH_BACK));
  }
  override last(dropItem?: (value: T) => void): Option<T> {
    return this.source.last(dropItem, stdAt(BOX_LAST_SOURCE));
  }
  override discard(value: T): undefined {
    return this.source.discard(value);
  }
  override drop(): undefined {
    return this.source.drop();
  }
}

/**
 * An iterator behind a `&mut`, as Rust's `impl Iterator for &mut I` steps the one it borrows:
 * what consumes it does not own the iterator it advances, and a fold of it is a `try_fold` of
 * that one, which leaves it where the fold ends.
 */
export class ByRefIter<T> extends Iter<T> {
  constructor(readonly source: Iter<T>) {
    super();
  }
  next(): Option<T> {
    return this.source.next(MUT_REF_NEXT_NEXT);
  }
  override nextBack(): Option<T> {
    return pullBack(this.source, MUT_REF_NEXT_BACK_NEXT_BACK);
  }
  override sizeHint(): [number, Option<number>] {
    return this.source.sizeHint(stdAt(MUT_REF_SIZE_HINT_SIZE_HINT));
  }
  override len(): number {
    return this.source.len(stdAt(MUT_REF_LEN_LEN));
  }
  override isEmpty(): boolean {
    return this.source.isEmpty(stdAt(MUT_REF_IS_EMPTY_IS_EMPTY));
  }
  override get trustedLen(): boolean {
    return this.source.trustedLen;
  }
  override advanceBy(count: number, dropItem?: (value: T) => void): number {
    return this.source.advanceBy(count, dropItem, stdAt(MUT_REF_ADVANCE_BY_ADVANCE_BY));
  }
  override advanceBackBy(count: number, dropItem?: (value: T) => void): number {
    return this.source.advanceBackBy(count, dropItem, stdAt(MUT_REF_ADVANCE_BACK_BY_ADVANCE_BACK_BY));
  }
  override nth(index: number, dropItem?: (value: T) => void): Option<T> {
    return this.source.nth(index, dropItem, stdAt(MUT_REF_NTH_NTH));
  }
  override nthBack(index: number, dropItem?: (value: T) => void): Option<T> {
    return this.source.nthBack(index, dropItem, stdAt(MUT_REF_NTH_BACK_NTH_BACK));
  }
  override fold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    return folded(this.source.tryFold<A, never>(initial, (accumulated, value) => proceed(folder(accumulated, value)), undefined, stdAt(MUT_REF_TRY_FOLD_TRY_FOLD)));
  }
  override rfold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    return folded(this.source.tryRfold<A, never>(initial, (accumulated, value) => proceed(folder(accumulated, value)), stdAt(MUT_REF_TRY_RFOLD_TRY_RFOLD)));
  }
  override tryFold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    return this.source.tryFold(initial, folder, undefined, stdAt(MUT_REF_TRY_FOLD_TRY_FOLD));
  }
  override tryRfold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    return this.source.tryRfold(initial, folder, stdAt(MUT_REF_TRY_RFOLD_TRY_RFOLD));
  }
  override discard(value: T): undefined {
    return this.source.discard(value);
  }
  override drop(): undefined {
    return undefined;
  }
}


export class RecordIter<I, T> extends Iter<T> {
  readonly iterator: I;
  /** Whether `iterator` is a place made here of one that is no object. */
  private readonly placed: boolean;
  constructor(
    iterator: I,
    readonly record: IteratorRecord<I, T>,
    readonly dropIterator?: (iterator: I) => void,
  ) {
    super();
    this.iterator = held(iterator);
    this.placed = this.iterator !== iterator;
  }
  override get programIterator(): unknown {
    return this.value;
  }
  /** The iterator as the program holds it. */
  get value(): I {
    return this.placed ? deref(this.iterator) : this.iterator;
  }
  /** A standard iterator reached through its record is `TrustedLen` where it is; a program's is
   * not. */
  override get trustedLen(): boolean {
    return this.iterator instanceof Iter && this.iterator.trustedLen;
  }
  /** What the iterator's own `size_hint` says, or Rust's default. */
  override sizeHint(at?: Location): [number, Option<number>] {
    return this.record.sizeHint?.(this.iterator, at) ?? [0, null];
  }
  next(site?: StdSite | Location): Option<T> {
    return this.record.next(this.iterator, placed(site));
  }
  override nextBack(site?: StdSite | Location): Option<T> {
    return this.record.nextBack === undefined ? super.nextBack() : this.record.nextBack(this.iterator, placed(site));
  }
  /** The iterator's own `len`, or Rust's: the hint, which must be exact. */
  override len(at?: Location): number {
    return this.record.len === undefined ? super.len() : this.record.len(this.iterator, at);
  }
  /** The iterator's own `is_empty`, or Rust's: whether its `len` is none. */
  override isEmpty(at?: Location): boolean {
    return this.record.isEmpty === undefined ? super.isEmpty() : this.record.isEmpty(this.iterator, at);
  }
  /**
   * The iterator's own `count`, which takes it, or Rust's. One of the runtime's is its own
   * record of it, as `Repeat`'s, which panics.
   */
  override count(dropItem?: (value: T) => void, at?: Location): number {
    if (this.record.count !== undefined) return this.record.count(this.iterator, at);
    return this.iterator instanceof Iter ? this.iterator.count(dropItem, at) : super.count(dropItem);
  }
  /** The impl's own of each provided consumer it writes, from its record. */
  override ownAll(predicate: (value: T) => boolean, at?: Location): boolean | undefined {
    return this.record.all?.(this.iterator, predicate, at);
  }
  override ownAny(predicate: (value: T) => boolean, at?: Location): boolean | undefined {
    return this.record.any?.(this.iterator, predicate, at);
  }
  override ownFind(predicate: (value: T) => boolean, at?: Location): Option<T> | undefined {
    return this.record.find?.(this.iterator, predicate, at);
  }
  override ownRfind(predicate: (value: T) => boolean, at?: Location): Option<T> | undefined {
    return this.record.rfind?.(this.iterator, predicate, at);
  }
  override ownPosition(predicate: (value: T) => boolean): Option<number> | undefined {
    return this.record.position?.(this.iterator, predicate);
  }
  override ownRposition(predicate: (value: T) => boolean): Option<number> | undefined {
    return this.record.rposition?.(this.iterator, predicate);
  }
  override ownForEach(visitor: (value: T) => void, at?: Location): boolean {
    if (this.record.forEach === undefined) return false;
    this.record.forEach(this.iterator, visitor, at);
    return true;
  }
  override ownReduce(reducer: (accumulator: T, value: T) => T, at?: Location): Option<T> | undefined {
    return this.record.reduce?.(this.iterator, reducer, at);
  }
  override ownMaxBy(compare: (left: T, right: T) => Ordering): Option<T> | undefined {
    return this.record.maxBy?.(this.iterator, compare);
  }
  override ownMinBy(compare: (left: T, right: T) => Ordering): Option<T> | undefined {
    return this.record.minBy?.(this.iterator, compare);
  }
  override ownNthBack(index: number, at?: Location): Option<T> | undefined {
    return this.record.nthBack?.(this.iterator, index, at);
  }
  override ownFindMap<U>(mapper: (value: T) => Option<U>, at?: Location): Option<U> | undefined {
    return this.record.findMap?.(this.iterator, mapper, at);
  }
  /** The iterator's own `last`, which takes it, or Rust's: one of the runtime's is its own. */
  override last(dropItem?: (value: T) => void, at?: Location): Option<T> {
    if (this.record.last !== undefined) return this.record.last(this.iterator, at);
    return this.iterator instanceof Iter ? this.iterator.last(dropItem, at) : super.last(dropItem);
  }
  /** The iterator's own `fold`, which takes it, or Rust's; `codecs` are what a call of the program's hands it. */
  override fold<A>(initial: A, folder: (accumulated: A, value: T) => A, codecs?: FoldCodecs, at?: Location): A {
    return this.record.fold === undefined ? super.fold(initial, folder) : this.record.fold(this.iterator, initial, folder, codecs, at);
  }
  /** The iterator's own `rfold`, which takes it, or Rust's. */
  override rfold<A>(initial: A, folder: (accumulated: A, value: T) => A, at?: Location): A {
    return this.record.rfold === undefined ? super.rfold(initial, folder) : this.record.rfold(this.iterator, initial, folder, at);
  }
  /** The iterator's own `try_rfold`, or Rust's default. */
  override tryRfold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>, at?: Location): ControlFlow<B, A> {
    return this.record.tryRfold === undefined
      ? super.tryRfold(initial, folder)
      : this.record.tryRfold(this.iterator, initial, folder, at);
  }
  /** The iterator's own `try_for_each`, or Rust's default. */
  override tryForEach<B>(visitor: (value: T) => ControlFlow<B, undefined>): ControlFlow<B, undefined> {
    return this.record.tryForEach === undefined
      ? super.tryForEach(visitor)
      : this.record.tryForEach(this.iterator, visitor);
  }
  /** The iterator's own `try_find`, or Rust's default. */
  override tryFind<B>(predicate: (value: T) => ControlFlow<B, boolean>, dropItem?: (value: T) => void): ControlFlow<B, Option<T>> {
    return this.record.tryFind === undefined
      ? super.tryFind(predicate, dropItem)
      : this.record.tryFind(this.iterator, predicate);
  }
  /** The iterator's own `try_reduce`, or Rust's default. */
  override tryReduce<B>(reducer: (accumulated: T, value: T) => ControlFlow<B, T>): ControlFlow<B, Option<T>> {
    return this.record.tryReduce === undefined
      ? super.tryReduce(reducer)
      : this.record.tryReduce(this.iterator, reducer);
  }
  /** The iterator's own `try_fold`, or Rust's default. */
  override tryFold<A, B>(
    initial: A,
    folder: (accumulated: A, value: T) => ControlFlow<B, A>,
    codecs?: FoldCodecs,
    at?: Location,
  ): ControlFlow<B, A> {
    return this.record.tryFold === undefined
      ? super.tryFold(initial, folder)
      : this.record.tryFold(this.iterator, initial, folder, codecs, at);
  }
  /** The iterator's own `nth`, or Rust's. */
  override nth(index: number, dropItem?: (value: T) => void, at?: Location): Option<T> {
    return this.record.nth === undefined ? super.nth(index, dropItem) : this.record.nth(this.iterator, index, at);
  }
  /** The iterator's own `advance_by`, or Rust's, which Rust's `nth` steps past what it skips by. */
  override advanceBy(count: number, dropItem?: (value: T) => void, at?: Location): number {
    if (this.record.advanceBy === undefined) return super.advanceBy(count, dropItem);
    const stepped = this.record.advanceBy(this.iterator, count, at);
    return stepped.ok ? 0 : stepped.error;
  }
  /** The iterator's own `advance_back_by`, or Rust's, which Rust's `nth_back` steps by. */
  override advanceBackBy(count: number, dropItem?: (value: T) => void, at?: Location): number {
    if (this.record.advanceBackBy === undefined) return super.advanceBackBy(count, dropItem);
    const stepped = this.record.advanceBackBy(this.iterator, count, at);
    return stepped.ok ? 0 : stepped.error;
  }
  override drop(): undefined {
    this.dropIterator?.(this.value);
    return undefined;
  }
}

export class IterableIter<T> extends Iter<T> {
  constructor(
    readonly iterator: Iterator<T>,
    readonly dropValue?: (value: T) => void,
  ) {
    super();
  }
  next(): Option<T> {
    const result = this.iterator.next();
    return result.done ? null : some(result.value);
  }
  override discard(value: T): undefined {
    this.dropValue?.(value);
    return undefined;
  }
  override drop(): undefined {
    if (this.dropValue === undefined) return undefined;
    for (let result = this.iterator.next(); !result.done; result = this.iterator.next()) {
      this.dropValue(result.value);
    }
    return undefined;
  }
}

export class FromFnIter<T> extends Iter<T> {
  constructor(readonly producer: () => Option<T>) {
    super();
  }
  next(): Option<T> {
    return calledAt(this.producer, FROM_FN_NEXT_CALLED);
  }
  override drop(): undefined {
    return dropClosure(this.producer);
  }
}

/** `iter::repeat`: a clone of the value, again and again. Skipping clones nothing, and it has no end to count or to take the last of. */
export class RepeatIter<T> extends Iter<T> {
  constructor(
    readonly value: T,
    readonly cloneRecord: Clone<T>,
    readonly dropValue?: (value: T) => void,
  ) {
    super();
  }
  override sizeHint(): [number, Option<number>] {
    return [USIZE_MAX, null];
  }
  override get trustedLen(): boolean {
    return true;
  }
  next(): Option<T> {
    return some(this.cloneRecord.clone(this.value, stdAt(REPEAT_NEXT_CLONE)));
  }
  override nextBack(): Option<T> {
    return some(this.cloneRecord.clone(this.value));
  }
  override advanceBy(_count: number): number {
    return 0;
  }
  override advanceBackBy(_count: number): number {
    return 0;
  }
  override nth(_index: number): Option<T> {
    return this.next();
  }
  override nthBack(_index: number): Option<T> {
    return this.next();
  }
  override last(_dropItem?: (value: T) => void, at?: Location): Option<T> {
    return owning(this, () => panic("iterator is infinite", LITERAL, "report", at));
  }
  override count(_dropItem?: (value: T) => void, at?: Location): number {
    return owning(this, () => panic("iterator is infinite", LITERAL, "report", at));
  }
  private live = true;
  override drop(): undefined {
    if (!this.live) return;
    this.live = false;
    this.dropValue?.(this.value);
  }
}

export class RepeatNIter<T> extends Iter<T> implements DoubleEndedIter<T> {
  constructor(
    /** The element and how many more times it is given; none once the last is given or dropped. */
    public held: { readonly value: T; remaining: number } | null,
    readonly cloneRecord: Clone<T>,
    readonly dropValue?: (value: T) => void,
  ) {
    super();
  }
  override discard(value: T): undefined {
    this.dropValue?.(value);
    return undefined;
  }
  override drop(): undefined {
    const held = this.held;
    this.held = null;
    if (held !== null) this.dropValue?.(held.value);
    return undefined;
  }
  /** The value, which it no longer holds. */
  private taken(): Option<T> {
    const held = this.held;
    this.held = null;
    return held === null ? null : some(held.value);
  }
  /** As Rust's: each but the last is a clone, made before what is left is counted down. */
  next(): Option<T> {
    const held = this.held;
    if (held === null) return null;
    if (held.remaining > 1) {
      const copy = this.cloneRecord.clone(held.value, stdAt(REPEAT_NNEXT_CLONE));
      held.remaining -= 1;
      return some(copy);
    }
    return this.taken();
  }
  override nextBack(): Option<T> {
    return this.next();
  }
  override sizeHint(): [number, Option<number>] {
    const remaining = this.len();
    return [remaining, some(remaining)];
  }
  override len(): number {
    return this.held === null ? 0 : this.held.remaining;
  }
  override get trustedLen(): boolean {
    return true;
  }
  /** It counts down what is left, and lets go of the value once nothing is. */
  override advanceBy(count: number): number {
    const held = this.held;
    if (held === null) return count;
    if (count < held.remaining) {
      held.remaining -= count;
      return 0;
    }
    const left = held.remaining;
    this.drop();
    return count - left;
  }
  override advanceBackBy(count: number): number {
    return this.advanceBy(count);
  }
  override nthBack(index: number): Option<T> {
    return this.nth(index);
  }
  override last(): Option<T> {
    return this.taken();
  }
  override count(): number {
    const left = this.len();
    this.drop();
    return left;
  }
  override rfold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    return this.fold(initial, folder);
  }
  override tryRfold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    return this.tryFold(initial, folder);
  }
}

/** `iter::successors`: the first value, then what the closure makes of each, which it gives up before the closure runs. */
export class SuccessorsIter<T> extends Iter<T> {
  constructor(
    public pending: Option<T>,
    readonly successor: (value: T) => Option<T>,
    readonly dropValue?: (value: T) => void,
  ) {
    super();
  }
  override sizeHint(): [number, Option<number>] {
    return isPresent(this.pending) ? [1, null] : [0, some(0)];
  }
  next(): Option<T> {
    const current = this.pending;
    if (!isPresent(current)) return null;
    this.pending = null;
    this.pending = calledAt(this.successor, SUCCESSORS_NEXT_CALLED, unwrapSome(current));
    return current;
  }
  override discard(value: T): undefined {
    this.dropValue?.(value);
    return undefined;
  }
  /** The value it would give next is its own, and goes with it. */
  override drop(): undefined {
    const pending = this.pending;
    this.pending = null;
    // The value it gives next, then the closure that gives the one after, in Rust's order.
    withCleanup(
      () => {
        if (isPresent(pending)) this.dropValue?.(unwrapSome(pending));
      },
      () => dropClosure(this.successor),
    );
    return undefined;
  }
}

/** The methods of its source a map calls, each of which Rust's calls at a site of its own. */
type MapCall = "next" | "nextBack" | "sizeHint" | "len" | "isEmpty" | "fold" | "rfold" | "tryFold" | "tryRfold";

const MAP_CALLS: Readonly<Record<MapCall, StdSite>> = {
  next: MAP_NEXT_NEXT,
  nextBack: MAP_NEXT_BACK_NEXT_BACK,
  sizeHint: MAP_SIZE_HINT_SIZE_HINT,
  len: MAP_LEN_LEN,
  isEmpty: MAP_IS_EMPTY_IS_EMPTY,
  fold: MAP_FOLD_FOLD,
  rfold: MAP_RFOLD_RFOLD,
  tryFold: MAP_TRY_FOLD_TRY_FOLD,
  tryRfold: MAP_TRY_RFOLD_TRY_RFOLD,
};

/**
 * A function a map calls, which is only ever handed what its own source yields: a method's
 * parameters are bivariant, so a map over a narrower source is one over a wider.
 */
type Mapping<Args extends unknown[], U> = { call(...args: Args): U }["call"];

/** The methods of a map that call its function, each of which Rust's calls at a site of its own. */
type ItemCall = "next" | "itemAt" | "fold" | "rfold" | "tryFold";

const MAP_ITEM_CALLS: Readonly<Record<ItemCall, StdSite>> = {
  next: MAP_CLOSURE_CALL,
  itemAt: MAP_ITEM_CLOSURE_CALL,
  fold: MAP_FOLD_CLOSURE_CALL,
  rfold: MAP_FOLD_CLOSURE_CALL,
  tryFold: MAP_TRY_FOLD_CLOSURE_CALL,
};

export class MapIter<T, U> extends Iter<U> {
  /** The program's function a map calls that tracks its caller, which a worker's message crosses as itself. */
  readonly called: Tracked<[value: T], U> | undefined;
  /** `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts. */
  override get inPlace(): InPlaceSource | undefined {
    return this.source.inPlace;
  }
  constructor(
    readonly source: Iter<T>,
    readonly mapper: Mapping<[value: T], U>,
  ) {
    super();
    this.called = trackedOf(mapper);
  }
  /** What `map` makes of `value`, an item `call` reads. */
  protected mapped(value: T, call: ItemCall): U {
    return this.called === undefined ? this.mapper(value) : this.called(value, stdAt(MAP_ITEM_CALLS[call]), stdAt(FN_MUT_CALL_MUT));
  }
  /** A map of `source` by `mapper`, made as this one is: a clone keeps what its kind does. */
  remapped(source: Iter<T>, mapper: (value: T) => U): MapIter<T, U> {
    return new MapIter(source, mapper);
  }
  /** Where it calls the source's `call`, which it was called for at `_given`: Rust's `Map`'s site. */
  protected siteOf(call: MapCall, _given: StdSite | Location | undefined): StdSite | Location | undefined {
    return MAP_CALLS[call];
  }
  next(site?: StdSite | Location): Option<U> {
    const value = this.source.next(this.siteOf("next", site));
    return isPresent(value) ? some(this.mapped(unwrapSome(value), "next")) : null;
  }
  override nextBack(site?: StdSite | Location): Option<U> {
    const value = pullBack(this.source, this.siteOf("nextBack", site));
    return isPresent(value) ? some(this.mapped(unwrapSome(value), "next")) : null;
  }
  override sizeHint(at?: Location): [number, Option<number>] {
    return this.source.sizeHint(placed(this.siteOf("sizeHint", at)));
  }
  override len(at?: Location): number {
    return this.source.len(placed(this.siteOf("len", at)));
  }
  override isEmpty(at?: Location): boolean {
    return this.source.isEmpty(placed(this.siteOf("isEmpty", at)));
  }
  override get trustedLen(): boolean {
    return this.source.trustedLen;
  }
  override get access(): Access {
    return this.source.access;
  }
  override itemAt(index: number): U {
    return this.mapped(this.source.itemAt(index), "itemAt");
  }
  /** Where its `fold` and `rfold` call the folder, where Rust's calls it from lines of its own, as `Copied` does. */
  protected get foldCalls(): readonly [fold: StdSite, rfold: StdSite] | undefined {
    return undefined;
  }
  override fold<A>(initial: A, folder: (accumulated: A, value: U) => A, _codecs?: FoldCodecs, site?: Location): A {
    const folding = this.foldCalls === undefined ? folder : at(folder, this.foldCalls[0]);
    // Rust moves the closure into the fold, which drops it once the fold returns.
    return withCleanup(
      () =>
        this.source.fold(initial, (accumulated, value) => folding(accumulated, this.mapped(value, "fold")), undefined, placed(this.siteOf("fold", site))),
      () => dropClosure(this.mapper),
    );
  }
  override rfold<A>(initial: A, folder: (accumulated: A, value: U) => A, site?: Location): A {
    const folding = this.foldCalls === undefined ? folder : at(folder, this.foldCalls[1]);
    // Rust moves the closure into the fold, which drops it once the fold returns.
    return withCleanup(
      () =>
        this.source.rfold(initial, (accumulated, value) => folding(accumulated, this.mapped(value, "rfold")), placed(this.siteOf("rfold", site))),
      () => dropClosure(this.mapper),
    );
  }
  override tryFold<A, B>(initial: A, folder: (accumulated: A, value: U) => ControlFlow<B, A>, _codecs?: FoldCodecs, at?: Location): ControlFlow<B, A> {
    return this.source.tryFold(initial, (accumulated, value) => folder(accumulated, this.mapped(value, "tryFold")), undefined, placed(this.siteOf("tryFold", at)));
  }
  override tryRfold<A, B>(initial: A, folder: (accumulated: A, value: U) => ControlFlow<B, A>, at?: Location): ControlFlow<B, A> {
    return this.source.tryRfold(initial, (accumulated, value) => folder(accumulated, this.mapped(value, "tryFold")), placed(this.siteOf("tryRfold", at)));
  }
  override drop(): undefined {
    return droppedWith(this.source, this.mapper);
  }
}

/**
 * An iterator whose items cross as `convert` makes them. Rust has no adapter there, so every method the iterator meets
 * as its own is its own, of the items it gives converted: it counts, takes the last and the `n`th, and skips as itself.
 */
export class CrossedIter<T, U> extends MapIter<T, U> {
  override remapped(source: Iter<T>, mapper: (value: T) => U): MapIter<T, U> {
    return new CrossedIter(source, mapper);
  }
  /** It makes no call of its own: the source is called where it was. */
  protected override siteOf(_call: MapCall, given: StdSite | Location | undefined): StdSite | Location | undefined {
    return given;
  }
  private dropping(dropItem?: (value: U) => void): ((value: T) => void) | undefined {
    return dropItem === undefined ? undefined : (value) => dropItem(this.mapper(value));
  }
  private converted(value: Option<T>): Option<U> {
    return isPresent(value) ? some(this.mapper(unwrapSome(value))) : null;
  }
  override count(dropItem?: (value: U) => void, at?: Location): number {
    return this.source.count(this.dropping(dropItem), at);
  }
  override last(dropItem?: (value: U) => void, at?: Location): Option<U> {
    return this.converted(this.source.last(this.dropping(dropItem), at));
  }
  override nth(index: number, dropItem?: (value: U) => void, at?: Location): Option<U> {
    return this.converted(this.source.nth(index, this.dropping(dropItem), at));
  }
  override nthBack(index: number, dropItem?: (value: U) => void, at?: Location): Option<U> {
    return this.converted(this.source.nthBack(index, this.dropping(dropItem), at));
  }
  override advanceBy(count: number, dropItem?: (value: U) => void, at?: Location): number {
    return this.source.advanceBy(count, this.dropping(dropItem), at);
  }
  override advanceBackBy(count: number, dropItem?: (value: U) => void, at?: Location): number {
    return this.source.advanceBackBy(count, this.dropping(dropItem), at);
  }
}

const COPIED_CALLS: Readonly<Record<MapCall, StdSite>> = {
  next: COPIED_NEXT_NEXT,
  nextBack: COPIED_NEXT_BACK_NEXT_BACK,
  sizeHint: COPIED_SIZE_HINT_SIZE_HINT,
  len: COPIED_LEN_LEN,
  isEmpty: COPIED_IS_EMPTY_IS_EMPTY,
  fold: COPIED_FOLD_FOLD,
  rfold: COPIED_RFOLD_RFOLD,
  tryFold: COPIED_TRY_FOLD_TRY_FOLD,
  tryRfold: COPIED_TRY_RFOLD_TRY_RFOLD,
};

/** Rust's `Cloned` folds through a `map` of what it clones, whose sites its folds are. */
const CLONED_ITEM_CALLS: Readonly<Record<ItemCall, StdSite>> = {
  next: CLONED_OPTION_CLONE,
  itemAt: CLONED_ITEM_CLONE,
  fold: CLONED_FOLD_CLONE,
  rfold: CLONED_RFOLD_CLONE,
  tryFold: CLONED_TRY_FOLD_CLONE,
};

const CLONED_CALLS: Readonly<Record<MapCall, StdSite>> = {
  next: CLONED_NEXT_NEXT,
  nextBack: CLONED_NEXT_BACK_NEXT_BACK,
  sizeHint: CLONED_SIZE_HINT_SIZE_HINT,
  len: CLONED_LEN_LEN,
  isEmpty: CLONED_IS_EMPTY_IS_EMPTY,
  fold: MAP_FOLD_FOLD,
  rfold: MAP_RFOLD_RFOLD,
  tryFold: CLONED_TRY_FOLD_TRY_FOLD,
  tryRfold: CLONED_TRY_RFOLD_TRY_RFOLD,
};

/**
 * `copied`: a map that copies each item, which counts and takes the last and the `n`th of what
 * it copies as the iterator it copies does, as Rust's `Copied` hands each on.
 */
export class CopiedIter<T> extends MapIter<T, T> {
  override remapped(source: Iter<T>, mapper: (value: T) => T): MapIter<T, T> {
    return new CopiedIter(source, mapper);
  }
  protected override siteOf(call: MapCall): StdSite {
    return COPIED_CALLS[call];
  }
  protected override get foldCalls(): readonly [fold: StdSite, rfold: StdSite] {
    return [COPIED_FOLD_CALLED, COPIED_RFOLD_CALLED];
  }
  /** As Rust's: the source skips what it copies, which Copy items leave nothing of to drop. */
  override advanceBy(count: number, dropItem?: (value: T) => void): number {
    return this.source.advanceBy(count, dropItem, stdAt(COPIED_ADVANCE_BY_ADVANCE_BY));
  }
  override advanceBackBy(count: number, dropItem?: (value: T) => void): number {
    return this.source.advanceBackBy(count, dropItem, stdAt(COPIED_ADVANCE_BACK_BY_ADVANCE_BACK_BY));
  }
  override count(dropItem?: (value: T) => void): number {
    return this.source.count(dropItem, stdAt(COPIED_COUNT_SOURCE));
  }
  override last(dropItem?: (value: T) => void): Option<T> {
    const value = this.source.last(dropItem, stdAt(COPIED_LAST_SOURCE));
    return isPresent(value) ? some(this.mapper(unwrapSome(value))) : null;
  }
  override nth(index: number, dropItem?: (value: T) => void): Option<T> {
    const value = this.source.nth(index, dropItem, stdAt(COPIED_NTH_NTH));
    return isPresent(value) ? some(this.mapper(unwrapSome(value))) : null;
  }
}

/** Rust's `Cloned`: each item cloned by the record of `Clone` of its type. */
export class ClonedIter<T> extends MapIter<T, T> {
  constructor(
    source: Iter<T>,
    readonly cloneRecord: Clone<T>,
  ) {
    super(source, (value) => cloneRecord.clone(value, stdAt(CLONED_OPTION_CLONE)));
  }
  protected override mapped(value: T, call: ItemCall): T {
    return this.cloneRecord.clone(value, stdAt(CLONED_ITEM_CALLS[call]));
  }
  override remapped(source: Iter<T>): MapIter<T, T> {
    return new ClonedIter(source, this.cloneRecord);
  }
  protected override siteOf(call: MapCall): StdSite {
    return CLONED_CALLS[call];
  }
}

/** `filter`: its `next` is the source's `find`. */
export class FilterIter<T> extends Iter<T> {
  /** `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts. */
  override get inPlace(): InPlaceSource | undefined {
    return this.source.inPlace;
  }
  constructor(
    readonly source: Iter<T>,
    readonly predicate: (value: T) => boolean,
    readonly dropItem?: (value: T) => void,
  ) {
    super();
  }
  /** Whether the item passes `test`, which a panic of the test drops. */
  private passes(value: T, test: (value: T) => boolean): boolean {
    return lend(value, (held) => this.discard(held), test);
  }
  override sizeHint(): [number, Option<number>] {
    return [0, this.source.sizeHint(stdAt(FILTER_SIZE_HINT_SIZE_HINT))[1]];
  }
  /** As Rust's: the source's `find`. */
  next(): Option<T> {
    return findOf(this.source, at(this.predicate, FILTER_NEXT_CALLED), stdAt(FILTER_NEXT_FIND), (value) => this.discard(value));
  }
  /** As Rust's: the source's `rfind`. */
  override nextBack(): Option<T> {
    return rfindOf(this.source, at(this.predicate, FILTER_NEXT_BACK_CALLED), stdAt(FILTER_NEXT_BACK_RFIND), (value) => this.discard(value));
  }
  /** As Rust's: a sum of whether each item passes, after it reads the source's bound. */
  override count(): number {
    this.source.sizeHint(stdAt(FILTER_COUNT_SIZE_HINT));
    const test = at(this.predicate, FILTER_COUNT_CALLED);
    return this.source.fold(0, (counted, value) => {
      const passing = this.passes(value, test);
      this.discard(value);
      return counted + (passing ? 1 : 0);
    }, undefined, stdAt(MAP_FOLD_FOLD));
  }
  override fold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    const test = at(this.predicate, FILTER_FOLD_CALLED);
    // Rust moves the closure into the fold, which drops it once the fold returns.
    return withCleanup(
      () =>
        this.source.fold(initial, (accumulated, value) => {
      if (this.passes(value, test)) return folder(accumulated, value);
      this.discard(value);
      return accumulated;
    }, undefined, stdAt(FILTER_FOLD_FOLD)),
      () => dropClosure(this.predicate),
    );
  }
  override rfold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    const test = at(this.predicate, FILTER_RFOLD_CALLED);
    // Rust moves the closure into the fold, which drops it once the fold returns.
    return withCleanup(
      () =>
        this.source.rfold(initial, (accumulated, value) => {
      if (this.passes(value, test)) return folder(accumulated, value);
      this.discard(value);
      return accumulated;
    }, stdAt(FILTER_RFOLD_RFOLD)),
      () => dropClosure(this.predicate),
    );
  }
  override tryFold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    const test = at(this.predicate, FILTER_TRY_FOLD_CALLED);
    return this.source.tryFold(initial, (accumulated, value) => {
      if (this.passes(value, test)) return folder(accumulated, value);
      this.discard(value);
      return proceed(accumulated);
    }, undefined, stdAt(FILTER_TRY_FOLD_TRY_FOLD));
  }
  override tryRfold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    const test = at(this.predicate, FILTER_TRY_RFOLD_CALLED);
    return this.source.tryRfold(initial, (accumulated, value) => {
      if (this.passes(value, test)) return folder(accumulated, value);
      this.discard(value);
      return proceed(accumulated);
    }, stdAt(FILTER_TRY_RFOLD_TRY_RFOLD));
  }
  override discard(value: T): undefined {
    if (this.dropItem === undefined) return this.source.discard(value);
    this.dropItem(value);
    return undefined;
  }
  override drop(): undefined {
    return droppedWith(this.source, this.predicate);
  }
}

/** What a `try_fold` that stops at an item gives: the item, where one stopped it. */
export function found<T>(flow: ControlFlow<T, undefined>): Option<T> {
  return flow.tag === "Break" ? some(flow[0]) : null;
}

/**
 * `find` of `source`: its own, called at `at`, or Rust's default, a `try_fold` that gives each
 * item that fails the test, or that a panic of the test meets, to `release`.
 */
export function findOf<T>(source: Iter<T>, predicate: (value: T) => boolean, at: Location | undefined, release: (value: T) => void): Option<T> {
  const own = source.ownFind(predicate, at);
  if (own !== undefined) return own;
  return found(source.tryFold<undefined, T>(undefined, (_unit, value) => {
    if (lend(value, release, predicate)) return stop(value);
    release(value);
    return proceed(undefined);
  }, undefined, stdAt(ITERATOR_FIND_TRY_FOLD)));
}

/** `rfind` of `source`, as `findOf` is its `find`. */
export function rfindOf<T>(source: Iter<T>, predicate: (value: T) => boolean, at: Location | undefined, release: (value: T) => void): Option<T> {
  const own = source.ownRfind(predicate, at);
  if (own !== undefined) return own;
  return found(source.tryRfold<undefined, T>(undefined, (_unit, value) => {
    if (lend(value, release, predicate)) return stop(value);
    release(value);
    return proceed(undefined);
  }, stdAt(ITERATOR_RFIND_TRY_RFOLD)));
}

/** `filter_map`: its `next` is the source's `find_map`. */
export class FilterMapIter<T, U> extends Iter<U> {
  /** `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts. */
  override get inPlace(): InPlaceSource | undefined {
    return this.source.inPlace;
  }
  constructor(
    readonly source: Iter<T>,
    readonly mapper: (value: T) => Option<U>,
  ) {
    super();
  }
  override sizeHint(): [number, Option<number>] {
    return [0, this.source.sizeHint(stdAt(FILTER_MAP_SIZE_HINT_SIZE_HINT))[1]];
  }
  /** As Rust's: the source's `find_map`, its own where it has one. */
  next(): Option<U> {
    const called = at(this.mapper, FILTER_MAP_NEXT_CALLED);
    const own = this.source.ownFindMap(called, stdAt(FILTER_MAP_NEXT_FIND_MAP));
    if (own !== undefined) return own;
    return found(this.source.tryFold<undefined, U>(undefined, (_unit, value) => {
      const mapped = called(value);
      return isPresent(mapped) ? stop(unwrapSome(mapped)) : proceed(undefined);
    }, undefined, stdAt(ITERATOR_FIND_MAP_TRY_FOLD)));
  }
  override nextBack(): Option<U> {
    const called = at(this.mapper, FILTER_MAP_NEXT_BACK_CALLED);
    return found(this.source.tryRfold<undefined, U>(undefined, (_unit, value) => {
      const mapped = called(value);
      return isPresent(mapped) ? stop(unwrapSome(mapped)) : proceed(undefined);
    }, stdAt(FILTER_MAP_NEXT_BACK_TRY_RFOLD)));
  }
  override fold<A>(initial: A, folder: (accumulated: A, value: U) => A): A {
    const called = at(this.mapper, FILTER_MAP_FOLD_CALLED);
    // Rust moves the closure into the fold, which drops it once the fold returns.
    return withCleanup(
      () =>
        this.source.fold(initial, (accumulated, value) => {
      const mapped = called(value);
      return isPresent(mapped) ? folder(accumulated, unwrapSome(mapped)) : accumulated;
    }, undefined, stdAt(FILTER_MAP_FOLD_FOLD)),
      () => dropClosure(this.mapper),
    );
  }
  override rfold<A>(initial: A, folder: (accumulated: A, value: U) => A): A {
    const called = at(this.mapper, FILTER_MAP_RFOLD_CALLED);
    // Rust moves the closure into the fold, which drops it once the fold returns.
    return withCleanup(
      () =>
        this.source.rfold(initial, (accumulated, value) => {
      const mapped = called(value);
      return isPresent(mapped) ? folder(accumulated, unwrapSome(mapped)) : accumulated;
    }, stdAt(FILTER_MAP_RFOLD_RFOLD)),
      () => dropClosure(this.mapper),
    );
  }
  override tryFold<A, B>(initial: A, folder: (accumulated: A, value: U) => ControlFlow<B, A>): ControlFlow<B, A> {
    const called = at(this.mapper, FILTER_MAP_TRY_FOLD_CALLED);
    return this.source.tryFold(initial, (accumulated, value) => {
      const mapped = called(value);
      return isPresent(mapped) ? folder(accumulated, unwrapSome(mapped)) : proceed(accumulated);
    }, undefined, stdAt(FILTER_MAP_TRY_FOLD_TRY_FOLD));
  }
  override tryRfold<A, B>(initial: A, folder: (accumulated: A, value: U) => ControlFlow<B, A>): ControlFlow<B, A> {
    const called = at(this.mapper, FILTER_MAP_TRY_RFOLD_CALLED);
    return this.source.tryRfold(initial, (accumulated, value) => {
      const mapped = called(value);
      return isPresent(mapped) ? folder(accumulated, unwrapSome(mapped)) : proceed(accumulated);
    }, stdAt(FILTER_MAP_TRY_RFOLD_TRY_RFOLD));
  }
  override drop(): undefined {
    return droppedWith(this.source, this.mapper);
  }
}

/**
 * `enumerate`, counting with `counted`: a number, or a bigint for a crate that holds `usize`
 * as one.
 */
export class EnumerateIter<T, C extends number | bigint = number> extends Iter<[C, T]> {
  /** `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts. */
  override get inPlace(): InPlaceSource | undefined {
    return this.source.inPlace;
  }
  index = 0;
  constructor(readonly source: Iter<T>, readonly counted: (index: number) => C) {
    super();
  }
  next(): Option<[C, T]> {
    const value = this.source.next(ENUMERATE_NEXT_NEXT);
    if (!isPresent(value)) return null;
    const pair: [C, T] = [this.counted(this.index), unwrapSome(value)];
    this.index += 1;
    return some(pair);
  }
  override nth(index: number, dropItem?: (value: [C, T]) => void): Option<[C, T]> {
    const value = this.source.nth(index, this.sourceGlue(dropItem), stdAt(ENUMERATE_NTH_NTH));
    if (!isPresent(value)) return null;
    const position = this.index + index;
    this.index = position + 1;
    return some<[C, T]>([this.counted(position), unwrapSome(value)]);
  }
  /** As Rust's: the index is what is counted and what is left once the item is taken. */
  override nextBack(): Option<[C, T]> {
    const value = pullBack(this.source, ENUMERATE_NEXT_BACK_NEXT_BACK);
    if (!isPresent(value)) return null;
    return some<[C, T]>([this.counted(this.index + this.source.len(stdAt(ENUMERATE_NEXT_BACK_LEN))), unwrapSome(value)]);
  }
  override nthBack(index: number, dropItem?: (value: [C, T]) => void): Option<[C, T]> {
    const value = this.source.nthBack(index, this.sourceGlue(dropItem), stdAt(ENUMERATE_NTH_BACK_NTH_BACK));
    if (!isPresent(value)) return null;
    return some<[C, T]>([this.counted(this.index + this.source.len(stdAt(ENUMERATE_NTH_BACK_LEN))), unwrapSome(value)]);
  }
  /** The glue of the source's items, from that of the pairs: what a pair holds of one. */
  private sourceGlue(dropItem?: (value: [C, T]) => void): ((value: T) => void) | undefined {
    return dropItem === undefined ? undefined : (value) => dropItem([this.counted(this.index), value]);
  }
  override advanceBy(count: number, dropItem?: (value: [C, T]) => void): number {
    const left = this.source.advanceBy(count, this.sourceGlue(dropItem), stdAt(ENUMERATE_ADVANCE_BY_ADVANCE_BY));
    this.index += count - left;
    return left;
  }
  override advanceBackBy(count: number, dropItem?: (value: [C, T]) => void): number {
    return this.source.advanceBackBy(count, this.sourceGlue(dropItem), stdAt(ENUMERATE_ADVANCE_BACK_BY_ADVANCE_BACK_BY));
  }
  override count(dropItem?: (value: [C, T]) => void): number {
    return this.source.count(this.sourceGlue(dropItem), stdAt(ENUMERATE_COUNT_SOURCE));
  }
  override sizeHint(): [number, Option<number>] {
    return this.source.sizeHint(stdAt(ENUMERATE_SIZE_HINT_SIZE_HINT));
  }
  override len(): number {
    return this.source.len(stdAt(ENUMERATE_LEN_LEN));
  }
  override isEmpty(): boolean {
    return this.source.isEmpty(stdAt(ENUMERATE_IS_EMPTY_IS_EMPTY));
  }
  override get trustedLen(): boolean {
    return this.source.trustedLen;
  }
  override get access(): Access {
    return this.source.access;
  }
  override get sideEffects(): boolean {
    return this.source.sideEffects;
  }
  override itemAt(index: number): [C, T] {
    const value = this.source.itemAt(index);
    return [this.counted(this.index + index), value];
  }
  override fold<A>(initial: A, folder: (accumulated: A, value: [C, T]) => A): A {
    let index = this.index;
    return this.source.fold(initial, (accumulated, value) => {
      const result = folder(accumulated, [this.counted(index), value]);
      index += 1;
      return result;
    }, undefined, stdAt(ENUMERATE_FOLD_FOLD));
  }
  override tryFold<A, B>(initial: A, folder: (accumulated: A, value: [C, T]) => ControlFlow<B, A>): ControlFlow<B, A> {
    return this.source.tryFold(initial, (accumulated, value) => {
      const result = folder(accumulated, [this.counted(this.index), value]);
      this.index += 1;
      return result;
    }, undefined, stdAt(ENUMERATE_TRY_FOLD_TRY_FOLD));
  }
  override rfold<A>(initial: A, folder: (accumulated: A, value: [C, T]) => A): A {
    let index = this.index + this.source.len(stdAt(ENUMERATE_RFOLD_LEN));
    return this.source.rfold(initial, (accumulated, value) => {
      index -= 1;
      return folder(accumulated, [this.counted(index), value]);
    }, stdAt(ENUMERATE_RFOLD_RFOLD));
  }
  override tryRfold<A, B>(initial: A, folder: (accumulated: A, value: [C, T]) => ControlFlow<B, A>): ControlFlow<B, A> {
    let index = this.index + this.source.len(stdAt(ENUMERATE_TRY_RFOLD_LEN));
    return this.source.tryRfold(initial, (accumulated, value) => {
      index -= 1;
      return folder(accumulated, [this.counted(index), value]);
    }, stdAt(ENUMERATE_TRY_RFOLD_TRY_RFOLD));
  }
  override drop(): undefined {
    return this.source.drop();
  }
}

/**
 * `zip`. Where the standard library may read both sides by position, Rust's reads them so, by a
 * count of its own, and reads no item of the longer side past the shorter's end; where it may
 * read them so only uncoerced, a fold of it does.
 */
export class ZipIter<T, U> extends Iter<[T, U]> {
  /** `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts. */
  override get inPlace(): InPlaceSource | undefined {
    return this.left.inPlace;
  }
  /** How far it has read by position, and how far it reads. */
  index = 0;
  length = 0;
  readonly positional: boolean;
  constructor(
    readonly left: Iter<T>,
    readonly right: Iter<U>,
    /**
     * The glue of an item of its own side, which it drops when that item's partner ran out. A method's type, so a zip
     * of narrower items is one of wider.
     */
    readonly dropLeft?: { drop(value: T): void }["drop"],
  ) {
    super();
    this.positional = left.access === "coercible" && right.access === "coercible";
    if (this.positional) this.length = Math.min(left.sizeHint()[0], right.sizeHint()[0]);
  }
  override get trustedLen(): boolean {
    return this.left.trustedLen && this.right.trustedLen;
  }
  override get access(): Access {
    return lesser(this.left.access, this.right.access);
  }
  override get sideEffects(): boolean {
    return this.left.sideEffects || this.right.sideEffects;
  }
  override itemAt(index: number): [T, U] {
    const read = this.index + index;
    return [this.left.itemAt(read), this.right.itemAt(read)];
  }
  override sizeHint(): [number, Option<number>] {
    if (this.positional) return [this.length - this.index, some(this.length - this.index)];
    const [leftLower, leftUpper] = this.left.sizeHint(stdAt(ZIP_IMPL_SIZE_HINT_SIZE_HINT_A1));
    const [rightLower, rightUpper] = this.right.sizeHint(stdAt(ZIP_IMPL_SIZE_HINT_SIZE_HINT_B2));
    const upper = leftUpper === null
      ? rightUpper
      : rightUpper === null
      ? leftUpper
      : some(Math.min(unwrapSome<number>(leftUpper), unwrapSome<number>(rightUpper)));
    return [Math.min(leftLower, rightLower), upper];
  }
  next(): Option<[T, U]> {
    if (this.positional) {
      if (this.index >= this.length) return null;
      const read = this.index;
      this.index += 1;
      return some<[T, U]>([this.left.itemAt(read), this.right.itemAt(read)]);
    }
    const left = this.left.next(ZIP_GET_UNCHECKED_NEXT);
    if (!isPresent(left)) return null;
    const right = this.right.next(ZIP_GET_UNCHECKED_NEXT);
    if (isPresent(right)) return some([unwrapSome(left), unwrapSome(right)]);
    // The item whose partner ran out is dropped.
    this.left.release(unwrapSome(left), this.dropLeft);
    return null;
  }
  /** Rust's `super_nth`: its own `next`, until the item wanted, each before it dropped. */
  private steppedNth(wanted: number, dropItem?: (value: [T, U]) => void): Option<[T, U]> {
    let left = wanted;
    while (true) {
      const item = this.next();
      if (!isPresent(item)) return null;
      if (left === 0) return item;
      this.release(unwrapSome(item), dropItem);
      left -= 1;
    }
  }
  override nth(index: number, dropItem?: (value: [T, U]) => void): Option<[T, U]> {
    if (!this.positional) return this.steppedNth(index, dropItem);
    const skipped = Math.min(index, this.length - this.index);
    const end = this.index + skipped;
    while (this.index < end) {
      const read = this.index;
      this.index += 1;
      if (this.left.sideEffects) this.left.release(this.left.itemAt(read), this.dropLeft);
      if (this.right.sideEffects) this.right.discard(this.right.itemAt(read));
    }
    return this.steppedNth(index - skipped, dropItem);
  }
  override nextBack(): Option<[T, U]> {
    if (this.positional) {
      if (this.index >= this.length) return null;
      const previous = this.length;
      this.length -= 1;
      // The longer side's items past the shorter's end are taken from the back first, once.
      if (this.left.sideEffects || this.right.sideEffects) {
        const leftSize = this.left.sizeHint()[0];
        const rightSize = this.right.sizeHint()[0];
        if (leftSize !== rightSize && (previous === leftSize || previous === rightSize)) {
          if (this.left.sideEffects) {
            for (let extra = leftSize; extra > previous; extra -= 1) {
              const value = pullBack(this.left);
              if (isPresent(value)) this.left.release(unwrapSome(value), this.dropLeft);
            }
          }
          if (this.right.sideEffects) {
            for (let extra = rightSize; extra > previous; extra -= 1) {
              const value = pullBack(this.right);
              if (isPresent(value)) this.right.discard(unwrapSome(value));
            }
          }
        }
      }
      return some<[T, U]>([this.left.itemAt(this.length), this.right.itemAt(this.length)]);
    }
    // The longer side's items past the shorter one's end are dropped first.
    let leftLength = this.left.len(stdAt(ZIP_GET_UNCHECKED_LEN));
    let rightLength = this.right.len(stdAt(ZIP_GET_UNCHECKED_LEN));
    while (leftLength > rightLength) {
      const extra = pullBack(this.left, ZIP_GET_UNCHECKED_NEXT_BACK);
      if (isPresent(extra)) this.left.release(unwrapSome(extra), this.dropLeft);
      leftLength -= 1;
    }
    while (rightLength > leftLength) {
      const extra = pullBack(this.right, ZIP_GET_UNCHECKED_NEXT_BACK);
      if (isPresent(extra)) this.right.discard(unwrapSome(extra));
      rightLength -= 1;
    }
    const left = pullBack(this.left, ZIP_GET_UNCHECKED_NEXT_BACK);
    const right = pullBack(this.right, ZIP_GET_UNCHECKED_NEXT_BACK);
    if (isPresent(left) && isPresent(right)) return some([unwrapSome(left), unwrapSome(right)]);
    if (!isPresent(left) && !isPresent(right)) return null;
    return panic("internal error: entered unreachable code", LITERAL, "report", stdAt(ZIP_NEXT_BACK_MISMATCH));
  }
  // Rust's `Zip` keeps the default `len`, which reads its `size_hint` and so each side's.
  override len(at?: Location): number {
    return this.positional ? this.length - this.index : super.len(at);
  }
  override fold<A>(initial: A, folder: (accumulated: A, value: [T, U]) => A): A {
    if (!reads(this.left.access, "positional") || !reads(this.right.access, "positional")) {
      return super.fold(initial, folder);
    }
    const end = this.positional
      ? this.length - this.index
      : Math.min(this.left.sizeHint()[0], this.right.sizeHint()[0]);
    // What it reads by position is `Copy`, or borrowed, so what is left to drop is the sides.
    let accumulated = initial;
    for (let read = 0; read < end; read += 1) {
      const pair = owning(this, () => this.itemAt(read));
      accumulated = owning(this, () => folder(accumulated, pair));
    }
    this.drop();
    return accumulated;
  }
  override drop(): undefined {
    this.left.drop();
    return this.right.drop();
  }
}

/**
 * Rust's `Chain`: the first iterator goes, dropped, once it ends from the front, and the second
 * once it ends from the back.
 */
export class ChainIter<T> extends Iter<T> {
  readonly trusted: boolean;
  constructor(
    public first: Iter<T> | null,
    public second: Iter<T> | null,
  ) {
    super();
    this.trusted = (first?.trustedLen ?? true) && (second?.trustedLen ?? true);
  }
  override get trustedLen(): boolean {
    return this.trusted;
  }
  override sizeHint(): [number, Option<number>] {
    // Each side's at the arm of Rust's `match` that reads it: both, or the one left.
    const both = this.first !== null && this.second !== null;
    const first = this.first?.sizeHint(stdAt(both ? CHAIN_SIZE_HINT_SIZE_HINT_A1 : CHAIN_SIZE_HINT_SIZE_HINT_A4)) ?? null;
    const second = this.second?.sizeHint(stdAt(both ? CHAIN_SIZE_HINT_SIZE_HINT_B2 : CHAIN_SIZE_HINT_SIZE_HINT_B3)) ?? null;
    if (first === null) return second ?? [0, some(0)];
    if (second === null) return first;
    const upper = first[1] === null || second[1] === null
      ? null
      : checkedAdd(unwrapSome<number>(first[1]), unwrapSome<number>(second[1]));
    return [saturatingAdd(first[0], second[0]), upper];
  }
  /** Lets go of the first iterator, which has ended. */
  private endFirst(): void {
    const ended = this.first;
    this.first = null;
    ended?.drop();
  }
  private endSecond(): void {
    const ended = this.second;
    this.second = null;
    ended?.drop();
  }
  /** As Rust's: the first side's `find`, which ends it where it finds nothing, then the second's. */
  override ownFind(predicate: (value: T) => boolean): Option<T> {
    const first = this.first;
    if (first !== null) {
      const value = findOf(first, predicate, stdAt(CHAIN_FIND_FIND_A1), (item) => first.release(item));
      if (isPresent(value)) return value;
      this.endFirst();
    }
    const second = this.second;
    return second === null ? null : findOf(second, predicate, stdAt(CHAIN_FIND_FIND_INNER2), (item) => second.release(item));
  }
  /** As Rust's: the second side's `rfind`, which ends it where it finds nothing, then the first's. */
  override ownRfind(predicate: (value: T) => boolean): Option<T> {
    const second = this.second;
    if (second !== null) {
      const value = rfindOf(second, predicate, stdAt(CHAIN_RFIND_RFIND_B1), (item) => second.release(item));
      if (isPresent(value)) return value;
      this.endSecond();
    }
    const first = this.first;
    return first === null ? null : rfindOf(first, predicate, stdAt(CHAIN_RFIND_RFIND_INNER2), (item) => first.release(item));
  }
  next(): Option<T> {
    if (this.first !== null) {
      const value = this.first.next(FN_SHIM_NEXT);
      if (isPresent(value)) return value;
      this.endFirst();
    }
    return this.second === null ? null : this.second.next(CHAIN_NEXT_NEXT);
  }
  override nextBack(): Option<T> {
    if (this.second !== null) {
      const value = pullBack(this.second, CHAIN_NEXT_BACK_NEXT_BACK_B1);
      if (isPresent(value)) return value;
      this.endSecond();
    }
    return this.first === null ? null : pullBack(this.first, CHAIN_NEXT_BACK_NEXT_BACK_INNER2);
  }
  override count(dropItem?: (value: T) => void): number {
    const first = this.first;
    const second = this.second;
    this.first = null;
    this.second = null;
    const firstCount = owningRest(second, () => first?.count(dropItem, stdAt(CHAIN_COUNT_FIRST)) ?? 0);
    return firstCount + (second?.count(dropItem, stdAt(CHAIN_COUNT_SECOND)) ?? 0);
  }
  override last(dropItem?: (value: T) => void): Option<T> {
    const first = this.first;
    const second = this.second;
    this.first = null;
    this.second = null;
    const firstLast: Option<T> = owningRest(second, (): Option<T> => (first === null ? null : first.last(dropItem, stdAt(CHAIN_LAST_FIRST))));
    const secondLast: Option<T> = second === null ? null : second.last(dropItem, stdAt(CHAIN_LAST_SECOND));
    if (isPresent(secondLast)) {
      if (isPresent(firstLast)) this.release(unwrapSome<T>(firstLast), dropItem);
      return secondLast;
    }
    return firstLast;
  }
  override advanceBy(count: number, dropItem?: (value: T) => void): number {
    let left = count;
    if (this.first !== null) {
      left = this.first.advanceBy(left, dropItem, stdAt(CHAIN_ADVANCE_BY_ADVANCE_BY_A1));
      if (left === 0) return 0;
      this.endFirst();
    }
    return this.second === null ? left : this.second.advanceBy(left, dropItem, stdAt(CHAIN_ADVANCE_BY_ADVANCE_BY_B2));
  }
  override advanceBackBy(count: number, dropItem?: (value: T) => void): number {
    let left = count;
    if (this.second !== null) {
      left = this.second.advanceBackBy(left, dropItem, stdAt(CHAIN_ADVANCE_BACK_BY_ADVANCE_BACK_BY_B1));
      if (left === 0) return 0;
      this.endSecond();
    }
    return this.first === null ? left : this.first.advanceBackBy(left, dropItem, stdAt(CHAIN_ADVANCE_BACK_BY_ADVANCE_BACK_BY_A2));
  }
  override nth(index: number, dropItem?: (value: T) => void): Option<T> {
    let wanted = index;
    if (this.first !== null) {
      const left = this.first.advanceBy(wanted, dropItem, stdAt(CHAIN_NTH_ADVANCE_BY));
      if (left === 0) {
        const value = this.first.next(CHAIN_NTH_NEXT);
        if (isPresent(value)) return value;
        wanted = 0;
      } else {
        wanted = left;
      }
      this.endFirst();
    }
    return this.second === null ? null : this.second.nth(wanted, dropItem, stdAt(CHAIN_NTH_NTH));
  }
  override nthBack(index: number, dropItem?: (value: T) => void): Option<T> {
    let wanted = index;
    if (this.second !== null) {
      const left = this.second.advanceBackBy(wanted, dropItem, stdAt(CHAIN_NTH_BACK_ADVANCE_BACK_BY));
      if (left === 0) {
        const value = pullBack(this.second, CHAIN_NTH_BACK_NEXT_BACK);
        if (isPresent(value)) return value;
        wanted = 0;
      } else {
        wanted = left;
      }
      this.endSecond();
    }
    return this.first === null ? null : this.first.nthBack(wanted, dropItem, stdAt(CHAIN_NTH_BACK_NTH_BACK));
  }
  override fold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    const first = this.first;
    const second = this.second;
    this.first = null;
    this.second = null;
    const accumulated = owningRest(second, () => (first === null ? initial : first.fold(initial, at(folder, CHAIN_FOLD_FIRST_CALLED), undefined, stdAt(CHAIN_FOLD_FOLD_A1))));
    return second === null ? accumulated : second.fold(accumulated, folder, undefined, stdAt(CHAIN_FOLD_FOLD_B2));
  }
  override rfold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    const first = this.first;
    const second = this.second;
    this.first = null;
    this.second = null;
    const accumulated = owningRest(first, () => (second === null ? initial : second.rfold(initial, at(folder, CHAIN_RFOLD_FIRST_CALLED), stdAt(CHAIN_RFOLD_RFOLD_B1))));
    return first === null ? accumulated : first.rfold(accumulated, folder, stdAt(CHAIN_RFOLD_RFOLD_A2));
  }
  override tryFold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    let accumulated = initial;
    if (this.first !== null) {
      const flow = this.first.tryFold(accumulated, folder, undefined, stdAt(CHAIN_TRY_FOLD_TRY_FOLD_A1));
      if (flow.tag === "Break") return flow;
      accumulated = flow[0];
      this.endFirst();
    }
    return this.second === null ? proceed(accumulated) : this.second.tryFold(accumulated, folder, undefined, stdAt(CHAIN_TRY_FOLD_TRY_FOLD_B2));
  }
  override tryRfold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    let accumulated = initial;
    if (this.second !== null) {
      const flow = this.second.tryRfold(accumulated, folder, stdAt(CHAIN_TRY_RFOLD_TRY_RFOLD_B1));
      if (flow.tag === "Break") return flow;
      accumulated = flow[0];
      this.endSecond();
    }
    return this.first === null ? proceed(accumulated) : this.first.tryRfold(accumulated, folder, stdAt(CHAIN_TRY_RFOLD_TRY_RFOLD_A2));
  }
  override discard(value: T): undefined {
    return (this.first ?? this.second)?.discard(value);
  }
  override drop(): undefined {
    this.first?.drop();
    this.second?.drop();
    return undefined;
  }
}

/** Runs `call`, a method of one half that took it by value: a panic drops `rest`, the other half, as it unwinds. */
function owningRest<T, R>(rest: Iter<T> | null, call: () => R): R {
  try {
    return call();
  } catch (error) {
    unwinding(error, () => rest?.drop());
    throw error;
  }
}

export class TakeIter<T> extends Iter<T> {
  /** `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts. */
  override get inPlace(): InPlaceSource | undefined {
    return this.source.inPlace;
  }
  constructor(readonly source: Iter<T>, public remaining: number) {
    super();
  }
  /** Rust's `Take<Repeat<T>>` is double-ended of its own, and knows its length. */
  private get repeats(): boolean {
    return this.source instanceof RepeatIter;
  }
  override sizeHint(): [number, Option<number>] {
    if (this.remaining <= 0) return [0, some(0)];
    const [lower, upper] = this.source.sizeHint(stdAt(TAKE_SIZE_HINT_SIZE_HINT));
    const capped = upper !== null && unwrapSome<number>(upper) < this.remaining ? upper : some(this.remaining);
    return [Math.min(lower, this.remaining), capped];
  }
  override len(): number {
    return this.repeats ? this.remaining : super.len();
  }
  override get trustedLen(): boolean {
    return this.source.trustedLen;
  }
  next(): Option<T> {
    if (this.remaining <= 0) return null;
    this.remaining -= 1;
    return this.source.next(TAKE_NEXT_NEXT);
  }
  override nth(index: number, dropItem?: (value: T) => void): Option<T> {
    if (this.remaining > index) {
      this.remaining -= index + 1;
      return this.source.nth(index, dropItem, stdAt(TAKE_NTH_NTH_ITER2));
    }
    if (this.remaining > 0) {
      const last = this.source.nth(this.remaining - 1, dropItem, stdAt(TAKE_NTH_NTH_ITER1));
      if (isPresent(last)) this.release(unwrapSome(last), dropItem);
      this.remaining = 0;
    }
    return null;
  }
  /**
   * As Rust's `for_each`, of a source not read by position: one `try_fold` of the source that
   * counts down what is left to take, and the take dropped after.
   */
  override ownForEach(visitor: (value: T) => void): boolean {
    if (this.source.access === "coercible") return false;
    const remaining = this.remaining;
    owning(this, () => {
      if (remaining === 0) return;
      this.source.tryFold<number, undefined>(remaining - 1, (more, value) => {
        visitor(value);
        return more === 0 ? stop(undefined) : proceed(more - 1);
      }, undefined, stdAt(TAKE_FOR_EACH_TRY_FOLD));
    });
    this.drop();
    return true;
  }
  override count(dropItem?: (value: T) => void): number {
    if (this.remaining === 0) {
      this.drop();
      return 0;
    }
    const counted = owning(this, () => this.remaining - this.source.advanceBy(this.remaining, dropItem, stdAt(TAKE_COUNT_ADVANCE_BY)));
    this.drop();
    return counted;
  }
  override advanceBy(count: number, dropItem?: (value: T) => void): number {
    const wanted = Math.min(this.remaining, count);
    const advanced = wanted - this.source.advanceBy(wanted, dropItem, stdAt(TAKE_ADVANCE_BY_ADVANCE_BY));
    this.remaining -= advanced;
    return count - advanced;
  }
  override tryFold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    if (this.remaining === 0) return proceed(initial);
    const flow = this.source.tryFold<A, ControlFlow<B, A>>(initial, (accumulated, value) => {
      this.remaining -= 1;
      const result = folder(accumulated, value);
      if (this.remaining === 0) return stop(result);
      return result.tag === "Break" ? stop(result) : proceed(result[0]);
    }, undefined, stdAt(TAKE_TRY_FOLD_TRY_FOLD));
    return flow.tag === "Break" ? flow[0] : proceed(flow[0]);
  }
  /** Over an iterator read by position, the items before the end it takes to are read so. */
  override fold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    if (this.source.access === "coercible") {
      let accumulated = initial;
      const end = Math.min(this.remaining, this.source.sizeHint()[0]);
      for (let index = 0; index < end; index += 1) {
        const value = this.source.itemAt(index);
        accumulated = owning(this, () => folder(accumulated, value));
      }
      this.source.advanceBy(end);
      this.remaining -= end;
      this.drop();
      return accumulated;
    }
    const result = owning(this, () => folded(this.tryFold<A, never>(initial, (accumulated, value) => proceed(folder(accumulated, value)))));
    this.drop();
    return result;
  }
  /** As Rust's: what is past the end it takes to is skipped from the back. */
  override nextBack(): Option<T> {
    if (this.repeats) return this.next();
    if (this.remaining <= 0) return null;
    const taken = this.remaining;
    this.remaining -= 1;
    return this.source.nthBack(saturatingSub(this.source.len(stdAt(TAKE_NEXT_BACK_LEN)), taken), undefined, stdAt(TAKE_NEXT_BACK_NTH_BACK));
  }
  override nthBack(index: number, dropItem?: (value: T) => void): Option<T> {
    if (this.repeats) return this.nth(index, dropItem);
    const length = this.source.len(stdAt(TAKE_NTH_BACK_LEN));
    if (this.remaining > index) {
      const skipped = saturatingSub(length, this.remaining) + index;
      this.remaining -= index + 1;
      return this.source.nthBack(skipped, dropItem, stdAt(TAKE_NTH_BACK_NTH_BACK_ITER2));
    }
    if (length > 0) {
      const last = this.source.nthBack(length - 1, dropItem, stdAt(TAKE_NTH_BACK_NTH_BACK_ITER1));
      if (isPresent(last)) this.release(unwrapSome(last), dropItem);
    }
    return null;
  }
  override tryRfold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    if (this.repeats) return this.tryFold(initial, folder);
    if (this.remaining === 0) return proceed(initial);
    const length = this.source.len(stdAt(TAKE_TRY_RFOLD_LEN));
    if (length > this.remaining) {
      const trimmed = this.source.nthBack(length - this.remaining - 1, undefined, stdAt(TAKE_TRY_RFOLD_NTH_BACK));
      if (!isPresent(trimmed)) return proceed(initial);
      this.source.discard(unwrapSome(trimmed));
    }
    return this.source.tryRfold(initial, folder, stdAt(TAKE_TRY_RFOLD_TRY_RFOLD));
  }
  override rfold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    if (this.repeats) return this.fold(initial, folder);
    if (this.remaining === 0) {
      this.drop();
      return initial;
    }
    const length = this.source.len(stdAt(TAKE_RFOLD_LEN));
    if (length > this.remaining) {
      const trimmed = this.source.nthBack(length - this.remaining - 1, undefined, stdAt(TAKE_RFOLD_NTH_BACK));
      if (!isPresent(trimmed)) {
        this.drop();
        return initial;
      }
      this.source.discard(unwrapSome(trimmed));
    }
    return this.source.rfold(initial, folder, stdAt(TAKE_RFOLD_RFOLD));
  }
  override advanceBackBy(count: number, dropItem?: (value: T) => void): number {
    if (this.repeats) return this.advanceBy(count, dropItem);
    const trimmed = saturatingSub(this.source.len(stdAt(TAKE_ADVANCE_BACK_BY_LEN)), this.remaining);
    const wanted = saturatingAdd(trimmed, count);
    const advanced = wanted - this.source.advanceBackBy(wanted, dropItem, stdAt(TAKE_ADVANCE_BACK_BY_ADVANCE_BACK_BY)) - trimmed;
    this.remaining -= advanced;
    return count - advanced;
  }
  override discard(value: T): undefined {
    return this.source.discard(value);
  }
  override drop(): undefined {
    return this.source.drop();
  }
}

export class SkipIter<T> extends Iter<T> {
  /** `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts. */
  override get inPlace(): InPlaceSource | undefined {
    return this.source.inPlace;
  }
  constructor(
    readonly source: Iter<T>,
    public skipping: number,
    readonly dropItem?: (value: T) => void,
  ) {
    super();
  }
  /** What the source's items are dropped with: what this one is handed, or the source's own. */
  private get glue(): ((value: T) => void) | undefined {
    return this.dropItem;
  }
  override sizeHint(): [number, Option<number>] {
    const [lower, upper] = this.source.sizeHint(stdAt(SKIP_SIZE_HINT_SIZE_HINT));
    return [saturatingSub(lower, this.skipping), upper === null ? null : some(saturatingSub(unwrapSome<number>(upper), this.skipping))];
  }
  override get trustedLen(): boolean {
    return this.source.access === "coercible";
  }
  override get access(): Access {
    return this.source.access;
  }
  override get sideEffects(): boolean {
    return this.source.sideEffects;
  }
  /** As Rust's: reading the first item reads, and lets go of, each one it skips. */
  override itemAt(index: number): T {
    if (this.sideEffects && index === 0) {
      for (let skipped = 0; skipped < this.skipping; skipped += 1) {
        this.discard(this.source.itemAt(skipped));
      }
    }
    return this.source.itemAt(index + this.skipping);
  }
  next(): Option<T> {
    if (this.skipping <= 0) return this.source.next(SKIP_NEXT_NEXT);
    const skipped = this.skipping;
    this.skipping = 0;
    return this.source.nth(skipped, this.glue, stdAt(SKIP_NEXT_NTH));
  }
  override nth(index: number, dropItem?: (value: T) => void): Option<T> {
    if (this.skipping <= 0) return this.source.nth(index, dropItem, stdAt(SKIP_NTH_NTH_ITER2));
    const skipped = this.skipping;
    this.skipping = 0;
    const reached = skipped + index;
    if (reached >= USIZE_MAX) {
      const passed = this.source.nth(skipped - 1, this.glue, stdAt(SKIP_NTH_NTH_ITER3));
      if (!isPresent(passed)) return null;
      this.discard(unwrapSome(passed));
      return this.source.nth(index, dropItem, stdAt(SKIP_NTH_NTH_ITER1));
    }
    return this.source.nth(reached, this.glue, stdAt(SKIP_NTH_NTH_ITER1));
  }
  /** Steps past what it skips, as `nth(n - 1)` does at `site`: whether the source had that many. */
  private skipped(site: StdSite): boolean {
    if (this.skipping <= 0) return true;
    const passed = this.source.nth(this.skipping - 1, this.glue, stdAt(site));
    if (!isPresent(passed)) return false;
    this.discard(unwrapSome(passed));
    return true;
  }
  override count(dropItem?: (value: T) => void): number {
    if (!owning(this, () => this.skipped(SKIP_COUNT_NTH))) {
      this.drop();
      return 0;
    }
    return this.source.count(dropItem, stdAt(SKIP_COUNT_SOURCE));
  }
  override last(dropItem?: (value: T) => void): Option<T> {
    if (!owning(this, () => this.skipped(SKIP_LAST_NTH))) {
      this.drop();
      return null;
    }
    return this.source.last(dropItem, stdAt(SKIP_LAST_SOURCE));
  }
  override tryFold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    const passing = this.skipped(SKIP_TRY_FOLD_NTH);
    this.skipping = 0;
    if (!passing) return proceed(initial);
    return this.source.tryFold(initial, folder, undefined, stdAt(SKIP_TRY_FOLD_TRY_FOLD));
  }
  override fold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    if (!owning(this, () => this.skipped(SKIP_FOLD_NTH))) {
      this.drop();
      return initial;
    }
    return this.source.fold(initial, folder, undefined, stdAt(SKIP_FOLD_FOLD));
  }
  override advanceBy(count: number, dropItem?: (value: T) => void): number {
    if (this.skipping > 0 && count === 0) return 0;
    const skipped = this.skipping;
    const wanted = saturatingAdd(skipped, count);
    const left = this.source.advanceBy(wanted, dropItem ?? this.glue, stdAt(SKIP_ADVANCE_BY_ADVANCE_BY_ITER1));
    const advanced = wanted - left;
    let unmet = count - saturatingSub(advanced, skipped);
    this.skipping = saturatingSub(this.skipping, advanced);
    if (left === 0 && unmet > 0) unmet = this.source.advanceBy(unmet, dropItem, stdAt(SKIP_ADVANCE_BY_ADVANCE_BY_ITER2));
    return unmet;
  }
  override nextBack(): Option<T> {
    return this.len() > 0 ? pullBack(this.source, SKIP_NEXT_BACK_NEXT_BACK) : null;
  }
  override nthBack(index: number, dropItem?: (value: T) => void): Option<T> {
    const length = this.len();
    if (index < length) return this.source.nthBack(index, dropItem, stdAt(SKIP_NTH_BACK_NTH_BACK_ITER2));
    if (length > 0) {
      const last = this.source.nthBack(length - 1, dropItem, stdAt(SKIP_NTH_BACK_NTH_BACK_ITER1));
      if (isPresent(last)) this.release(unwrapSome(last), dropItem);
    }
    return null;
  }
  override tryRfold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    let left = this.len();
    if (left === 0) return proceed(initial);
    const flow = this.source.tryRfold<A, ControlFlow<B, A>>(initial, (accumulated, value) => {
      left -= 1;
      const result = folder(accumulated, value);
      if (left === 0) return stop(result);
      return result.tag === "Break" ? stop(result) : proceed(result[0]);
    }, stdAt(SKIP_TRY_RFOLD_TRY_RFOLD));
    return flow.tag === "Break" ? flow[0] : proceed(flow[0]);
  }
  override rfold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    const result = owning(this, () => folded(this.tryRfold<A, never>(initial, (accumulated, value) => proceed(folder(accumulated, value)))));
    this.drop();
    return result;
  }
  override advanceBackBy(count: number, dropItem?: (value: T) => void): number {
    const taken = Math.min(this.len(), count);
    if (this.source.advanceBackBy(taken, dropItem, stdAt(SKIP_ADVANCE_BACK_BY_ADVANCE_BACK_BY)) !== 0) panic("ExactSizeIterator contract violation", LITERAL, "report", stdAt(EXACT_SIZE_ADVANCE_BACK_BY));
    return count - taken;
  }
  override discard(value: T): undefined {
    if (this.dropItem === undefined) return this.source.discard(value);
    this.dropItem(value);
    return undefined;
  }
  override drop(): undefined {
    return this.source.drop();
  }
}

/** `take_while`: it stops at the first item that fails, and stays stopped. */
export class TakeWhileIter<T> extends Iter<T> {
  /** `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts. */
  override get inPlace(): InPlaceSource | undefined {
    return this.source.inPlace;
  }
  done = false;
  constructor(
    readonly source: Iter<T>,
    readonly predicate: (value: T) => boolean,
    readonly dropItem?: (value: T) => void,
  ) {
    super();
  }
  override sizeHint(): [number, Option<number>] {
    return this.done ? [0, some(0)] : [0, this.source.sizeHint(stdAt(TAKE_WHILE_SIZE_HINT_SIZE_HINT))[1]];
  }
  next(): Option<T> {
    const called = at(this.predicate, TAKE_WHILE_NEXT_CALLED);
    if (this.done) return null;
    const value = this.source.next(TAKE_WHILE_NEXT_NEXT);
    if (!isPresent(value)) return null;
    if (!lend(unwrapSome(value), (held) => this.discard(held), called)) {
      this.done = true;
      this.discard(unwrapSome(value));
      return null;
    }
    return value;
  }
  override tryFold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    const called = at(this.predicate, TAKE_WHILE_TRY_FOLD_CALLED);
    if (this.done) return proceed(initial);
    const flow = this.source.tryFold<A, ControlFlow<B, A>>(initial, (accumulated, value) => {
      if (!lend(value, (held) => this.discard(held), called)) {
        this.done = true;
        this.discard(value);
        return stop(proceed(accumulated));
      }
      const result = folder(accumulated, value);
      return result.tag === "Break" ? stop(result) : proceed(result[0]);
    }, undefined, stdAt(TAKE_WHILE_TRY_FOLD_TRY_FOLD));
    return flow.tag === "Break" ? flow[0] : proceed(flow[0]);
  }
  override fold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    return foldedThroughTryFold(this, initial, folder);
  }
  override discard(value: T): undefined {
    if (this.dropItem === undefined) return this.source.discard(value);
    this.dropItem(value);
    return undefined;
  }
  override drop(): undefined {
    return droppedWith(this.source, this.predicate);
  }
}

/** `skip_while`: its `next` is the source's `find` of the first item that fails. */
export class SkipWhileIter<T> extends Iter<T> {
  /** `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts. */
  override get inPlace(): InPlaceSource | undefined {
    return this.source.inPlace;
  }
  skipping = true;
  constructor(
    readonly source: Iter<T>,
    readonly predicate: (value: T) => boolean,
    readonly dropItem?: (value: T) => void,
  ) {
    super();
  }
  override sizeHint(): [number, Option<number>] {
    return [0, this.source.sizeHint(stdAt(SKIP_WHILE_SIZE_HINT_SIZE_HINT))[1]];
  }
  /** As Rust's: the source's `find` of the first item not skipped. */
  next(): Option<T> {
    const predicate = at(this.predicate, SKIP_WHILE_NEXT_CALLED);
    const first = (value: T): boolean => {
      if (this.skipping && predicate(value)) return false;
      this.skipping = false;
      return true;
    };
    return findOf(this.source, first, stdAt(SKIP_WHILE_NEXT_FIND), (value) => this.discard(value));
  }
  override fold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    let accumulated = initial;
    if (this.skipping) {
      const first = owning(this, () => this.next());
      if (!isPresent(first)) {
        this.drop();
        return accumulated;
      }
      const item = unwrapSome(first);
      accumulated = owning(this, () => folder(accumulated, item));
    }
    // The predicate is dropped as the fold of what it adapts returns, as Rust's goes with it.
    const resumed = accumulated;
    return withCleanup(
      () => this.source.fold(resumed, folder, undefined, stdAt(SKIP_WHILE_FOLD_FOLD)),
      () => dropClosure(this.predicate),
    );
  }
  override tryFold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    let accumulated = initial;
    if (this.skipping) {
      const first = this.next();
      if (!isPresent(first)) return proceed(accumulated);
      const flow = folder(accumulated, unwrapSome(first));
      if (flow.tag === "Break") return flow;
      accumulated = flow[0];
    }
    return this.source.tryFold(accumulated, folder, undefined, stdAt(SKIP_WHILE_TRY_FOLD_TRY_FOLD));
  }
  override discard(value: T): undefined {
    if (this.dropItem === undefined) return this.source.discard(value);
    this.dropItem(value);
    return undefined;
  }
  override drop(): undefined {
    return droppedWith(this.source, this.predicate);
  }
}

/** `map_while`: the source's items mapped until the closure gives `None`. */
export class MapWhileIter<T, U> extends Iter<U> {
  /** `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts. */
  override get inPlace(): InPlaceSource | undefined {
    return this.source.inPlace;
  }
  constructor(
    readonly source: Iter<T>,
    readonly mapper: (value: T) => Option<U>,
  ) {
    super();
  }
  override sizeHint(): [number, Option<number>] {
    return [0, this.source.sizeHint(stdAt(MAP_WHILE_SIZE_HINT_SIZE_HINT))[1]];
  }
  next(): Option<U> {
    const called = at(this.mapper, MAP_WHILE_NEXT_CALLED);
    const value = this.source.next(MAP_WHILE_NEXT_NEXT);
    return isPresent(value) ? called(unwrapSome(value)) : null;
  }
  override tryFold<A, B>(initial: A, folder: (accumulated: A, value: U) => ControlFlow<B, A>): ControlFlow<B, A> {
    const called = at(this.mapper, MAP_WHILE_TRY_FOLD_CALLED);
    const flow = this.source.tryFold<A, ControlFlow<B, A>>(initial, (accumulated, value) => {
      const mapped = called(value);
      if (!isPresent(mapped)) return stop(proceed(accumulated));
      const result = folder(accumulated, unwrapSome(mapped));
      return result.tag === "Break" ? stop(result) : proceed(result[0]);
    }, undefined, stdAt(MAP_WHILE_TRY_FOLD_TRY_FOLD));
    return flow.tag === "Break" ? flow[0] : proceed(flow[0]);
  }
  override fold<A>(initial: A, folder: (accumulated: A, value: U) => A): A {
    return foldedThroughTryFold(this, initial, folder);
  }
  override drop(): undefined {
    return droppedWith(this.source, this.mapper);
  }
}

/** `step_by`: the first item, then each `step`th after it, each reached through the source's `nth`. */
export class StepByIter<T> extends Iter<T> {
  first = true;
  constructor(
    readonly source: Iter<T>,
    readonly step: number,
    readonly dropItem?: (value: T) => void,
  ) {
    super();
  }
  /** What is left, counted as Rust's `step_by` counts it: the first item, then one in each step. */
  override sizeHint(): [number, Option<number>] {
    const count = (length: number) =>
      this.first ? (length === 0 ? 0 : 1 + Math.floor((length - 1) / this.step)) : Math.floor(length / this.step);
    const [lower, upper] = this.source.sizeHint(stdAt(STEP_BY_IMPL_SIZE_HINT_SIZE_HINT));
    return [count(lower), upper === null ? null : some(count(unwrapSome<number>(upper)))];
  }
  override get trustedLen(): boolean {
    return this.source.access === "coercible";
  }
  next(): Option<T> {
    const skipped = this.first ? 0 : this.step - 1;
    this.first = false;
    return this.source.nth(skipped, this.dropItem, stdAt(STEP_BY_IMPL_NEXT_NTH));
  }
  /**
   * As Rust's: the first item, then one `nth` of the source where the items it passes fit a
   * `usize`, and where they do not, as many as Rust's splits them into.
   */
  override nth(index: number, dropItem?: (value: T) => void): Option<T> {
    let wanted = index;
    if (this.first) {
      this.first = false;
      const first = this.source.next(STEP_BY_IMPL_NTH_NEXT);
      if (!isPresent(first)) return null;
      if (wanted === 0) return first;
      this.release(unwrapSome(first), dropItem);
      wanted -= 1;
    }
    const glue = this.dropItem ?? dropItem;
    const reached = (wanted + 1) * this.step - 1;
    if (wanted < USIZE_MAX && reached < 2 ** 53) return this.source.nth(reached, glue, stdAt(STEP_BY_IMPL_NTH_NTH_ITER1));
    const most = (1n << 64n) - 1n;
    const held = (value: bigint) => (value === most ? USIZE_MAX : Number(value));
    let count = wanted >= USIZE_MAX ? most : BigInt(wanted);
    let step = BigInt(this.step);
    if (count === most) {
      const passed = this.source.nth(this.step - 1, glue, stdAt(STEP_BY_IMPL_NTH_NTH_ITER2));
      if (!isPresent(passed)) return null;
      this.release(unwrapSome(passed), glue);
    } else {
      count += 1n;
    }
    for (;;) {
      const product = count * step;
      if (product <= most) return this.source.nth(held(product - 1n), glue, stdAt(STEP_BY_IMPL_NTH_NTH_ITER1));
      const countParts = most / count;
      const stepParts = most / step;
      const byCount = countParts * count;
      const byStep = stepParts * step;
      let passing: bigint;
      if (byCount > byStep) {
        step -= countParts;
        passing = byCount;
      } else {
        count -= stepParts;
        passing = byStep;
      }
      const passed = this.source.nth(held(passing - 1n), glue, stdAt(STEP_BY_IMPL_NTH_NTH_ITER3));
      if (!isPresent(passed)) return null;
      this.release(unwrapSome(passed), glue);
    }
  }
  override tryFold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    let accumulated = initial;
    if (this.first) {
      this.first = false;
      const first = this.source.next(STEP_BY_IMPL_TRY_FOLD_NEXT);
      if (!isPresent(first)) return proceed(accumulated);
      const flow = folder(accumulated, unwrapSome(first));
      if (flow.tag === "Break") return flow;
      accumulated = flow[0];
    }
    return new FromFnIter(() => this.source.nth(this.step - 1, this.dropItem, stdAt(STEP_BY_IMPL_TRY_FOLD_NTH))).tryFold(accumulated, folder);
  }
  override fold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    let accumulated = initial;
    if (this.first) {
      this.first = false;
      const first = owning(this, () => this.source.next(STEP_BY_IMPL_FOLD_NEXT));
      if (!isPresent(first)) {
        this.drop();
        return accumulated;
      }
      const item = unwrapSome(first);
      accumulated = owning(this, () => folder(accumulated, item));
    }
    const result = owning(this, () => new FromFnIter(() => this.source.nth(this.step - 1, this.dropItem, stdAt(STEP_BY_IMPL_FOLD_NTH))).fold(accumulated, folder));
    this.drop();
    return result;
  }
  /** Where the source's last item it gives is, from the back. */
  private backIndex(): number {
    const remainder = this.source.len(stdAt(STEP_BY_NEXT_BACK_INDEX_LEN)) % this.step;
    if (this.first) return remainder === 0 ? this.step - 1 : remainder - 1;
    return remainder;
  }
  override nextBack(): Option<T> {
    return this.source.nthBack(this.backIndex(), this.dropItem, stdAt(STEP_BY_BACK_IMPL_NEXT_BACK_NTH_BACK));
  }
  override nthBack(index: number, dropItem?: (value: T) => void): Option<T> {
    const skipped = Math.min(saturatingAdd(index * this.step, this.backIndex()), USIZE_MAX);
    return this.source.nthBack(skipped, this.dropItem ?? dropItem, stdAt(STEP_BY_BACK_IMPL_NTH_BACK_NTH_BACK));
  }
  override tryRfold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    const last = this.nextBack();
    if (!isPresent(last)) return proceed(initial);
    const flow = folder(initial, unwrapSome(last));
    if (flow.tag === "Break") return flow;
    return new FromFnIter(() => this.source.nthBack(this.step - 1, this.dropItem, stdAt(STEP_BY_BACK_IMPL_TRY_RFOLD_NTH_BACK))).tryFold(flow[0], folder);
  }
  override rfold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    const last = owning(this, () => this.nextBack());
    if (!isPresent(last)) {
      this.drop();
      return initial;
    }
    const item = unwrapSome(last);
    const accumulated = owning(this, () => folder(initial, item));
    const result = owning(this, () => new FromFnIter(() => this.source.nthBack(this.step - 1, this.dropItem, stdAt(STEP_BY_BACK_IMPL_RFOLD_NTH_BACK))).fold(accumulated, folder));
    this.drop();
    return result;
  }
  override discard(value: T): undefined {
    if (this.dropItem === undefined) return this.source.discard(value);
    this.dropItem(value);
    return undefined;
  }
  override drop(): undefined {
    return this.source.drop();
  }
}

/** `rev`: each method of the source from its other end. */
export class RevIter<T> extends Iter<T> {
  constructor(readonly source: Iter<T> & DoubleEndedIter<T>) {
    super();
  }
  next(): Option<T> {
    return this.source.nextBack(REV_NEXT_NEXT_BACK);
  }
  override nextBack(): Option<T> {
    return this.source.next(REV_NEXT_BACK_NEXT);
  }
  override sizeHint(): [number, Option<number>] {
    return this.source.sizeHint(stdAt(REV_SIZE_HINT_SIZE_HINT));
  }
  override len(): number {
    return this.source.len(stdAt(REV_LEN_LEN));
  }
  override isEmpty(): boolean {
    return this.source.isEmpty(stdAt(REV_IS_EMPTY_IS_EMPTY));
  }
  /** As Rust's: `find` is the source's `rfind`, which Rust's `Rev` overrides its own with. */
  override ownFind(predicate: (value: T) => boolean): Option<T> {
    return rfindOf(this.source, predicate, stdAt(REV_FIND_RFIND), (value) => this.source.release(value));
  }
  /** As Rust's: `rfind` is the source's `find`. */
  override ownRfind(predicate: (value: T) => boolean): Option<T> {
    return findOf(this.source, predicate, stdAt(REV_RFIND_FIND), (value) => this.source.release(value));
  }
  override get trustedLen(): boolean {
    return this.source.trustedLen;
  }
  override advanceBy(count: number, dropItem?: (value: T) => void): number {
    return this.source.advanceBackBy(count, dropItem, stdAt(REV_ADVANCE_BY_ADVANCE_BACK_BY));
  }
  override advanceBackBy(count: number, dropItem?: (value: T) => void): number {
    return this.source.advanceBy(count, dropItem, stdAt(REV_ADVANCE_BACK_BY_ADVANCE_BY));
  }
  override nth(index: number, dropItem?: (value: T) => void): Option<T> {
    return this.source.nthBack(index, dropItem, stdAt(REV_NTH_NTH_BACK));
  }
  override nthBack(index: number, dropItem?: (value: T) => void): Option<T> {
    return this.source.nth(index, dropItem, stdAt(REV_NTH_BACK_NTH));
  }
  override fold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    return this.source.rfold(initial, folder, stdAt(REV_FOLD_RFOLD));
  }
  override rfold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    return this.source.fold(initial, folder, undefined, stdAt(REV_RFOLD_FOLD));
  }
  override tryFold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    return this.source.tryRfold(initial, folder, stdAt(REV_TRY_FOLD_TRY_RFOLD));
  }
  override tryRfold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    return this.source.tryFold(initial, folder, undefined, stdAt(REV_TRY_RFOLD_TRY_FOLD));
  }
  override discard(value: T): undefined {
    return this.source.discard(value);
  }
  override drop(): undefined {
    return this.source.drop();
  }
}

/**
 * What `flatten` and `flat_map` share, as Rust's `FlattenCompat`: a source that is fused, each
 * of its items made an iterator by `into`, and the inner iterators at the front and the back,
 * each dropped once it ends. What each item holds (`holds`) chooses its hint, and an item that
 * holds at most one is read without holding its inner iterator.
 */
export class Flattening<S, T, Source extends Iter<S> = Iter<S>> extends Iter<T> {
  front: Iter<T> | null = null;
  back: Iter<T> | null = null;
  constructor(
    public source: Source | null,
    /** Whether the source is dropped once it ends, as `Fuse` drops one that is not `FusedIterator`. */
    readonly end: FuseEnd,
    readonly into: (value: S) => Iterable<T>,
    readonly dropInner?: (value: T) => void,
    readonly holds: Holds = { kind: "many" },
  ) {
    super();
  }
  private get oneShot(): boolean {
    return this.holds.kind === "atMostOne";
  }
  /**
   * Where Rust's `Fuse` calls the source: of its impl for a source Rust knows to be fused, or the
   * other. A `flat_map`'s source is its `Map`, which hands its own sites to what it maps.
   */
  private fuseSite(fused: StdSite, other: StdSite): StdSite {
    return this.end === "keeps" ? fused : other;
  }
  /** An item of the source made an iterator. */
  private inner(value: S): Iter<T> {
    return from(this.into(value), this.dropInner);
  }
  /** The only item an item of the source holds, where it holds one; the iterator it was made into is let go of after. */
  private only(value: S): Option<T> {
    const iterator = this.inner(value);
    const item = iterator.next();
    iterator.drop();
    return item;
  }
  /** The source's next item, through its fuse. */
  private pull(back: boolean): Option<S> {
    if (this.source === null) return null;
    const value = back
      ? pullBack(this.source, this.fuseSite(FUSED_IMPL_NEXT_BACK_NEXT_BACK, FUSE_IMPL_NEXT_BACK_NEXT_BACK))
      : this.source.next(this.fuseSite(FUSED_IMPL_NEXT_NEXT, FN_SHIM_NEXT));
    if (isPresent(value) || this.end === "keeps") return value;
    const ended = this.source;
    this.source = null;
    // The fuse drops what it holds, the closure each item is made iterable by with it.
    droppedWith(ended, this.into);
    return value;
  }
  /**
   * The next item of the inner iterator at the front or the back, from its front or its back; it
   * is dropped once it ends. Rust steps one from the front through `Iterator::next`'s shim.
   */
  private stepInner(slot: "front" | "back", fromBack: boolean): Option<T> {
    const iterator = this[slot];
    if (iterator === null) return null;
    const back = slot === "back" ? FLATTEN_COMPAT_NEXT_BACK_NEXT_BACK_B1 : FLATTEN_COMPAT_NEXT_BACK_NEXT_BACK_F2;
    const value = fromBack ? pullBack(iterator, back) : iterator.next(FN_SHIM_NEXT);
    if (isPresent(value)) return value;
    this[slot] = null;
    iterator.drop();
    return value;
  }
  override sizeHint(): [number, Option<number>] {
    const [sourceLower, sourceUpper] = this.source?.sizeHint(stdAt(FUSE_SIZE_HINT_SIZE_HINT)) ?? [0, some(0)];
    if (this.holds.kind === "atMostOne") {
      if (this.holds.size === 0) return [0, some(0)];
      if (this.holds.size === 1) return [sourceLower, sourceUpper];
      return [0, sourceUpper];
    }
    // Rust reads each through `U::size_hint`, called by its shim.
    const [frontLower, frontUpper] = this.front?.sizeHint(stdAt(FN_SHIM_SIZE_HINT)) ?? [0, some(0)];
    const [backLower, backUpper] = this.back?.sizeHint(stdAt(FN_SHIM_SIZE_HINT)) ?? [0, some(0)];
    const lower = saturatingAdd(frontLower, backLower);
    const inner = frontUpper === null || backUpper === null
      ? null
      : checkedAdd(unwrapSome<number>(frontUpper), unwrapSome<number>(backUpper));
    if (this.holds.kind === "fixed") {
      const fixed = this.holds.size;
      const upper = inner === null || sourceUpper === null
        ? null
        : checkedAdd(unwrapSome<number>(inner), fixed * unwrapSome<number>(sourceUpper));
      return [saturatingAdd(Math.min(sourceLower * fixed, USIZE_MAX), lower), upper];
    }
    const sourceEmpty = sourceLower === 0 && sourceUpper !== null && unwrapSome<number>(sourceUpper) === 0;
    return [lower, sourceEmpty ? inner : null];
  }
  override get trustedLen(): boolean {
    const arrays = this.holds.kind === "fixed" || (this.holds.kind === "atMostOne" && this.holds.size !== undefined);
    return arrays && (this.source?.trustedLen ?? true);
  }
  next(): Option<T> {
    if (this.oneShot) {
      while (true) {
        const value = this.pull(false);
        if (!isPresent(value)) return null;
        const item = this.only(unwrapSome(value));
        if (isPresent(item)) return item;
      }
    }
    while (true) {
      const value = this.stepInner("front", false);
      if (isPresent(value)) return value;
      const next = this.pull(false);
      if (!isPresent(next)) return this.stepInner("back", false);
      this.front = this.inner(unwrapSome(next));
    }
  }
  override nextBack(): Option<T> {
    if (this.oneShot) {
      while (true) {
        const value = this.pull(true);
        if (!isPresent(value)) return null;
        const item = this.only(unwrapSome(value));
        if (isPresent(item)) return item;
      }
    }
    while (true) {
      const value = this.stepInner("back", true);
      if (isPresent(value)) return value;
      const next = this.pull(true);
      if (!isPresent(next)) return this.stepInner("front", true);
      this.back = this.inner(unwrapSome(next));
    }
  }
  /** `iter_try_fold`: `step` of each inner iterator, from the front. */
  private innerTryFold<A, B>(initial: A, step: (accumulated: A, iterator: Iter<T>) => ControlFlow<B, A>): ControlFlow<B, A> {
    let accumulated = initial;
    if (this.front !== null) {
      const flow = step(accumulated, this.front);
      if (flow.tag === "Break") return flow;
      accumulated = flow[0];
    }
    this.dropFront();
    if (this.source !== null) {
      const flow = this.source.tryFold<A, B>(accumulated, (folding, value) => {
        const iterator = this.inner(value);
        this.front = iterator;
        return step(folding, iterator);
      }, undefined, stdAt(this.fuseSite(FUSED_IMPL_TRY_FOLD_TRY_FOLD, FUSE_IMPL_TRY_FOLD_TRY_FOLD)));
      if (flow.tag === "Break") return flow;
      accumulated = flow[0];
    }
    this.dropFront();
    if (this.back !== null) {
      const flow = step(accumulated, this.back);
      if (flow.tag === "Break") return flow;
      accumulated = flow[0];
    }
    this.dropBack();
    return proceed(accumulated);
  }
  private innerTryRfold<A, B>(initial: A, step: (accumulated: A, iterator: Iter<T>) => ControlFlow<B, A>): ControlFlow<B, A> {
    let accumulated = initial;
    if (this.back !== null) {
      const flow = step(accumulated, this.back);
      if (flow.tag === "Break") return flow;
      accumulated = flow[0];
    }
    this.dropBack();
    if (this.source !== null) {
      const flow = this.source.tryRfold<A, B>(accumulated, (folding, value) => {
        const iterator = this.inner(value);
        this.back = iterator;
        return step(folding, iterator);
      }, stdAt(this.fuseSite(FUSED_IMPL_TRY_RFOLD_TRY_RFOLD, FUSE_IMPL_TRY_RFOLD_TRY_RFOLD)));
      if (flow.tag === "Break") return flow;
      accumulated = flow[0];
    }
    this.dropBack();
    if (this.front !== null) {
      const flow = step(accumulated, this.front);
      if (flow.tag === "Break") return flow;
      accumulated = flow[0];
    }
    this.dropFront();
    return proceed(accumulated);
  }
  private dropFront(): void {
    const held = this.front;
    this.front = null;
    held?.drop();
  }
  private dropBack(): void {
    const held = this.back;
    this.back = null;
    held?.drop();
  }
  /** `iter_fold`: `step` of each inner iterator, the one at the front first, each taken by value. */
  private innerFold<A>(initial: A, step: (accumulated: A, iterator: Iter<T>) => A): A {
    let accumulated = initial;
    const front = this.front;
    this.front = null;
    if (front !== null) accumulated = owning(this, () => step(accumulated, front));
    const source = this.source;
    this.source = null;
    // The closure each item is made iterable by goes with the fold of what it adapts.
    if (source !== null) {
      const before = accumulated;
      accumulated = owning(this, () =>
        withCleanup(
          () => source.fold(before, (folding, value) => step(folding, this.inner(value)), undefined, stdAt(FUSE_FOLD_FOLD)),
          () => dropClosure(this.into),
        ));
    }
    const back = this.back;
    this.back = null;
    if (back !== null) accumulated = step(accumulated, back);
    return accumulated;
  }
  private innerRfold<A>(initial: A, step: (accumulated: A, iterator: Iter<T>) => A): A {
    let accumulated = initial;
    const back = this.back;
    this.back = null;
    if (back !== null) accumulated = owning(this, () => step(accumulated, back));
    const source = this.source;
    this.source = null;
    if (source !== null) {
      const before = accumulated;
      accumulated = owning(this, () =>
        withCleanup(
          () => source.rfold(before, (folding, value) => step(folding, this.inner(value)), stdAt(FUSE_RFOLD_RFOLD)),
          () => dropClosure(this.into),
        ));
    }
    const front = this.front;
    this.front = null;
    if (front !== null) accumulated = step(accumulated, front);
    return accumulated;
  }
  override tryFold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    if (this.oneShot) {
      if (this.source === null) return proceed(initial);
      return this.source.tryFold(initial, (accumulated, value) => {
        const item = this.only(value);
        return isPresent(item) ? folder(accumulated, unwrapSome(item)) : proceed(accumulated);
      }, undefined, stdAt(this.fuseSite(FUSED_IMPL_TRY_FOLD_TRY_FOLD, FUSE_IMPL_TRY_FOLD_TRY_FOLD)));
    }
    return this.innerTryFold(initial, (accumulated, iterator) => iterator.tryFold(accumulated, folder, undefined, stdAt(FLATTEN_COMPAT_TRY_FOLD_TRY_FOLD)));
  }
  override tryRfold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    if (this.oneShot) {
      if (this.source === null) return proceed(initial);
      return this.source.tryRfold(initial, (accumulated, value) => {
        const item = this.only(value);
        return isPresent(item) ? folder(accumulated, unwrapSome(item)) : proceed(accumulated);
      }, stdAt(this.fuseSite(FUSED_IMPL_TRY_RFOLD_TRY_RFOLD, FUSE_IMPL_TRY_RFOLD_TRY_RFOLD)));
    }
    return this.innerTryRfold(initial, (accumulated, iterator) => iterator.tryRfold(accumulated, folder, stdAt(FLATTEN_COMPAT_TRY_RFOLD_TRY_RFOLD)));
  }
  override fold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    if (this.oneShot) {
      const source = this.source;
      this.source = null;
      if (source === null) return initial;
      return withCleanup(
        () =>
          source.fold(initial, (accumulated, value) => {
            const item = this.only(value);
            return isPresent(item) ? folder(accumulated, unwrapSome(item)) : accumulated;
          }, undefined, stdAt(FUSE_FOLD_FOLD)),
        () => dropClosure(this.into),
      );
    }
    return this.innerFold(initial, (accumulated, iterator) => iterator.fold(accumulated, folder, undefined, stdAt(FLATTEN_COMPAT_FOLD_FOLD)));
  }
  override rfold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    if (this.oneShot) {
      const source = this.source;
      this.source = null;
      if (source === null) return initial;
      return withCleanup(
        () =>
          source.rfold(initial, (accumulated, value) => {
            const item = this.only(value);
            return isPresent(item) ? folder(accumulated, unwrapSome(item)) : accumulated;
          }, stdAt(FUSE_RFOLD_RFOLD)),
        () => dropClosure(this.into),
      );
    }
    return this.innerRfold(initial, (accumulated, iterator) => iterator.rfold(accumulated, folder, stdAt(FLATTEN_COMPAT_RFOLD_RFOLD)));
  }
  override advanceBy(count: number, dropItem?: (value: T) => void): number {
    if (this.oneShot) {
      if (this.source === null) return count;
      // As Rust's: advancing by none advances the source by none.
      if (count === 0) return this.source.advanceBy(0, undefined, stdAt(this.fuseSite(FUSED_IMPL_ADVANCE_BY_ADVANCE_BY, FUSE_IMPL_ADVANCE_BY_ADVANCE_BY)));
      const flow = this.source.tryFold<number, undefined>(count, (left, value) => {
        const item = this.only(value);
        if (!isPresent(item)) return proceed(left);
        this.release(unwrapSome(item), dropItem);
        return left === 1 ? stop(undefined) : proceed(left - 1);
      }, undefined, stdAt(this.fuseSite(FUSED_IMPL_TRY_FOLD_TRY_FOLD, FUSE_IMPL_TRY_FOLD_TRY_FOLD)));
      return flow.tag === "Break" ? 0 : flow[0];
    }
    const flow = this.innerTryFold<number, undefined>(count, (left, iterator) => {
      const remaining = iterator.advanceBy(left, dropItem, stdAt(FLATTEN_COMPAT_ADVANCE_BY_ADVANCE_BY));
      return remaining === 0 ? stop(undefined) : proceed(remaining);
    });
    return flow.tag === "Break" ? 0 : flow[0];
  }
  override advanceBackBy(count: number, dropItem?: (value: T) => void): number {
    if (this.oneShot) {
      if (this.source === null) return count;
      // Rust advances the source by none, which `Fuse`'s default `advance_back_by` does at once.
      if (count === 0) return 0;
      const flow = this.source.tryRfold<number, undefined>(count, (left, value) => {
        const item = this.only(value);
        if (!isPresent(item)) return proceed(left);
        this.release(unwrapSome(item), dropItem);
        return left === 1 ? stop(undefined) : proceed(left - 1);
      }, stdAt(this.fuseSite(FUSED_IMPL_TRY_RFOLD_TRY_RFOLD, FUSE_IMPL_TRY_RFOLD_TRY_RFOLD)));
      return flow.tag === "Break" ? 0 : flow[0];
    }
    const flow = this.innerTryRfold<number, undefined>(count, (left, iterator) => {
      const remaining = iterator.advanceBackBy(left, dropItem, stdAt(FLATTEN_COMPAT_ADVANCE_BACK_BY_ADVANCE_BACK_BY));
      return remaining === 0 ? stop(undefined) : proceed(remaining);
    });
    return flow.tag === "Break" ? 0 : flow[0];
  }
  override count(dropItem?: (value: T) => void): number {
    if (this.oneShot) {
      const source = this.source;
      this.source = null;
      if (source === null) return 0;
      return source.fold(0, (counted, value) => {
        const item = this.only(value);
        if (!isPresent(item)) return counted;
        this.release(unwrapSome(item), dropItem);
        return counted + 1;
      }, undefined, stdAt(FUSE_FOLD_FOLD));
    }
    return this.innerFold(0, (counted, iterator) => counted + iterator.count(dropItem, stdAt(FLATTEN_COUNT_INNER)));
  }
  override last(dropItem?: (value: T) => void): Option<T> {
    const keep = (previous: Option<T>, latest: Option<T>): Option<T> => {
      if (!isPresent(latest)) return previous;
      if (isPresent(previous)) this.release(unwrapSome(previous), dropItem);
      return latest;
    };
    if (this.oneShot) {
      const source = this.source;
      this.source = null;
      if (source === null) return null;
      return source.fold<Option<T>>(null, (previous, value) => keep(previous, this.only(value)), undefined, stdAt(FUSE_FOLD_FOLD));
    }
    return this.innerFold<Option<T>>(null, (previous, iterator) => keep(previous, iterator.last(dropItem, stdAt(FLATTEN_LAST_INNER))));
  }
  override drop(): undefined {
    const outer = this.source;
    withCleanup(
      () => (outer === null ? dropClosure(this.into) : droppedWith(outer, this.into)),
      () => withCleanup(() => this.front?.drop(), () => this.back?.drop()),
    );
    return undefined;
  }
}

/** `flatten`: each item made an iterator by `into`, the identity where it already is one. */
export class FlattenIter<S, T> extends Flattening<S, T> {}

/**
 * `flat_map`: `flatten` of the program's closure mapped over the source, as Rust's is, and what
 * the closure gives made an iterator by `into`.
 */
export class FlatMapIter<T, V, U> extends Flattening<V, U, MapIter<T, V>> {}

/** `scan`: the source's items mapped by a closure that holds the state, until it gives `None`. */
export class ScanIter<T, S, U, B> extends Iter<U> {
  /** `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts. */
  override get inPlace(): InPlaceSource | undefined {
    return this.source.inPlace;
  }
  readonly state: Ref<S>;
  constructor(
    readonly source: Iter<T>,
    state: S,
    readonly mapper: (state: B, value: T) => Option<U>,
    readonly borrow: (state: Ref<S>) => B,
    /** The glue of the state, which the adapter owns and drops after what it adapts. */
    readonly dropState?: (state: S) => void,
  ) {
    super();
    this.state = cell(state);
  }
  override sizeHint(): [number, Option<number>] {
    return [0, this.source.sizeHint(stdAt(SCAN_SIZE_HINT_SIZE_HINT))[1]];
  }
  next(): Option<U> {
    const called = at(this.mapper, SCAN_NEXT_CALLED);
    const value = this.source.next(SCAN_NEXT_NEXT);
    if (!isPresent(value)) return null;
    return called(this.borrow(this.state), unwrapSome(value));
  }
  override tryFold<A, B>(initial: A, folder: (accumulated: A, value: U) => ControlFlow<B, A>): ControlFlow<B, A> {
    const called = at(this.mapper, SCAN_TRY_FOLD_CALLED);
    const flow = this.source.tryFold<A, ControlFlow<B, A>>(initial, (accumulated, value) => {
      const mapped = called(this.borrow(this.state), value);
      if (!isPresent(mapped)) return stop(proceed(accumulated));
      const result = folder(accumulated, unwrapSome(mapped));
      return result.tag === "Break" ? stop(result) : proceed(result[0]);
    }, undefined, stdAt(SCAN_TRY_FOLD_TRY_FOLD));
    return flow.tag === "Break" ? flow[0] : proceed(flow[0]);
  }
  override fold<A>(initial: A, folder: (accumulated: A, value: U) => A): A {
    return foldedThroughTryFold(this, initial, folder);
  }
  override drop(): undefined {
    return withCleanup(
      () => droppedWith(this.source, this.mapper),
      () => this.dropState?.(this.state.v),
    );
  }
}

export class InspectIter<T> extends Iter<T> {
  /** `InPlaceIterable`: a `collect` of it may reuse the buffer of the vector it adapts. */
  override get inPlace(): InPlaceSource | undefined {
    return this.source.inPlace;
  }
  constructor(
    readonly source: Iter<T>,
    readonly inspector: (value: T) => void,
  ) {
    super();
  }
  /** Hands the item to `inspector`, the closure as a method calls it, which a panic of it drops. */
  private inspected(value: T, inspector: (value: T) => void): T {
    lend(value, (held) => this.discard(held), inspector);
    return value;
  }
  next(): Option<T> {
    const inspector = at(this.inspector, INSPECT_NEXT_CALLED);
    const value = this.source.next(INSPECT_NEXT_NEXT);
    if (isPresent(value)) this.inspected(unwrapSome(value), inspector);
    return value;
  }
  override nextBack(): Option<T> {
    const inspector = at(this.inspector, INSPECT_NEXT_BACK_CALLED);
    const value = pullBack(this.source, INSPECT_NEXT_BACK_NEXT_BACK);
    if (isPresent(value)) this.inspected(unwrapSome(value), inspector);
    return value;
  }
  override sizeHint(): [number, Option<number>] {
    return this.source.sizeHint(stdAt(INSPECT_SIZE_HINT_SIZE_HINT));
  }
  override len(): number {
    return this.source.len(stdAt(INSPECT_LEN_LEN));
  }
  override isEmpty(): boolean {
    return this.source.isEmpty(stdAt(INSPECT_IS_EMPTY_IS_EMPTY));
  }
  override fold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    const inspector = at(this.inspector, INSPECT_FOLD_CALLED);
    // Rust moves the closure into the fold, which drops it once the fold returns.
    return withCleanup(
      () =>
        this.source.fold(initial, (accumulated, value) => folder(accumulated, this.inspected(value, inspector)), undefined, stdAt(INSPECT_FOLD_FOLD)),
      () => dropClosure(this.inspector),
    );
  }
  override rfold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    const inspector = at(this.inspector, INSPECT_RFOLD_CALLED);
    // Rust moves the closure into the fold, which drops it once the fold returns.
    return withCleanup(
      () =>
        this.source.rfold(initial, (accumulated, value) => folder(accumulated, this.inspected(value, inspector)), stdAt(INSPECT_RFOLD_RFOLD)),
      () => dropClosure(this.inspector),
    );
  }
  override tryFold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    const inspector = at(this.inspector, INSPECT_TRY_FOLD_CALLED);
    return this.source.tryFold(initial, (accumulated, value) => folder(accumulated, this.inspected(value, inspector)), undefined, stdAt(INSPECT_TRY_FOLD_TRY_FOLD));
  }
  override tryRfold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    const inspector = at(this.inspector, INSPECT_TRY_RFOLD_CALLED);
    return this.source.tryRfold(initial, (accumulated, value) => folder(accumulated, this.inspected(value, inspector)), stdAt(INSPECT_TRY_RFOLD_TRY_RFOLD));
  }
  override discard(value: T): undefined {
    return this.source.discard(value);
  }
  override drop(): undefined {
    return droppedWith(this.source, this.inspector);
  }
}

/**
 * What `fuse` does once its iterator ends: an iterator Rust knows to be fused it keeps and asks
 * again, any other it drops then.
 */
export type FuseEnd = "drops" | "keeps";

export class FuseIter<T> extends Iter<T> {
  readonly trusted: boolean;
  readonly reading: Access;
  readonly effects: boolean;
  constructor(
    public source: Iter<T> | null,
    readonly end: FuseEnd,
    /** What it knows of its source's type, which a clone or a copy of one that ended still knows. */
    known?: { readonly trusted: boolean; readonly reading: Access; readonly effects: boolean },
  ) {
    super();
    this.trusted = known?.trusted ?? source?.trustedLen ?? true;
    this.reading = known?.reading ?? source?.access ?? "sequential";
    this.effects = known?.effects ?? source?.sideEffects ?? false;
  }
  /** Lets go of the source, which has ended, unless Rust knows it to be fused. */
  private ended(): void {
    if (this.end === "keeps" || this.source === null) return;
    const ended = this.source;
    this.source = null;
    ended.drop();
  }
  /** `and_then_or_clear`: what `step` gives of the source, which goes once it gives nothing. */
  private stepped(step: (source: Iter<T>) => Option<T>): Option<T> {
    if (this.source === null) return null;
    const value = step(this.source);
    if (!isPresent(value)) this.ended();
    return value;
  }
  /** Of Rust's two impls, the one for a source Rust knows to be fused, or the other. */
  private site(fused: StdSite, other: StdSite): StdSite {
    return this.end === "keeps" ? fused : other;
  }
  next(): Option<T> {
    // The other impl hands `Iterator::next` to `and_then_or_clear`, which calls it through its shim.
    return this.stepped((source) => source.next(this.site(FUSED_IMPL_NEXT_NEXT, FN_SHIM_NEXT)));
  }
  override nextBack(): Option<T> {
    return this.stepped((source) => pullBack(source, this.site(FUSED_IMPL_NEXT_BACK_NEXT_BACK, FUSE_IMPL_NEXT_BACK_NEXT_BACK)));
  }
  override nth(index: number, dropItem?: (value: T) => void): Option<T> {
    return this.stepped((source) => source.nth(index, dropItem, stdAt(this.site(FUSED_IMPL_NTH_NTH, FUSE_IMPL_NTH_NTH))));
  }
  override nthBack(index: number, dropItem?: (value: T) => void): Option<T> {
    return this.stepped((source) => source.nthBack(index, dropItem, stdAt(this.site(FUSED_IMPL_NTH_BACK_NTH_BACK, FUSE_IMPL_NTH_BACK_NTH_BACK))));
  }
  /** As Rust's: the source's `find`, which Rust's `Fuse` overrides its own with. */
  override ownFind(predicate: (value: T) => boolean): Option<T> {
    return this.stepped((source) =>
      findOf(source, predicate, stdAt(this.site(FUSED_IMPL_FIND_FIND, FUSE_IMPL_FIND_FIND)), (value) => source.release(value)));
  }
  /** As Rust's: the source's `rfind`, the same. */
  override ownRfind(predicate: (value: T) => boolean): Option<T> {
    return this.stepped((source) =>
      rfindOf(source, predicate, stdAt(this.site(FUSED_IMPL_RFIND_RFIND, FUSE_IMPL_RFIND_RFIND)), (value) => source.release(value)));
  }
  override advanceBy(count: number, dropItem?: (value: T) => void): number {
    if (this.source === null) return count;
    const left = this.source.advanceBy(count, dropItem, stdAt(this.site(FUSED_IMPL_ADVANCE_BY_ADVANCE_BY, FUSE_IMPL_ADVANCE_BY_ADVANCE_BY)));
    if (left !== 0) this.ended();
    return left;
  }
  override sizeHint(): [number, Option<number>] {
    return this.source === null ? [0, some(0)] : this.source.sizeHint(stdAt(FUSE_SIZE_HINT_SIZE_HINT));
  }
  override len(): number {
    return this.source === null ? 0 : this.source.len(stdAt(FUSE_LEN_LEN));
  }
  override isEmpty(): boolean {
    return this.source === null ? true : this.source.isEmpty(stdAt(FUSE_IS_EMPTY_IS_EMPTY));
  }
  override get trustedLen(): boolean {
    return this.trusted;
  }
  override get access(): Access {
    return this.reading;
  }
  override get sideEffects(): boolean {
    return this.effects;
  }
  override itemAt(index: number): T {
    if (this.source === null) throw new TypeError("an item read by position of an ended fuse");
    return this.source.itemAt(index);
  }
  override count(dropItem?: (value: T) => void): number {
    return this.source === null ? 0 : this.source.count(dropItem, stdAt(FUSE_COUNT_SOURCE));
  }
  override last(dropItem?: (value: T) => void): Option<T> {
    return this.source === null ? null : this.source.last(dropItem, stdAt(FUSE_LAST_SOURCE));
  }
  override fold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    return this.source === null ? initial : this.source.fold(initial, folder, undefined, stdAt(FUSE_FOLD_FOLD));
  }
  override rfold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    return this.source === null ? initial : this.source.rfold(initial, folder, stdAt(FUSE_RFOLD_RFOLD));
  }
  override tryFold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    if (this.source === null) return proceed(initial);
    const flow = this.source.tryFold(initial, folder, undefined, stdAt(this.site(FUSED_IMPL_TRY_FOLD_TRY_FOLD, FUSE_IMPL_TRY_FOLD_TRY_FOLD)));
    if (flow.tag === "Continue") this.ended();
    return flow;
  }
  override tryRfold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    if (this.source === null) return proceed(initial);
    const flow = this.source.tryRfold(initial, folder, stdAt(this.site(FUSED_IMPL_TRY_RFOLD_TRY_RFOLD, FUSE_IMPL_TRY_RFOLD_TRY_RFOLD)));
    if (flow.tag === "Continue") this.ended();
    return flow;
  }
  override discard(value: T): undefined {
    return this.source?.discard(value);
  }
  override drop(): undefined {
    return this.source?.drop();
  }
}

/**
 * Rust's `Cycle`: a clone of the iterator as it was made, and a clone of that run again each
 * time the one it runs ends.
 */
export class CycleIter<T> extends Iter<T> {
  constructor(
    readonly original: Iter<T>,
    public running: Iter<T>,
    /** The record of `Clone` of the iterator's type. */
    readonly cloneIterator: Clone<Iter<T>>,
  ) {
    super();
  }
  override sizeHint(): [number, Option<number>] {
    const [lower, upper] = this.original.sizeHint(stdAt(CYCLE_SIZE_HINT_SIZE_HINT));
    if (lower !== 0) return [USIZE_MAX, null];
    return upper !== null && unwrapSome<number>(upper) === 0 ? [0, some(0)] : [0, null];
  }
  private restart(at: Location): undefined {
    const ended = this.running;
    this.running = this.cloneIterator.clone(this.original, at);
    ended.drop();
  }
  next(): Option<T> {
    const value = this.running.next(CYCLE_NEXT_NEXT_ITER1);
    if (isPresent(value)) return value;
    this.restart(stdAt(CYCLE_NEXT_CLONE));
    return this.running.next(CYCLE_NEXT_NEXT_ITER2);
  }
  override tryFold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    let flow = this.running.tryFold(initial, folder, undefined, stdAt(CYCLE_TRY_FOLD_TRY_FOLD_ITER1));
    if (flow.tag === "Break") return flow;
    this.restart(stdAt(CYCLE_TRY_FOLD_CLONE));
    let empty = true;
    flow = this.running.tryFold(flow[0], (accumulated, value) => {
      empty = false;
      return folder(accumulated, value);
    }, undefined, stdAt(CYCLE_TRY_FOLD_TRY_FOLD_ITER2));
    if (flow.tag === "Break" || empty) return flow;
    for (;;) {
      this.restart(stdAt(CYCLE_TRY_FOLD_CLONE));
      flow = this.running.tryFold(flow[0], folder, undefined, stdAt(CYCLE_TRY_FOLD_TRY_FOLD_ITER3));
      if (flow.tag === "Break") return flow;
    }
  }
  override advanceBy(count: number, dropItem?: (value: T) => void): number {
    let left = this.running.advanceBy(count, dropItem, stdAt(CYCLE_ADVANCE_BY_ADVANCE_BY_ITER1));
    while (left > 0) {
      this.restart(stdAt(CYCLE_ADVANCE_BY_CLONE));
      const rest = this.running.advanceBy(left, dropItem, stdAt(CYCLE_ADVANCE_BY_ADVANCE_BY_ITER2));
      if (rest === 0 || rest === left) return rest;
      left = rest;
    }
    return left;
  }
  override discard(value: T): undefined {
    return this.running.discard(value);
  }
  override drop(): undefined {
    this.original.drop();
    return this.running.drop();
  }
}

export class Peekable<T> extends Iter<T> {
  cached: Option<T> = null;
  hasCached = false;
  constructor(
    readonly source: Iter<T>,
    readonly dropItem?: (value: T) => void,
  ) {
    super();
  }
  /** What was peeked at, which it no longer holds: `undefined` where nothing was. */
  private taken(): { readonly value: Option<T> } | undefined {
    if (!this.hasCached) return undefined;
    const value = this.cached;
    this.cached = null;
    this.hasCached = false;
    return { value };
  }
  override peek(): Option<T> {
    if (!this.hasCached) {
      this.cached = this.source.next(PEEKABLE_PEEK_NEXT);
      this.hasCached = true;
    }
    return this.cached;
  }
  /** `peek_mut`: a mutable reference to what it peeks at, which it takes where it holds none. */
  peekMut(): Option<Ref<T>> {
    if (!this.hasCached) {
      this.cached = this.source.next(PEEKABLE_PEEK_MUT_NEXT);
      this.hasCached = true;
    }
    if (!isPresent(this.cached)) return null;
    return some(ref(() => unwrapSome(this.cached), (value: T) => {
      this.cached = some(value);
    }));
  }
  next(): Option<T> {
    const held = this.taken();
    return held === undefined ? this.source.next(PEEKABLE_NEXT_NEXT) : held.value;
  }
  /** The next item when it satisfies `predicate`, which is put back otherwise. The item is taken out to be tested, as Rust does, so a panic of the test drops it. */
  nextIf(predicate: (value: T) => boolean): Option<T> {
    const value = this.next();
    if (isPresent(value) && lend(unwrapSome(value), (held) => this.discard(held), predicate)) return value;
    this.cached = value;
    this.hasCached = true;
    return null;
  }
  nextIfEq(expected: T, eq: PartialEq<T>): Option<T> {
    return this.nextIf((value) => eq.eq(value, expected, stdAt(PEEKABLE_NEXT_IF_EQ)));
  }
  override count(dropItem?: (value: T) => void): number {
    const held = this.taken();
    if (held === undefined) return this.source.count(dropItem, stdAt(PEEKABLE_COUNT_SOURCE));
    if (!isPresent(held.value)) {
      this.drop();
      return 0;
    }
    this.release(unwrapSome(held.value), dropItem);
    return 1 + this.source.count(dropItem, stdAt(PEEKABLE_COUNT_PEEKED));
  }
  override nth(index: number, dropItem?: (value: T) => void): Option<T> {
    const held = this.taken();
    if (held === undefined) return this.source.nth(index, dropItem, stdAt(PEEKABLE_NTH_NTH_ITER1));
    if (!isPresent(held.value)) return null;
    if (index === 0) return held.value;
    this.release(unwrapSome(held.value), dropItem);
    return this.source.nth(index - 1, dropItem, stdAt(PEEKABLE_NTH_NTH_ITER2));
  }
  override last(dropItem?: (value: T) => void): Option<T> {
    const held = this.taken();
    if (held !== undefined && !isPresent(held.value)) {
      this.drop();
      return null;
    }
    const latest = owning(this, () => this.source.last(dropItem, stdAt(PEEKABLE_LAST_SOURCE)), () => {
      if (held !== undefined && isPresent(held.value)) this.release(unwrapSome(held.value), dropItem);
    });
    if (isPresent(latest)) {
      if (held !== undefined && isPresent(held.value)) this.release(unwrapSome(held.value), dropItem);
      return latest;
    }
    return held === undefined ? null : held.value;
  }
  override tryFold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    let accumulated = initial;
    const held = this.taken();
    if (held !== undefined) {
      if (!isPresent(held.value)) return proceed(accumulated);
      const flow = folder(accumulated, unwrapSome(held.value));
      if (flow.tag === "Break") return flow;
      accumulated = flow[0];
    }
    return this.source.tryFold(accumulated, folder, undefined, stdAt(PEEKABLE_TRY_FOLD_TRY_FOLD));
  }
  override fold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    let accumulated = initial;
    const held = this.taken();
    if (held !== undefined) {
      if (!isPresent(held.value)) {
        this.drop();
        return accumulated;
      }
      const item = unwrapSome(held.value);
      accumulated = owning(this, () => folder(accumulated, item));
    }
    return this.source.fold(accumulated, folder, undefined, stdAt(PEEKABLE_FOLD_FOLD));
  }
  /** As Rust's: the peeked item comes last from the back, and once it is given the end it stands for stays. */
  override nextBack(): Option<T> {
    if (this.hasCached && !isPresent(this.cached)) return null;
    const value = pullBack(this.source, this.hasCached ? PEEKABLE_NEXT_BACK_NEXT_BACK_ITER2 : PEEKABLE_NEXT_BACK_NEXT_BACK_ITER1);
    if (isPresent(value) || !this.hasCached) return value;
    const held = this.cached;
    this.cached = null;
    return held;
  }
  override tryRfold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    const held = this.taken();
    if (held === undefined) return this.source.tryRfold(initial, folder, stdAt(PEEKABLE_TRY_RFOLD_TRY_RFOLD_ITER1));
    if (!isPresent(held.value)) return proceed(initial);
    const flow = this.source.tryRfold(initial, folder, stdAt(PEEKABLE_TRY_RFOLD_TRY_RFOLD_ITER2));
    if (flow.tag === "Break") {
      this.cached = held.value;
      this.hasCached = true;
      return flow;
    }
    return folder(flow[0], unwrapSome(held.value));
  }
  override rfold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    const held = this.taken();
    if (held === undefined) return this.source.rfold(initial, folder, stdAt(PEEKABLE_RFOLD_RFOLD_ITER1));
    if (!isPresent(held.value)) {
      this.drop();
      return initial;
    }
    const item = unwrapSome(held.value);
    const accumulated = lend(item, (value) => this.discard(value), () => this.source.rfold(initial, folder, stdAt(PEEKABLE_RFOLD_RFOLD_ITER2)));
    return folder(accumulated, item);
  }
  override sizeHint(): [number, Option<number>] {
    if (this.hasCached && !isPresent(this.cached)) return [0, some(0)];
    const [minimum, maximum] = this.source.sizeHint(stdAt(PEEKABLE_SIZE_HINT_SIZE_HINT));
    const cached = this.hasCached ? 1 : 0;
    return [
      saturatingAdd(minimum, cached),
      maximum === null ? null : checkedAdd(unwrapSome<number>(maximum), cached),
    ];
  }
  override get trustedLen(): boolean {
    return this.source.trustedLen;
  }
  override discard(value: T): undefined {
    if (this.dropItem === undefined) return this.source.discard(value);
    this.dropItem(value);
    return undefined;
  }
  override drop(): undefined {
    this.source.drop();
    const cached = this.cached;
    this.cached = null;
    this.hasCached = false;
    if (isPresent(cached)) this.discard(unwrapSome(cached));
    return undefined;
  }
}
