// The records of an `OsStr` and a `Path` and of what owns each, with what they are compared with:
// an `OsStr`'s bytes compared as `[u8]`'s, a path's components as `compare_components` compares
// them, and a path hashed as Rust hashes its components' bytes; and the records of a path's
// components, iterators and errors.

import type { Cow } from "../borrow/cow.ts";
import type { Ordering } from "../cmp/index.ts";
import { debugList, debugStruct, debugTuple, entriesDebugList, fieldDebugStruct, fieldDebugTuple, finishDebugList, finishDebugStruct, finishDebugTuple } from "../fmt/builders.ts";
import { type FmtResult, type Formatter, OK_UNIT, pad, writeStrFormatter } from "../fmt/fmt.ts";
import { defaultWriteChar, defaultWriteFmt, type WriteRecord } from "../fmt/write.ts";
import type { Hasher } from "../hash/hash.ts";
import type { Ref } from "../lang/ref.ts";
import type { Clone, Debug, Default, Display, FromStr, Hash, Ord, PartialEq, PartialOrd } from "../lang/traits.ts";
import { Debug as DebugU8 } from "../num/integer/namespaces/u8.ts";
import { Debug as optionDebug } from "../option/option.ts";
import { ok } from "../result/result.ts";
import { RustString } from "../string/rust-string.ts";
import { Ancestors, type Component, compareComponent, compareComponents, componentBytes, components, componentsEq, Components, comparePrefixes, type Prefix, PrefixComponent, PathIter } from "./components.ts";
import { debugOsStr, displayOsStr } from "./display.ts";
import { cloneInto, compareBytes, equalBytes, fromText, newOsString, ofText, type OsBytes, pushText, toOsString } from "./os-str.ts";
import { NormalizeError, StripPrefixError } from "./path.ts";

/** An `OsStr` or a `Path`, or a `Cow` of one, as either side of a comparison holds it. */
export type Viewed = readonly number[] | Cow<readonly number[], OsBytes>;

/** Text, as a `str` or a `String` held with its room. */
export type Text = string | RustString;

function bytesOf(value: Viewed): readonly number[] {
	return "tag" in value ? value[0] : value;
}

function textBytes(value: Text): OsBytes {
	return ofText(value instanceof RustString ? value.text : value);
}

function ordering(compared: number): Ordering {
	return compared < 0 ? "Less" : compared > 0 ? "Greater" : "Equal";
}

const SEPARATOR = 0x2f;
const DOT = 0x2e;

export const DebugBytes: Debug<readonly number[]> = { fmt: debugOsStr };
export const DisplayBytes: Display<readonly number[]> = { fmt: displayOsStr };

/** `OsStr`'s and `OsString`'s comparisons, with each other and their `Cow`s: their bytes. */
export const EqOsStr: PartialEq<Viewed> = { isEq: true, eq: (left, right) => equalBytes(bytesOf(left), bytesOf(right)) };
export const OrdOsStr: PartialOrd<Viewed> & Ord<Viewed> = {
	partialCmp: (left, right) => ordering(compareBytes(bytesOf(left), bytesOf(right))),
	cmp: (left, right) => ordering(compareBytes(bytesOf(left), bytesOf(right))),
};
/** An `OsStr` beside text, either way round: the text's UTF-8 bytes. */
export const EqOsStrText: PartialEq<Viewed, Text> = { eq: (left, right) => equalBytes(bytesOf(left), textBytes(right)) };
export const EqTextOsStr: PartialEq<Text, Viewed> = { eq: (left, right) => equalBytes(textBytes(left), bytesOf(right)) };
export const OrdOsStrText: PartialOrd<Viewed, Text> = {
	partialCmp: (left, right) => ordering(compareBytes(bytesOf(left), textBytes(right))),
};

/** `Hash for OsStr`: its bytes as `[u8]` hashes them, a length prefix and then one write. */
export const HashOsStr: Hash<readonly number[]> = {
	hash: (bytes, state: Hasher) => {
		state.writeLengthPrefix(bytes.length);
		return state.write(bytes.slice());
	},
};

/** `clone` of what owns the bytes, of exactly their room; `clone_from` keeps the target's room. */
export const CloneBytes: Clone<OsBytes> = {
	clone: (bytes) => toOsString(bytes),
	cloneFrom: (target: OsBytes | Ref<OsBytes>, source: OsBytes) => cloneInto(source, Array.isArray(target) ? target : target.v),
};

export const DefaultBytes: Default<OsBytes> = { default: () => newOsString() };

/** `Index<RangeFull>` and `IndexMut<RangeFull>` of an `OsString`: the text it owns, in place. */
export const IndexOsString = { index: (bytes: OsBytes): OsBytes => bytes };
export const IndexMutOsString = { indexMut: (bytes: OsBytes): OsBytes => bytes };

export const FromStrBytes: FromStr<OsBytes, never> = { fromStr: (text) => ok(fromText(text)) };

/** `fmt::Write for OsString`: each piece of text pushed; its `write_char` and `write_fmt` are the defaults. */
export const WriteOsString: WriteRecord<OsBytes> = {
	writeStr: (bytes, text) => {
		pushText(bytes, text);
		return OK_UNIT;
	},
	writeChar: (bytes, character) => defaultWriteChar(WriteOsString, bytes, character),
	writeFmt: (bytes, argumentsValue) => defaultWriteFmt(WriteOsString, bytes, argumentsValue),
};

/** A path's comparisons, with any path, `OsStr` or `Cow` of one: its components. */
export const EqPath: PartialEq<Viewed> = {
	isEq: true,
	eq: (left, right) => componentsEq(components(bytesOf(left)), components(bytesOf(right))),
};
export const OrdPath: PartialOrd<Viewed> & Ord<Viewed> = {
	partialCmp: (left, right) => compareComponents(components(bytesOf(left)), components(bytesOf(right))),
	cmp: (left, right) => compareComponents(components(bytesOf(left)), components(bytesOf(right))),
};
/** A path beside text, either way round: the text as a path. */
export const EqPathText: PartialEq<Viewed, Text> = {
	eq: (left, right) => componentsEq(components(bytesOf(left)), components(textBytes(right))),
};
export const EqTextPath: PartialEq<Text, Viewed> = {
	eq: (left, right) => componentsEq(components(textBytes(left)), components(bytesOf(right))),
};

/** The number a component's bytes add to `Hash for Path`'s count of them: added, then turned. */
function counted(bits: bigint, length: number): bigint {
	const added = BigInt.asUintN(64, bits + BigInt(length));
	return BigInt.asUintN(64, (added >> 2n) | (added << 62n));
}

/** `Hash for Path`: each component's bytes as they stand, `.` after a separator skipped, then a
 * count of their lengths, so `a/b` and `ab` differ. */
export const HashPath: Hash<readonly number[]> = {
	hash: (bytes, state: Hasher) => {
		let start = 0;
		let bits = 0n;
		for (let index = 0; index < bytes.length; index += 1) {
			if (bytes[index] !== SEPARATOR) continue;
			if (index > start) {
				bits = counted(bits, index - start);
				state.write(bytes.slice(start, index));
			}
			start = index + 1;
			const rest = bytes.length - start;
			if (bytes[start] === DOT && (rest === 1 || bytes[start + 1] === SEPARATOR)) start += 1;
		}
		if (start < bytes.length) {
			bits = counted(bits, bytes.length - start);
			state.write(bytes.slice(start));
		}
		return state.writeUsize(bits);
	},
};

/** `Prefix`'s derived records. */
export const DebugPrefix: Debug<Prefix> = {
	fmt: (prefix, formatter) => {
		const tuple = debugTuple(formatter, prefix.tag);
		switch (prefix.tag) {
			case "VerbatimDisk":
			case "Disk":
				return finishDebugTuple(fieldDebugTuple(tuple, prefix[0], DebugU8));
			case "Verbatim":
			case "DeviceNS":
				return finishDebugTuple(fieldDebugTuple(tuple, prefix[0], DebugBytes));
			case "VerbatimUNC":
			case "UNC":
				return finishDebugTuple(fieldDebugTuple(fieldDebugTuple(tuple, prefix[0], DebugBytes), prefix[1], DebugBytes));
		}
	},
};
export const ClonePrefix: Clone<Prefix> = { clone: (prefix) => prefix };
export const EqPrefix: PartialEq<Prefix> = { isEq: true, eq: (left, right) => comparePrefixes(left, right) === "Equal" };
export const OrdPrefix: PartialOrd<Prefix> & Ord<Prefix> = { partialCmp: comparePrefixes, cmp: comparePrefixes };
const PREFIX_DISCRIMINANTS: Readonly<Record<Prefix["tag"], number>> = { Verbatim: 0, VerbatimUNC: 1, VerbatimDisk: 2, DeviceNS: 3, UNC: 4, Disk: 5 };
export const HashPrefix: Hash<Prefix> = {
	hash: (prefix, state) => {
		state.writeIsize(PREFIX_DISCRIMINANTS[prefix.tag]);
		switch (prefix.tag) {
			case "VerbatimDisk":
			case "Disk":
				return state.writeU8(prefix[0]);
			case "Verbatim":
			case "DeviceNS":
				return HashOsStr.hash(prefix[0], state);
			case "VerbatimUNC":
			case "UNC":
				HashOsStr.hash(prefix[0], state);
				return HashOsStr.hash(prefix[1], state);
		}
	},
};

/** `PrefixComponent`: its bytes and what they were parsed as; compared and hashed as the latter. */
export const DebugPrefixComponent: Debug<PrefixComponent> = {
	fmt: (prefix, formatter) =>
		finishDebugStruct(fieldDebugStruct(fieldDebugStruct(debugStruct(formatter, "PrefixComponent"), "raw", prefix.raw, DebugBytes), "parsed", prefix.parsed, DebugPrefix)),
};
export const ClonePrefixComponent: Clone<PrefixComponent> = { clone: (prefix) => prefix };
export const EqPrefixComponent: PartialEq<PrefixComponent> = { isEq: true, eq: (left, right) => EqPrefix.eq(left.parsed, right.parsed) };
export const OrdPrefixComponent: PartialOrd<PrefixComponent> & Ord<PrefixComponent> = {
	partialCmp: (left, right) => comparePrefixes(left.parsed, right.parsed),
	cmp: (left, right) => comparePrefixes(left.parsed, right.parsed),
};
export const HashPrefixComponent: Hash<PrefixComponent> = { hash: (prefix, state) => HashPrefix.hash(prefix.parsed, state) };

/** `Component`'s derived records. */
export const DebugComponent: Debug<Component> = {
	fmt: (component, formatter): FmtResult => {
		switch (component.tag) {
			case "Prefix":
				return finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "Prefix"), component[0], DebugPrefixComponent));
			case "Normal":
				return finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "Normal"), component[0], DebugBytes));
			case "RootDir":
			case "CurDir":
			case "ParentDir":
				return writeStrFormatter(formatter, component.tag);
		}
	},
};
export const CloneComponent: Clone<Component> = { clone: (component) => component };
export const EqComponent: PartialEq<Component> = { isEq: true, eq: (left, right) => compareComponent(left, right) === "Equal" };
export const OrdComponent: PartialOrd<Component> & Ord<Component> = { partialCmp: compareComponent, cmp: compareComponent };
const COMPONENT_DISCRIMINANTS: Readonly<Record<Component["tag"], number>> = { Prefix: 0, RootDir: 1, CurDir: 2, ParentDir: 3, Normal: 4 };
export const HashComponent: Hash<Component> = {
	hash: (component, state) => {
		state.writeIsize(COMPONENT_DISCRIMINANTS[component.tag]);
		if (component.tag === "Normal") return HashOsStr.hash(component[0], state);
		if (component.tag === "Prefix") return HashPrefixComponent.hash(component[0], state);
		return undefined;
	},
};

/** `Components(..)`: what is left of the path, as the list of its components. */
export const DebugComponents: Debug<Components> = {
	fmt: (left, formatter) => {
		const listed: Debug<OsBytes> = { fmt: (path, written: Formatter) => finishDebugList(entriesDebugList(debugList(written), components(path), DebugComponent)) };
		return finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "Components"), left.asPath(), listed));
	},
};
export const CloneComponents: Clone<Components> = { clone: (left) => left.clone() };
export const EqComponents: PartialEq<Components> = { isEq: true, eq: componentsEq };
export const OrdComponents: PartialOrd<Components> & Ord<Components> = { partialCmp: compareComponents, cmp: compareComponents };

/** `Iter(..)`: what is left of the path, as the list of its components' `OsStr`s. */
export const DebugPathIter: Debug<PathIter> = {
	fmt: (left, formatter) => {
		const listed: Debug<OsBytes> = {
			fmt: (path, written: Formatter) => {
				const each = components(path);
				const named: OsBytes[] = [];
				for (let component = each.next(); component !== null; component = each.next()) named.push(componentBytes(component));
				return finishDebugList(entriesDebugList(debugList(written), named, DebugBytes));
			},
		};
		return finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "Iter"), left.asPath(), listed));
	},
};
export const ClonePathIter: Clone<PathIter> = { clone: (left) => left.clone() };

/** `Ancestors { next: .. }`, as it derives `Debug`. */
export const DebugAncestors: Debug<Ancestors> = {
	fmt: (left, formatter) => finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "Ancestors"), "next", left.following, optionDebug(DebugBytes))),
};
export const CloneAncestors: Clone<Ancestors> = { clone: (left) => left.clone() };

/** `StripPrefixError(())`, which writes `prefix not found` as text, padded. */
const DebugUnit: Debug<undefined> = { fmt: (_unit, formatter) => pad(formatter, "()") };
export const DebugStripPrefixError: Debug<StripPrefixError> = {
	fmt: (_error, formatter) => finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "StripPrefixError"), undefined, DebugUnit)),
};
export const DisplayStripPrefixError: Display<StripPrefixError> = { fmt: (_error, formatter) => pad(formatter, "prefix not found") };
export const EqStripPrefixError: PartialEq<StripPrefixError> = { isEq: true, eq: () => true };
export const CloneStripPrefixError: Clone<StripPrefixError> = { clone: (error) => error };

export const DebugNormalizeError: Debug<NormalizeError> = { fmt: (_error, formatter) => writeStrFormatter(formatter, "NormalizeError") };
export const DisplayNormalizeError: Display<NormalizeError> = {
	fmt: (_error, formatter) => writeStrFormatter(formatter, "parent reference `..` points outside of base directory"),
};
export const EqNormalizeError: PartialEq<NormalizeError> = { eq: () => true };
