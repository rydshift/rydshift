// The codecs of `std::fs`'s values a worker's message carries, each by what it holds: what
// `stat` gave, a file's type and permissions, the options of a file and of a directory made, the
// times to set, and a directory's entry. A file is a descriptor of this side's and a directory's
// stream an object of its host, so neither crosses.

import { OpenOptions } from "../fs/file.ts";
import { FileTimes } from "../fs/file-io.ts";
import { DirBuilder } from "../fs/functions.ts";
import { FileType, Metadata, Permissions } from "../fs/metadata.ts";
import { DirEntry } from "../fs/read-dir.ts";
import { osBuffer } from "./paths.ts";
import { systemTime } from "./values.ts";
import { option, readI32, readI64, readU32, readU64, readU8, type Wire, writeI32, writeI64, writeU32, writeU64, writeU8 } from "./wire.ts";

/** Each count `stat` gave, then each time in nanoseconds, in the order they are written. */
export const metadata: Wire<Metadata> = {
	encode(writer, value) {
		const stats = value.stats;
		for (const count of [stats.dev, stats.ino, stats.mode, stats.nlink, stats.uid, stats.gid, stats.rdev, stats.size, stats.blksize, stats.blocks]) {
			writeU64(writer, BigInt.asUintN(64, count));
		}
		for (const time of [stats.atimeNs, stats.mtimeNs, stats.ctimeNs, stats.birthtimeNs]) writeI64(writer, BigInt.asIntN(64, time));
		return undefined;
	},
	decode: (reader) =>
		new Metadata({
			dev: readU64(reader),
			ino: readU64(reader),
			mode: readU64(reader),
			nlink: readU64(reader),
			uid: readU64(reader),
			gid: readU64(reader),
			rdev: readU64(reader),
			size: readU64(reader),
			blksize: readU64(reader),
			blocks: readU64(reader),
			atimeNs: readI64(reader),
			mtimeNs: readI64(reader),
			ctimeNs: readI64(reader),
			birthtimeNs: readI64(reader),
		}),
};

export const fileType: Wire<FileType> = {
	encode: (writer, value) => writeU32(writer, value.mode),
	decode: (reader) => new FileType(readU32(reader)),
};

export const permissions: Wire<Permissions> = {
	encode: (writer, value) => writeU32(writer, value.mode),
	decode: (reader) => new Permissions(readU32(reader)),
};

const flag = (value: boolean): number => (value ? 1 : 0);

export const openOptions: Wire<OpenOptions> = {
	encode(writer, value) {
		for (const set of [value.read, value.write, value.append, value.truncate, value.create, value.createNew]) writeU8(writer, flag(set));
		writeI32(writer, value.customFlags);
		return writeU32(writer, value.mode);
	},
	decode(reader) {
		const options = new OpenOptions();
		options.read = readU8(reader) === 1;
		options.write = readU8(reader) === 1;
		options.append = readU8(reader) === 1;
		options.truncate = readU8(reader) === 1;
		options.create = readU8(reader) === 1;
		options.createNew = readU8(reader) === 1;
		options.customFlags = readI32(reader);
		options.mode = readU32(reader);
		return options;
	},
};

export const dirBuilder: Wire<DirBuilder> = {
	encode(writer, value) {
		writeU8(writer, flag(value.recursive));
		return writeU32(writer, value.mode);
	},
	decode(reader) {
		const builder = new DirBuilder();
		builder.recursive = readU8(reader) === 1;
		builder.mode = readU32(reader);
		return builder;
	},
};

const time = option(systemTime);

export const fileTimes: Wire<FileTimes> = {
	encode(writer, value) {
		time.encode(writer, value.accessed);
		return time.encode(writer, value.modified);
	},
	decode: (reader) => new FileTimes(time.decode(reader), time.decode(reader)),
};

const namedType = option(fileType);

/** The directory it was read from, its name, and the type its stream named, where it named one. */
export const dirEntry: Wire<DirEntry> = {
	encode(writer, value) {
		osBuffer.encode(writer, value.root);
		osBuffer.encode(writer, value.name);
		return namedType.encode(writer, value.type);
	},
	decode: (reader) => new DirEntry(osBuffer.decode(reader), osBuffer.decode(reader), namedType.decode(reader)),
};
