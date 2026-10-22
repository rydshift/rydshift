// `RandomState`: a hasher no program can rely on the order of. The runtime hashes its maps' keys
// with the cheapest hasher that spreads them (`key.ts`), and keeps the entries in the order they
// were inserted.

import type { Formatter } from "../fmt/fmt.ts";
import { debugStruct, finishNonExhaustiveDebugStruct } from "../fmt/fmt.ts";
import type { BuildHasher } from "./build.ts";
import { KeyHasher } from "./key.ts";

export class RandomState {}

export function newRandomState(): RandomState {
	return new RandomState();
}

export const BuildHasherRandomState: BuildHasher<RandomState> = { random: true, buildHasher: () => new KeyHasher() };

export const DefaultRandomState = { default: newRandomState };

export const CloneRandomState = { clone: (_state: RandomState): RandomState => new RandomState() };

export const DebugRandomState = {
	fmt: (_value: RandomState, formatter: Formatter): unknown => finishNonExhaustiveDebugStruct(debugStruct(formatter, "RandomState")),
};
