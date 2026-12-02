// The runtime's `VecDeque` against Rust's own: every case the native oracle
// (`src/bin/deque_oracle.rs`) ran is run again here on a deque of placeholders laid out as the
// case's elements, and after each step it must have Rust's capacity and wrap where Rust's ring
// does: its two slices as long as Rust's.
// The standard library's panic locations are set, as a program's root module sets them.
import "../../../mirror/typescript/test/setup.ts";
import { filter } from "../../../mirror/typescript/src/iter/adapters.ts";
import { ArrayIter } from "../../../mirror/typescript/src/iter/iter.ts";
import { numericRange } from "../../../mirror/typescript/src/ops/range.ts";
import type { SortLayout } from "../../../mirror/typescript/src/slice/sort/layout.ts";
import { exactCount, made } from "../../../mirror/typescript/src/vec/capacity.ts";
import { length } from "../../../mirror/typescript/src/vec/indexing.ts";
import { drain } from "../../../mirror/typescript/src/collections/vec-deque/drain.ts";
import {
	append, clear, extend, insert, makeContiguous, remove, resize, retain, rotateLeft, rotateRight, splitOff,
	swapRemoveBack, swapRemoveFront, truncate,
} from "../../../mirror/typescript/src/collections/vec-deque/moves.ts";
import { CloneVecDeque } from "../../../mirror/typescript/src/collections/vec-deque/records.ts";
import {
	asSlices, capacityVecDeque, from, intoIter, newVecDeque, popBack, popFront, pushBack, pushFront, reserve, reserveExact,
	shrinkTo, shrinkToFit, type VecDeque, withCapacity,
} from "../../../mirror/typescript/src/collections/vec-deque/vec-deque.ts";
import { compare, finish } from "./compare.ts";

const COPIED = { clone: (value: number) => value };

/** `count` placeholders a `TrustedLen` iterator gives, as `(0..count).map(..)` does. */
function trusted(count: number): ArrayIter<number> {
	return new ArrayIter(new Array<number>(count).fill(0));
}

function shape(deque: VecDeque<number>): string {
	const [front, back] = asSlices(deque);
	// A capacity is a `usize`, which the runtime holds as a number with `2 ** 64` for `usize::MAX`.
	return `${exactCount(capacityVecDeque(deque))}/${length(front)}/${length(back)}`;
}

function number(text: string | undefined): number {
	const value = Number(text);
	if (text === undefined || !Number.isInteger(value)) throw new Error(`not a number: ${text}`);
	return value;
}

/** The layouts after each of `steps`, from an empty deque of elements laid out as `layout`. */
function replayed(steps: string[], layout: SortLayout): string {
	let deque = newVecDeque<number>(layout);
	const shapes: string[] = [];
	for (const step of steps) {
		const [name, firstText, secondText] = step.split(":");
		const first = firstText === undefined ? 0 : number(firstText);
		const second = secondText === undefined ? 0 : number(secondText);
		switch (name) {
			case "with": deque = withCapacity(first, layout); break;
			case "pushb": pushBack(deque, 0); break;
			case "pushf": pushFront(deque, 0); break;
			case "popb": popBack(deque); break;
			case "popf": popFront(deque); break;
			case "insert": insert(deque, first, 0); break;
			case "remove": remove(deque, first); break;
			case "swapb": swapRemoveBack(deque, first); break;
			case "swapf": swapRemoveFront(deque, first); break;
			case "reserve": reserve(deque, first, layout); break;
			case "exact": reserveExact(deque, first, layout); break;
			case "fit": shrinkToFit(deque); break;
			case "shrink": shrinkTo(deque, first); break;
			case "truncate": truncate(deque, first); break;
			case "clear": clear(deque); break;
			case "extend": extend(deque, trusted(first)); break;
			case "filtered": extend(deque, filter(trusted(first), () => true)); break;
			case "contig": makeContiguous(deque); break;
			case "rotl": rotateLeft(deque, first); break;
			case "rotr": rotateRight(deque, first); break;
			case "split": {
				const other = splitOff(deque, first);
				shapes.push(`${shape(deque)};${shape(other)}`);
				continue;
			}
			case "append": append(deque, from(trusted(first), layout)); break;
			case "resize": resize(deque, first, 0, COPIED); break;
			case "retain": {
				let position = 0;
				retain(deque, () => {
					const kept = position % 2 === 0;
					position += 1;
					return kept;
				});
				break;
			}
			case "clone": deque = CloneVecDeque(COPIED).clone(deque); break;
			// The drain dropped as Rust's `drop` of it: what it holds dropped, then the parts joined.
			case "drain": drain(deque, numericRange(first, second)).drop(); break;
			case "fromvec": deque = from(made(new Array<number>(second).fill(0), layout, first), layout); break;
			case "collect": deque = from(trusted(first), layout); break;
			case "back": {
				const iterator = intoIter(deque);
				for (let index = 0; index < first; index += 1) iterator.next();
				deque = from(iterator, layout);
				break;
			}
			default: throw new Error(`no step ${step}`);
		}
		shapes.push(shape(deque));
	}
	return shapes.join(" ");
}

const oracle = new URL("../../../target/release/deque_oracle", import.meta.url);
const output = await new Deno.Command(oracle, { stdout: "piped", stderr: "inherit" }).output();
if (!output.success) throw new Error("the deque oracle failed");
for (const line of new TextDecoder().decode(output.stdout).split("\n")) {
	if (line.length === 0) continue;
	const [head, steps, wanted] = line.split("|");
	if (head === undefined || steps === undefined || wanted === undefined) throw new Error(`a line the oracle does not write: ${line}`);
	const [size, align] = head.split(" ");
	const layout: SortLayout = { size: number(size), align: number(align), copy: true, freeze: true, dropFree: true, name: "", identity: null };
	let got: string;
	try {
		got = replayed(steps.split(" "), layout);
	} catch (error) {
		got = `threw: ${error instanceof Error ? error.message : String(error)}`;
	}
	compare(`deque ${head}|${steps}`, wanted, got);
}
finish("deque layout");
