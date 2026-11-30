import { debugList, debugTuple, entriesDebugList, fieldDebugTuple, finishDebugList, finishDebugTuple } from "../fmt/builders.ts";
import { writeStrFormatter } from "../fmt/fmt.ts";
import type { Clone, Debug, Display } from "../lang/traits.ts";
import type { Option } from "../option/option.ts";
import { some } from "../option/option.ts";
import { type DoubleEndedIter, Iter } from "../iter/iter.ts";
import { DebugChar } from "./char.ts";

/**
 * `ToLowercase` or `ToUppercase`: the characters one character's case maps to, yielded one by
 * one from either end, and written whole, what is left of them, by `Display`.
 */
export class CaseMapping extends Iter<string> implements DoubleEndedIter<string> {
	front = 0;
	back: number;

	constructor(readonly characters: readonly string[]) {
		super();
		this.back = characters.length;
	}

	next(): Option<string> {
		const character = this.front < this.back ? this.characters[this.front] : undefined;
		if (character === undefined) return null;
		this.front += 1;
		return some(character);
	}

	override nextBack(): Option<string> {
		const character = this.front < this.back ? this.characters[this.back - 1] : undefined;
		if (character === undefined) return null;
		this.back -= 1;
		return some(character);
	}

	override sizeHint(): [number, Option<number>] {
		return [this.len(), some(this.len())];
	}

	override len(): number {
		return this.back - this.front;
	}

}

/** A clone of a case mapping: the characters it has left. */
export const CloneCaseMapping: Clone<CaseMapping> = {
	clone: (value) => new CaseMapping(value.characters.slice(value.front, value.back)),
};

/** The characters a case mapping has left, as Rust's `Display` writes them: one by one, unpadded. */
export const DisplayCaseMapping: Display<CaseMapping> = {
	fmt: (value, formatter) => writeStrFormatter(formatter, value.characters.slice(value.front, value.back).join("")),
};

function debugCaseMapping(name: string): Debug<CaseMapping> {
	const remaining: Debug<CaseMapping> = {
		fmt: (value, formatter) => finishDebugList(entriesDebugList(
			debugList(formatter),
			value.characters.slice(value.front, value.back),
			DebugChar,
		)),
	};
	const into: Debug<CaseMapping> = {
		fmt: (value, formatter) => finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "IntoIter"), value, remaining)),
	};
	const mapping: Debug<CaseMapping> = {
		fmt: (value, formatter) => finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "CaseMappingIter"), value, into)),
	};
	return {
		fmt: (value, formatter) => finishDebugTuple(fieldDebugTuple(debugTuple(formatter, name), value, mapping)),
	};
}

export const DebugToUppercase: Debug<CaseMapping> = debugCaseMapping("ToUppercase");
export const DebugToLowercase: Debug<CaseMapping> = debugCaseMapping("ToLowercase");
