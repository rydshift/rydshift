import { describe, expect, it } from "vitest";
import { AF_INET, AF_UNIX, autobound, unixNameOf, unnamedBytes } from "../src/island/system/addresses.ts";
import { Errno } from "../src/island/system/protocol.ts";

/** A `sockaddr_un` of `family` with `path` after it, as the island's C library lays one out. */
function sockaddr(family: number, path: readonly number[]): Uint8Array {
	const bytes = new Uint8Array(2 + path.length);
	new DataView(bytes.buffer).setUint16(0, family, true);
	bytes.set(path, 2);
	return bytes;
}

const encoded = (text: string): number[] => [...new TextEncoder().encode(text)];

describe("a Unix socket's name", () => {
	it("is a path to its first NUL, given back with one NUL after it", () => {
		const name = unixNameOf(sockaddr(AF_UNIX, [...encoded("/tmp/a.sock"), 0, 0x78, 0x79]));
		expect(name).toEqual({ path: "/tmp/a.sock", bytes: sockaddr(AF_UNIX, [...encoded("/tmp/a.sock"), 0]) });
	});

	it("is a path where no NUL ends it", () => {
		const name = unixNameOf(sockaddr(AF_UNIX, encoded("relative")));
		expect(name).toEqual({ path: "relative", bytes: sockaddr(AF_UNIX, [...encoded("relative"), 0]) });
	});

	it("is abstract after a leading NUL, every byte after it its own", () => {
		const given = sockaddr(AF_UNIX, [0, ...encoded("name"), 0, 0x61]);
		expect(unixNameOf(given)).toEqual({ path: "\0name\0a", bytes: given });
	});

	it("is none where the address holds its family alone", () => {
		expect(unixNameOf(unnamedBytes())).toBeUndefined();
		expect(unnamedBytes()).toEqual(sockaddr(AF_UNIX, []));
	});

	it("is refused for another family, too short or too long an address", () => {
		expect(unixNameOf(sockaddr(AF_INET, encoded("/tmp/a")))).toBe(Errno.INVAL);
		expect(unixNameOf(new Uint8Array([AF_UNIX]))).toBe(Errno.INVAL);
		expect(unixNameOf(sockaddr(AF_UNIX, new Array<number>(109).fill(0x61)))).toBe(Errno.INVAL);
		expect(unixNameOf(sockaddr(AF_UNIX, new Array<number>(108).fill(0x61)))).toEqual({
			path: "a".repeat(108),
			bytes: sockaddr(AF_UNIX, [...new Array<number>(108).fill(0x61), 0]),
		});
	});

	it("is unsupported where it is not UTF-8, which Node names no socket by", () => {
		expect(unixNameOf(sockaddr(AF_UNIX, [0x2f, 0xff, 0xfe]))).toBe(Errno.NOTSUP);
		expect(unixNameOf(sockaddr(AF_UNIX, [0, 0xc3]))).toBe(Errno.NOTSUP);
	});

	it("bound by none is an abstract name of five hexadecimal digits, as Linux gives", () => {
		const name = autobound();
		expect(name.path).toMatch(/^\0[0-9a-f]{5}$/);
		expect(unixNameOf(name.bytes)).toEqual(name);
	});
});
