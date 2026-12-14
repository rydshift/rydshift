import { describe, expect, it } from "vitest";
import { makeDirectory, rename } from "../src/island/system/files.ts";
import { Errno } from "../src/island/system/protocol.ts";
import { DirectoryEntry, Table } from "../src/island/system/table.ts";

const STDOUT = 1;
const MISSING = 9;
const MODE = 0o777;
const name = new TextEncoder().encode("name");
const nameless = new Uint8Array();

describe("the worker's table of an island's descriptors", () => {
	it("holds a standard stream under its number until the island closes it", () => {
		const table = new Table();
		const stream = table.get(STDOUT);
		expect(stream?.kind).toBe("stdio");
		if (stream !== undefined) expect(table.get(table.add(stream))).toBe(stream);
		table.released.add(STDOUT);
		expect(table.get(STDOUT)).toBe(undefined);
	});

	it("says a standard stream is no directory, as Linux does, and a number nothing holds no descriptor", () => {
		const table = new Table();
		const directory = table.add(new DirectoryEntry(-1, Uint8Array.of(0x2f), 0, undefined));
		expect(makeDirectory(table, STDOUT, name, MODE).errno).toBe(Errno.NOTDIR);
		expect(makeDirectory(table, MISSING, name, MODE).errno).toBe(Errno.BADF);
		expect(makeDirectory(table, MISSING, nameless, MODE).errno).toBe(Errno.NOENT);
		expect(rename(table, STDOUT, name, MISSING, name).errno).toBe(Errno.NOTDIR);
		expect(rename(table, MISSING, name, STDOUT, name).errno).toBe(Errno.BADF);
		expect(rename(table, directory, name, STDOUT, name).errno).toBe(Errno.NOTDIR);
	});
});
