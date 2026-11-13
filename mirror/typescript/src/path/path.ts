// `path::Path` and `path::PathBuf` on Unix: the bytes of an `OsStr`, read as components. What a
// path says of itself is read off `Components`, and a buffer is changed as Rust's changes its
// `OsString`, so its room grows as Rust's does.

import type { Cow } from "../borrow/cow.ts";
import { Formatter, StringSink } from "../fmt/fmt.ts";
import { FORMATTED, panic } from "../lang/panic.ts";
import { stdLocations } from "../lang/std-locations.ts";
import type { Option } from "../option/index.ts";
import type { Result } from "../result/index.ts";
import { err, ok } from "../result/result.ts";
import { reservedExactly } from "../vec/capacity.ts";
import { Ancestors, type Component, componentBytes, componentEq, components, Components, parent, PathIter } from "./components.ts";
import { debugOsStr } from "./display.ts";
import { newOsString, type OsBytes, push, toOsString, withCapacity } from "./os-str.ts";

const SEPARATOR = 0x2f;
const DOT = 0x2e;

/** `path::StripPrefixError`, which holds nothing. */
export class StripPrefixError {}

/** `path::NormalizeError` (unstable `normalize_lexically`), which holds nothing. */
export class NormalizeError {}

const STRIP_PREFIX_ERROR = new StripPrefixError();
const NORMALIZE_ERROR = new NormalizeError();

export function isAbsolute(path: readonly number[]): boolean {
	return hasRoot(path);
}

export function isRelative(path: readonly number[]): boolean {
	return !isAbsolute(path);
}

export function hasRoot(path: readonly number[]): boolean {
	return components(path).hasRoot();
}

export function isEmpty(path: readonly number[]): boolean {
	return path.length === 0;
}

export { components, parent };

export function iter(path: readonly number[]): PathIter {
	return new PathIter(components(path));
}

export function ancestors(path: OsBytes): Ancestors {
	return new Ancestors(path);
}

/** Where the path's file name starts and ends, and its bytes: its last component, if it is a name. */
function fileNameAt(path: readonly number[]): Option<[number, OsBytes]> {
	const left = components(path);
	const last = left.nextBack();
	return last !== null && last.tag === "Normal" ? [left.lastBackStart, last[0]] : null;
}

export function fileName(path: readonly number[]): Option<OsBytes> {
	return fileNameAt(path)?.[1] ?? null;
}

/** Where `rsplit_file_at_dot` splits a name: at its last dot, unless that starts it or it is `..`. */
function lastDot(name: readonly number[]): number {
	if (name.length === 2 && name[0] === DOT && name[1] === DOT) return -1;
	const dot = name.lastIndexOf(DOT);
	return dot <= 0 ? -1 : dot;
}

export function fileStem(path: readonly number[]): Option<OsBytes> {
	const name = fileName(path);
	if (name === null) return null;
	const dot = lastDot(name);
	return dot === -1 ? name : name.slice(0, dot);
}

export function extension(path: readonly number[]): Option<OsBytes> {
	const name = fileName(path);
	if (name === null) return null;
	const dot = lastDot(name);
	return dot === -1 ? null : name.slice(dot + 1);
}

/** `file_prefix`: the name up to its first dot past its first byte. */
export function filePrefix(path: readonly number[]): Option<OsBytes> {
	const name = fileName(path);
	if (name === null) return null;
	if (name.length === 2 && name[0] === DOT && name[1] === DOT) return name;
	const dot = name.indexOf(DOT, 1);
	return dot === -1 ? name : name.slice(0, dot);
}

/** `iter_after`: what is left of `iterator` once `prefix` is its start, from the back where asked. */
function after(iterator: Components, prefix: Components, fromBack: boolean): Option<Components> {
	let left = iterator;
	for (;;) {
		const following = left.clone();
		const mine = fromBack ? following.nextBack() : following.next();
		const theirs = fromBack ? prefix.nextBack() : prefix.next();
		if (theirs === null) return left;
		if (mine === null || !componentEq(mine, theirs)) return null;
		left = following;
	}
}

export function stripPrefix(path: readonly number[], base: readonly number[]): Result<OsBytes, StripPrefixError> {
	const left = after(components(path), components(base), false);
	return left === null ? err(STRIP_PREFIX_ERROR) : ok(left.asPath());
}

/** `trim_prefix`: what is left past `base`, or the whole path where it does not start with it. */
export function trimPrefix(path: OsBytes, base: readonly number[]): OsBytes {
	const left = after(components(path), components(base), false);
	return left === null ? path : left.asPath();
}

export function startsWith(path: readonly number[], base: readonly number[]): boolean {
	return after(components(path), components(base), false) !== null;
}

export function endsWith(path: readonly number[], child: readonly number[]): boolean {
	return after(components(path), components(child), true) !== null;
}

export function hasTrailingSep(path: readonly number[]): boolean {
	return path.length > 0 && path[path.length - 1] === SEPARATOR;
}

/** `trim_trailing_sep`: its separators at the end gone, but for the root's. */
export function trimTrailingSep(path: OsBytes): OsBytes {
	if (!hasTrailingSep(path) || (hasRoot(path) && parent(path) === null)) return path;
	let end = path.length;
	while (end > 0 && path[end - 1] === SEPARATOR) end -= 1;
	return path.slice(0, end);
}

export function withTrailingSep(path: OsBytes): Cow<OsBytes, OsBytes> {
	return hasTrailingSep(path) ? { tag: "Borrowed", 0: path } : { tag: "Owned", 0: join(path, []) };
}

export function toPathBuf(path: readonly number[]): OsBytes {
	return toOsString(path);
}

/** `PathBuf::push`: a path with a root takes its place; any other follows a separator. */
export function pushPath(buffer: OsBytes, path: readonly number[]): undefined {
	const needSeparator = buffer.length > 0 && buffer[buffer.length - 1] !== SEPARATOR;
	if (isAbsolute(path)) buffer.length = 0;
	else if (needSeparator) push(buffer, [SEPARATOR]);
	return push(buffer, path);
}

/** `PathBuf::pop`: cut to its parent, if it has one. */
export function pop(buffer: OsBytes): boolean {
	const above = parent(buffer);
	if (above === null) return false;
	buffer.length = above.length;
	return true;
}

/** `validate_extension`, whose panic Rust raises in `path.rs`. */
function validateExtension(extension: readonly number[]): undefined {
	if (!extension.includes(SEPARATOR)) return undefined;
	const sink = new StringSink();
	debugOsStr(extension, new Formatter(undefined, sink));
	panic(`extension cannot contain path separators: ${sink.text}`, FORMATTED, "report", stdLocations().text.pathValidateExtension);
}

/** The extension pushed after a dot, with room for both reserved exactly first. */
function pushExtension(buffer: OsBytes, extension: readonly number[]): undefined {
	reservedExactly(buffer, extension.length + 1);
	push(buffer, [DOT]);
	return push(buffer, extension);
}

export function setFileName(buffer: OsBytes, name: readonly number[]): undefined {
	if (fileName(buffer) !== null) pop(buffer);
	return pushPath(buffer, name);
}

/** `set_extension`: cut after the stem, then the extension where it is not empty. */
export function setExtension(buffer: OsBytes, extension: readonly number[]): boolean {
	validateExtension(extension);
	const named = fileNameAt(buffer);
	if (named === null) return false;
	const [start, name] = named;
	const dot = lastDot(name);
	buffer.length = start + (dot === -1 ? name.length : dot);
	if (extension.length > 0) pushExtension(buffer, extension);
	return true;
}

/** `add_extension`: cut after the name, then the extension where it is not empty. */
export function addExtension(buffer: OsBytes, extension: readonly number[]): boolean {
	validateExtension(extension);
	const named = fileNameAt(buffer);
	if (named === null) return false;
	if (extension.length > 0) {
		const [start, name] = named;
		buffer.length = start + name.length;
		pushExtension(buffer, extension);
	}
	return true;
}

export function join(path: readonly number[], other: readonly number[]): OsBytes {
	const buffer = toPathBuf(path);
	pushPath(buffer, other);
	return buffer;
}

export function withFileName(path: readonly number[], name: readonly number[]): OsBytes {
	const buffer = toPathBuf(path);
	setFileName(buffer, name);
	return buffer;
}

/** `with_extension`: a buffer of exactly the room the new path takes, then `set_extension`. */
export function withExtension(path: readonly number[], extension: readonly number[]): OsBytes {
	const previous = extensionLength(path);
	const kept = previous === null ? path : path.slice(0, path.length - previous);
	const room = previous === null ? path.length + extension.length + 1 : path.length + extension.length - previous;
	const buffer = withCapacity(room);
	push(buffer, kept);
	setExtension(buffer, extension);
	return buffer;
}

function extensionLength(path: readonly number[]): Option<number> {
	return extension(path)?.length ?? null;
}

export function withAddedExtension(path: readonly number[], extension: readonly number[]): OsBytes {
	const buffer = toPathBuf(path);
	addExtension(buffer, extension);
	return buffer;
}

export function pushTrailingSep(buffer: OsBytes): undefined {
	return hasTrailingSep(buffer) ? undefined : pushPath(buffer, []);
}

export function popTrailingSep(buffer: OsBytes): undefined {
	buffer.length = trimTrailingSep(buffer).length;
	return undefined;
}

export function setTrailingSep(buffer: OsBytes, trailing: boolean): undefined {
	return trailing ? pushTrailingSep(buffer) : popTrailingSep(buffer);
}

/** `normalize_lexically` (unstable): `.` dropped and `..` taking the name before it away. */
export function normalizeLexically(path: readonly number[]): Result<OsBytes, NormalizeError> {
	const lexical = newOsString();
	const left = components(path);
	let first: Option<Component> = left.clone().next();
	if (first === null) return ok(lexical);
	let root = 0;
	if (first.tag === "ParentDir") return err(NORMALIZE_ERROR);
	if (first.tag === "RootDir" || first.tag === "CurDir") {
		pushPath(lexical, componentBytes(first));
		left.next();
		root = lexical.length;
	} else if (first.tag === "Prefix") {
		pushPath(lexical, first[0].raw);
		left.next();
		first = left.clone().next();
		if (first !== null && first.tag === "RootDir") {
			pushPath(lexical, componentBytes(first));
			left.next();
		}
		root = lexical.length;
	}
	for (let component = left.next(); component !== null; component = left.next()) {
		switch (component.tag) {
			case "RootDir":
				throw new Error("rydshift: a root after a path's start");
			case "Prefix":
				return err(NORMALIZE_ERROR);
			case "CurDir":
				continue;
			case "ParentDir":
				if (lexical.length === root) return err(NORMALIZE_ERROR);
				pop(lexical);
				continue;
			case "Normal":
				pushPath(lexical, component[0]);
				continue;
		}
	}
	return ok(lexical);
}

/** `PathBuf::from_iter` and `extend`: each pushed in turn. */
export function extendPaths(buffer: OsBytes, paths: Iterable<readonly number[]>): undefined {
	for (const path of paths) pushPath(buffer, path);
	return undefined;
}

export function fromPaths(paths: Iterable<readonly number[]>): OsBytes {
	const buffer = newOsString();
	extendPaths(buffer, paths);
	return buffer;
}
