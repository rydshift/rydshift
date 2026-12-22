// The codecs of operating-system text and paths a worker's message carries: the text as its
// bytes, a buffer with its room, and what a path is made of, each read back as it was written.

import type { Component, Prefix } from "../path/components.ts";
import { PrefixComponent } from "../path/components.ts";
import type { OsBytes } from "../path/os-str.ts";
import { NormalizeError, StripPrefixError } from "../path/path.ts";
import { u8 } from "./codec.ts";
import { readVariant, unit, type Wire, writeVariant } from "./wire.ts";
import { ownedVec, vec } from "./runs.ts";

/** An `OsStr`, a `Path`, or what writes one: its bytes. */
export const osBytes: Wire<OsBytes> = vec(u8);

/** An `OsString` or a `PathBuf`: its bytes and the room they grow in. */
export const osBuffer: Wire<OsBytes> = ownedVec(u8);

const PREFIXES: readonly Prefix["tag"][] = ["Verbatim", "VerbatimUNC", "VerbatimDisk", "DeviceNS", "UNC", "Disk"];

export const pathPrefix: Wire<Prefix> = {
	encode(writer, prefix) {
		writeVariant(writer, PREFIXES.indexOf(prefix.tag));
		switch (prefix.tag) {
			case "VerbatimDisk":
			case "Disk":
				return u8.encode(writer, prefix[0]);
			case "Verbatim":
			case "DeviceNS":
				return osBytes.encode(writer, prefix[0]);
			case "VerbatimUNC":
			case "UNC":
				osBytes.encode(writer, prefix[0]);
				return osBytes.encode(writer, prefix[1]);
		}
	},
	decode(reader): Prefix {
		const tag = PREFIXES[readVariant(reader)];
		if (tag === "VerbatimDisk") return { tag, 0: u8.decode(reader) };
		if (tag === "Disk") return { tag, 0: u8.decode(reader) };
		if (tag === "Verbatim") return { tag, 0: osBytes.decode(reader) };
		if (tag === "DeviceNS") return { tag, 0: osBytes.decode(reader) };
		if (tag === "VerbatimUNC" || tag === "UNC") {
			const server = osBytes.decode(reader);
			const share = osBytes.decode(reader);
			if (tag === "UNC") return { tag, 0: server, 1: share };
			return { tag, 0: server, 1: share };
		}
		throw new Error("rydshift: a message's path prefix of no variant");
	},
};

export const prefixComponent: Wire<PrefixComponent> = {
	encode(writer, prefix) {
		osBytes.encode(writer, prefix.raw);
		pathPrefix.encode(writer, prefix.parsed);
	},
	decode(reader) {
		const raw = osBytes.decode(reader);
		return new PrefixComponent(raw, pathPrefix.decode(reader));
	},
};

const COMPONENTS: readonly Component["tag"][] = ["Prefix", "RootDir", "CurDir", "ParentDir", "Normal"];

export const pathComponent: Wire<Component> = {
	encode(writer, component) {
		writeVariant(writer, COMPONENTS.indexOf(component.tag));
		if (component.tag === "Normal") return osBytes.encode(writer, component[0]);
		if (component.tag === "Prefix") return prefixComponent.encode(writer, component[0]);
		return undefined;
	},
	decode(reader): Component {
		const tag = COMPONENTS[readVariant(reader)];
		if (tag === "Normal") return { tag, 0: osBytes.decode(reader) };
		if (tag === "Prefix") return { tag, 0: prefixComponent.decode(reader) };
		if (tag === "RootDir") return { tag };
		if (tag === "CurDir") return { tag };
		if (tag === "ParentDir") return { tag };
		throw new Error("rydshift: a message's path component of no variant");
	},
};

const STRIP_PREFIX_ERROR = new StripPrefixError();
const NORMALIZE_ERROR = new NormalizeError();

export const stripPrefixError: Wire<StripPrefixError> = {
	encode: (writer) => unit.encode(writer, undefined),
	decode: () => STRIP_PREFIX_ERROR,
};

export const normalizeError: Wire<NormalizeError> = {
	encode: (writer) => unit.encode(writer, undefined),
	decode: () => NORMALIZE_ERROR,
};
