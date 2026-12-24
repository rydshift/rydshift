// `path::Components`, Rust's state machine over a path's bytes from both ends, on Unix, where a
// path has no prefix and `/` is its only separator: a root, or a `.` that starts a relative
// path, then the components between separators, empty ones and `.` normalized away. Its window
// of the bytes narrows as each end yields, as Rust's slice does.

import type { Ordering } from "../cmp/cmp.ts";
import { type DoubleEndedIter, Iter } from "../iter/iter.ts";
import { panic } from "../lang/panic.ts";
import type { Option } from "../option/option.ts";
import { compareBytes, equalBytes, type OsBytes } from "./os-str.ts";

/** `path::Prefix`, a Windows path's start, which no Unix path has, but a program may make. */
export type Prefix =
	| { readonly tag: "Verbatim"; 0: OsBytes }
	| { readonly tag: "VerbatimUNC"; 0: OsBytes; 1: OsBytes }
	| { readonly tag: "VerbatimDisk"; 0: number }
	| { readonly tag: "DeviceNS"; 0: OsBytes }
	| { readonly tag: "UNC"; 0: OsBytes; 1: OsBytes }
	| { readonly tag: "Disk"; 0: number };

/** `path::PrefixComponent`: the prefix's bytes, and what they were parsed as. */
export class PrefixComponent {
	constructor(readonly raw: OsBytes, readonly parsed: Prefix) {}
}

/** `path::Component`, tagged with its variant's name. */
export type Component =
	| { readonly tag: "Prefix"; 0: PrefixComponent }
	| { readonly tag: "RootDir" }
	| { readonly tag: "CurDir" }
	| { readonly tag: "ParentDir" }
	| { readonly tag: "Normal"; 0: OsBytes };

const ROOT_DIR: Component = { tag: "RootDir" };
const CUR_DIR: Component = { tag: "CurDir" };
const PARENT_DIR: Component = { tag: "ParentDir" };

/** Rust's `State`, ordered as its discriminants are; a Unix path starts past `Prefix`. */
const START_DIR = 1;
const BODY = 2;
const DONE = 3;
type State = typeof START_DIR | typeof BODY | typeof DONE;

const SEPARATOR = 0x2f;
const DOT = 0x2e;

/** A component the bytes `start..end` of `path` are, `None` for those normalized away. */
function parsed(path: readonly number[], start: number, end: number): Option<Component> {
	const length = end - start;
	if (length === 0) return null;
	if (length === 1 && path[start] === DOT) return null;
	if (length === 2 && path[start] === DOT && path[start + 1] === DOT) return PARENT_DIR;
	return { tag: "Normal", 0: path.slice(start, end) };
}

export class Components extends Iter<Component> implements DoubleEndedIter<Component> {
	constructor(
		readonly path: readonly number[],
		public start: number,
		public end: number,
		readonly hasPhysicalRoot: boolean,
		public front: State,
		public back: State,
	) {
		super();
	}

	clone(): Components {
		return new Components(this.path, this.start, this.end, this.hasPhysicalRoot, this.front, this.back);
	}

	/** How much of what comes before the body is left: the root, or the `.` that starts it. */
	lenBeforeBody(): number {
		const starting = this.front <= START_DIR;
		return (starting && this.hasPhysicalRoot ? 1 : 0) + (starting && this.includeCurDir() ? 1 : 0);
	}

	finished(): boolean {
		return this.front === DONE || this.back === DONE || this.front > this.back;
	}

	hasRoot(): boolean {
		return this.hasPhysicalRoot;
	}

	/** Whether the path starts with a `.` that is a component of its own: `.`, or `./`. */
	includeCurDir(): boolean {
		if (this.hasRoot()) return false;
		const length = this.end - this.start;
		if (length === 0 || this.path[this.start] !== DOT) return false;
		return length === 1 || this.path[this.start + 1] === SEPARATOR;
	}

	/** The bytes a component from the front takes, and the component, if it is not normalized away. */
	parseNext(): [number, Option<Component>] {
		const separator = this.path.indexOf(SEPARATOR, this.start);
		if (separator === -1 || separator >= this.end) return [this.end - this.start, parsed(this.path, this.start, this.end)];
		return [separator - this.start + 1, parsed(this.path, this.start, separator)];
	}

	/** Where the last component `nextBack` gave starts in the path. */
	lastBackStart = 0;

	/** The bytes a component from the back takes, the component, and where it starts. */
	parseNextBack(): [number, Option<Component>, number] {
		const first = this.start + this.lenBeforeBody();
		let separator = -1;
		for (let index = this.end - 1; index >= first; index -= 1) {
			if (this.path[index] === SEPARATOR) {
				separator = index;
				break;
			}
		}
		if (separator === -1) return [this.end - first, parsed(this.path, first, this.end), first];
		return [this.end - separator, parsed(this.path, separator + 1, this.end), separator + 1];
	}

	trimLeft(): undefined {
		while (this.start < this.end) {
			const [size, component] = this.parseNext();
			if (component !== null) return undefined;
			this.start += size;
		}
		return undefined;
	}

	trimRight(): undefined {
		while (this.end - this.start > this.lenBeforeBody()) {
			const [size, component] = this.parseNextBack();
			if (component !== null) return undefined;
			this.end -= size;
		}
		return undefined;
	}

	/** `as_path`: what is left, trimmed of the separators at an end in the body. */
	asPath(): OsBytes {
		const [start, end] = this.asPathRange();
		return this.path.slice(start, end);
	}

	/** Where what `as_path` gives starts and ends in the path. */
	asPathRange(): [number, number] {
		const left = this.clone();
		if (left.front === BODY) left.trimLeft();
		if (left.back === BODY) left.trimRight();
		return [left.start, left.end];
	}

	next(): Option<Component> {
		while (!this.finished()) {
			if (this.front === BODY) {
				if (this.start >= this.end) {
					this.front = DONE;
					continue;
				}
				const [size, component] = this.parseNext();
				this.start += size;
				if (component !== null) return component;
				continue;
			}
			// The start: a root, or the `.` a relative path starts with.
			this.front = BODY;
			if (this.hasPhysicalRoot) {
				this.start += 1;
				return ROOT_DIR;
			}
			if (this.includeCurDir()) {
				this.start += 1;
				return CUR_DIR;
			}
		}
		return null;
	}

	override nextBack(): Option<Component> {
		while (!this.finished()) {
			if (this.back === BODY) {
				if (this.end - this.start <= this.lenBeforeBody()) {
					this.back = START_DIR;
					continue;
				}
				const [size, component, start] = this.parseNextBack();
				this.end -= size;
				if (component !== null) {
					this.lastBackStart = start;
					return component;
				}
				continue;
			}
			this.back = DONE;
			if (this.hasPhysicalRoot) {
				this.end -= 1;
				return ROOT_DIR;
			}
			if (this.includeCurDir()) {
				this.end -= 1;
				return CUR_DIR;
			}
		}
		return null;
	}
}

/** `Path::components`. */
export function components(path: readonly number[]): Components {
	return new Components(path, 0, path.length, path.length > 0 && path[0] === SEPARATOR, START_DIR, BODY);
}

/** `Component::as_os_str`. */
export function componentBytes(component: Component): OsBytes {
	switch (component.tag) {
		case "Prefix":
			return component[0].raw;
		case "RootDir":
			return [SEPARATOR];
		case "CurDir":
			return [DOT];
		case "ParentDir":
			return [DOT, DOT];
		case "Normal":
			return component[0];
	}
}

const VARIANT_ORDER: Readonly<Record<Component["tag"], number>> = { Prefix: 0, RootDir: 1, CurDir: 2, ParentDir: 3, Normal: 4 };
const PREFIX_ORDER: Readonly<Record<Prefix["tag"], number>> = { Verbatim: 0, VerbatimUNC: 1, VerbatimDisk: 2, DeviceNS: 3, UNC: 4, Disk: 5 };

function ordering(compared: number): Ordering {
	return compared < 0 ? "Less" : compared > 0 ? "Greater" : "Equal";
}

/** `Prefix`'s derived `Ord`: its variant, then what it holds, in order. */
export function comparePrefixes(left: Prefix, right: Prefix): Ordering {
	if (left.tag !== right.tag) return ordering(PREFIX_ORDER[left.tag] - PREFIX_ORDER[right.tag]);
	switch (left.tag) {
		case "VerbatimDisk":
		case "Disk":
			return right.tag === left.tag ? ordering(left[0] - right[0]) : "Equal";
		case "Verbatim":
		case "DeviceNS":
			return right.tag === left.tag ? ordering(compareBytes(left[0], right[0])) : "Equal";
		case "VerbatimUNC":
		case "UNC": {
			if (right.tag !== left.tag) return "Equal";
			const first = compareBytes(left[0], right[0]);
			return ordering(first === 0 ? compareBytes(left[1], right[1]) : first);
		}
	}
}

/** `Component`'s derived `Ord`; a prefix component compares by what it was parsed as. */
export function compareComponent(left: Component, right: Component): Ordering {
	if (left.tag !== right.tag) return ordering(VARIANT_ORDER[left.tag] - VARIANT_ORDER[right.tag]);
	if (left.tag === "Normal" && right.tag === "Normal") return ordering(compareBytes(left[0], right[0]));
	if (left.tag === "Prefix" && right.tag === "Prefix") return comparePrefixes(left[0].parsed, right[0].parsed);
	return "Equal";
}

export function componentEq(left: Component, right: Component): boolean {
	return compareComponent(left, right) === "Equal";
}

/** `PartialEq for Components`: the bytes left alike where both ends allow it, else each from the back. */
export function componentsEq(left: Components, right: Components): boolean {
	if (
		left.end - left.start === right.end - right.start &&
		left.front === right.front &&
		left.back === BODY &&
		right.back === BODY &&
		equalBytes(left.path.slice(left.start, left.end), right.path.slice(right.start, right.end))
	) {
		return true;
	}
	const ours = left.clone();
	const theirs = right.clone();
	for (;;) {
		const mine = ours.nextBack();
		const other = theirs.nextBack();
		if (mine === null || other === null) return mine === null && other === null;
		if (!componentEq(mine, other)) return false;
	}
}

/** `compare_components`: the bytes alike up to the separator before they differ, then each component. */
export function compareComponents(left: Components, right: Components): Ordering {
	const ours = left.clone();
	const theirs = right.clone();
	if (ours.front === theirs.front) {
		const length = ours.end - ours.start;
		const otherLength = theirs.end - theirs.start;
		const shared = Math.min(length, otherLength);
		let difference = shared;
		for (let index = 0; index < shared; index += 1) {
			if (ours.path[ours.start + index] !== theirs.path[theirs.start + index]) {
				difference = index;
				break;
			}
		}
		if (difference === shared && length === otherLength) return "Equal";
		let separator = -1;
		for (let index = difference - 1; index >= 0; index -= 1) {
			if (ours.path[ours.start + index] === SEPARATOR) {
				separator = index;
				break;
			}
		}
		if (separator !== -1) {
			ours.start += separator + 1;
			ours.front = BODY;
			theirs.start += separator + 1;
			theirs.front = BODY;
		}
	}
	for (;;) {
		const mine = ours.next();
		const other = theirs.next();
		if (mine === null) return other === null ? "Equal" : "Less";
		if (other === null) return "Greater";
		const order = compareComponent(mine, other);
		if (order !== "Equal") return order;
	}
}

/** A state by its discriminant, as a worker's message carries it. */
function stateOf(discriminant: number): State {
	if (discriminant === START_DIR || discriminant === BODY || discriminant === DONE) return discriminant;
	return panic(`rydshift: a worker's message holds a path's components in no state there is (${discriminant})`);
}

/** The components of `path` that stand where a copy of some stood, each end's state by its discriminant. */
export function componentsAt(path: readonly number[], start: number, end: number, hasPhysicalRoot: boolean, front: number, back: number): Components {
	return new Components(path, start, end, hasPhysicalRoot, stateOf(front), stateOf(back));
}

/** `path::Iter`: the components, each as its `OsStr`. */
export class PathIter extends Iter<OsBytes> implements DoubleEndedIter<OsBytes> {
	constructor(readonly inner: Components) {
		super();
	}

	next(): Option<OsBytes> {
		const component = this.inner.next();
		return component === null ? null : componentBytes(component);
	}

	override nextBack(): Option<OsBytes> {
		const component = this.inner.nextBack();
		return component === null ? null : componentBytes(component);
	}

	asPath(): OsBytes {
		return this.inner.asPath();
	}

	clone(): PathIter {
		return new PathIter(this.inner.clone());
	}
}

/** `Path::parent`: what is left once its last component is taken from the back, if it has one. */
export function parent(path: readonly number[]): Option<OsBytes> {
	const left = components(path);
	const last = left.nextBack();
	if (last === null || last.tag === "Prefix" || last.tag === "RootDir") return null;
	return left.asPath();
}

/** `path::Ancestors`: the path, then each parent. */
export class Ancestors extends Iter<OsBytes> {
	constructor(public following: Option<OsBytes>) {
		super();
	}

	next(): Option<OsBytes> {
		const yielded = this.following;
		this.following = yielded === null ? null : parent(yielded);
		return yielded;
	}

	clone(): Ancestors {
		return new Ancestors(this.following);
	}
}

/** `Prefix::is_verbatim`. */
export function isVerbatim(prefix: Prefix): boolean {
	return prefix.tag === "Verbatim" || prefix.tag === "VerbatimUNC" || prefix.tag === "VerbatimDisk";
}

/** `PrefixComponent::kind`. */
export function prefixKind(prefix: PrefixComponent): Prefix {
	return prefix.parsed;
}

/** `PrefixComponent::as_os_str`. */
export function prefixBytes(prefix: PrefixComponent): OsBytes {
	return prefix.raw;
}

/** `Components::as_path` and `Iter::as_path`. */
export function asPath(iterator: Components | PathIter): OsBytes {
	return iterator.asPath();
}
