// `RandomState`: the state of hashers whose hashes no program can rely on. Its keys are Rust's:
// two words chosen at random once, the first stepped for each state made, so a map's keys hash
// with SipHash-1-3 keyed as Rust's are, and a program's input cannot choose keys that collide.

import type { Formatter } from "../fmt/fmt.ts";
import { debugStruct, finishNonExhaustiveDebugStruct } from "../fmt/builders.ts";
import type { BuildHasher } from "./build.ts";
import { keyedDefaultHasher } from "./sip.ts";

export class RandomState {
	constructor(
		readonly k0: bigint,
		readonly k1: bigint,
	) {}
}

/** The keys the next state takes, chosen once from the platform's randomness. */
let keys: [bigint, bigint] | null = null;

/** A word of `words`, which holds two. */
function word(words: BigUint64Array, index: number): bigint {
	const value = words[index];
	if (value === undefined) throw new Error("the platform gave fewer random words than asked for");
	return value;
}

/** `RandomState::new`: the keys, then the first stepped by one, as Rust's thread-local keys are. */
export function newRandomState(): RandomState {
	if (keys === null) {
		const words = new BigUint64Array(2);
		crypto.getRandomValues(words);
		keys = [word(words, 0), word(words, 1)];
	}
	const [k0, k1] = keys;
	keys = [BigInt.asUintN(64, k0 + 1n), k1];
	return new RandomState(k0, k1);
}

export const BuildHasherRandomState: BuildHasher<RandomState> = {
	random: true,
	buildHasher: (state) => keyedDefaultHasher(state.k0, state.k1),
};

export const DefaultRandomState = { default: newRandomState };

export const CloneRandomState = { clone: (state: RandomState): RandomState => new RandomState(state.k0, state.k1) };

export const DebugRandomState = {
	fmt: (_value: RandomState, formatter: Formatter): unknown => finishNonExhaustiveDebugStruct(debugStruct(formatter, "RandomState")),
};
