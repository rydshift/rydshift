// Paths for a program that reads the address of text: each part of a path a call gives, its parent,
// its name and the parts of that, what is left past a prefix and each component, is laid where its
// bytes lie in the path, as Rust's are views of the path's bytes. What a root, a `.` and a `..`
// component view lies in storage of its own, the same each time, as Rust's literals do.

import type { Option } from "../option/option.ts";
import type { Result } from "../result/result.ts";
import { ok } from "../result/result.ts";
import { Ancestors, type Component, componentBytes, components, Components, parent, PathIter } from "./components.ts";
import type { OsBytes } from "./os-str.ts";
import { extension, fileNameAt, filePrefix, fileStem, type StripPrefixError, stripPrefix, strippedOf, trimTrailingSep } from "./path.ts";
import { viewAt } from "./placed-os-str.ts";

/** `Path::parent`: what is left once the last component is taken, which starts where the path does. */
export function placedParent(path: readonly number[]): Option<OsBytes> {
	const above = parent(path);
	return above === null ? null : viewAt(above, path, 0);
}

export function placedFileName(path: readonly number[]): Option<OsBytes> {
	const named = fileNameAt(path);
	return named === null ? null : viewAt(named[1], path, named[0]);
}

/** `file_stem`: the name up to its last dot, from where the name starts. */
export function placedFileStem(path: readonly number[]): Option<OsBytes> {
	const named = fileNameAt(path);
	const stem = fileStem(path);
	return named === null || stem === null ? null : viewAt(stem, path, named[0]);
}

/** `file_prefix`: the name up to its first dot past its first byte, from where the name starts. */
export function placedFilePrefix(path: readonly number[]): Option<OsBytes> {
	const named = fileNameAt(path);
	const prefix = filePrefix(path);
	return named === null || prefix === null ? null : viewAt(prefix, path, named[0]);
}

/** `extension`: what follows the name's last dot, which ends where the name does. */
export function placedExtension(path: readonly number[]): Option<OsBytes> {
	const named = fileNameAt(path);
	const extended = extension(path);
	if (named === null || extended === null) return null;
	const [start, name] = named;
	return viewAt(extended, path, start + name.length - extended.length);
}

export function placedStripPrefix(path: readonly number[], base: readonly number[]): Result<OsBytes, StripPrefixError> {
	const left = strippedOf(path, base);
	if (left === null) return stripPrefix(path, base);
	const [start, end] = left.asPathRange();
	return ok(viewAt(path.slice(start, end), path, start));
}

/** `trim_prefix`: what is left past `base`, or the whole path where it does not start with it. */
export function placedTrimPrefix(path: OsBytes, base: readonly number[]): OsBytes {
	const left = strippedOf(path, base);
	if (left === null) return path;
	const [start, end] = left.asPathRange();
	return viewAt(path.slice(start, end), path, start);
}

/** `trim_trailing_sep`: the path, or what starts it, short of its separators at the end. */
export function placedTrimTrailingSep(path: OsBytes): OsBytes {
	return viewAt(trimTrailingSep(path), path, 0);
}

const ROOT_DIR: OsBytes = [0x2f];
const CUR_DIR: OsBytes = [0x2e];
const PARENT_DIR: OsBytes = [0x2e, 0x2e];

/** `Component::as_os_str`: a name where it lies in its path, any other component its literal. */
export function placedComponentBytes(component: Component): OsBytes {
	switch (component.tag) {
		case "RootDir":
			return ROOT_DIR;
		case "CurDir":
			return CUR_DIR;
		case "ParentDir":
			return PARENT_DIR;
		case "Prefix":
		case "Normal":
			return componentBytes(component);
	}
}

/** `component`, `start` bytes into `path`: a name is laid where it lies there. */
function placeName(component: Option<Component>, path: readonly number[], start: number): void {
	if (component !== null && component.tag === "Normal") viewAt(component[0], path, start);
}

/** `path::Components` whose names, and what `as_path` leaves, lie where they do in the path. */
export class PlacedComponents extends Components {
	override parseNext(): [number, Option<Component>] {
		const parsed = super.parseNext();
		placeName(parsed[1], this.path, this.start);
		return parsed;
	}

	override parseNextBack(): [number, Option<Component>, number] {
		const parsed = super.parseNextBack();
		placeName(parsed[1], this.path, parsed[2]);
		return parsed;
	}

	override clone(): PlacedComponents {
		return new PlacedComponents(this.path, this.start, this.end, this.hasPhysicalRoot, this.front, this.back);
	}

	override asPath(): OsBytes {
		const [start, end] = this.asPathRange();
		return viewAt(this.path.slice(start, end), this.path, start);
	}
}

/** `Path::components`, placed. */
export function placedComponents(path: readonly number[]): PlacedComponents {
	const plain = components(path);
	return new PlacedComponents(plain.path, plain.start, plain.end, plain.hasPhysicalRoot, plain.front, plain.back);
}

/** `path::Iter` whose components are each as `placedComponentBytes` gives it. */
export class PlacedPathIter extends PathIter {
	override next(): Option<OsBytes> {
		const component = this.inner.next();
		return component === null ? null : placedComponentBytes(component);
	}

	override nextBack(): Option<OsBytes> {
		const component = this.inner.nextBack();
		return component === null ? null : placedComponentBytes(component);
	}

	override clone(): PlacedPathIter {
		return new PlacedPathIter(this.inner.clone());
	}
}

/** `Path::iter`, placed. */
export function placedIter(path: readonly number[]): PlacedPathIter {
	return new PlacedPathIter(placedComponents(path));
}

/** `path::Ancestors` whose every parent lies where it does in the path. */
export class PlacedAncestors extends Ancestors {
	override next(): Option<OsBytes> {
		const yielded = this.following;
		this.following = yielded === null ? null : placedParent(yielded);
		return yielded;
	}

	override clone(): PlacedAncestors {
		return new PlacedAncestors(this.following);
	}
}

/** `Path::ancestors`, placed. */
export function placedAncestors(path: OsBytes): PlacedAncestors {
	return new PlacedAncestors(path);
}
