import { describe, expect, it } from "vitest";
import { AF_INET, AF_INET6 } from "../src/island/system/addresses.ts";
import { bindDatagram, closeDatagram } from "../src/island/system/datagrams.ts";
import { getOption, setOption } from "../src/island/system/options.ts";
import { Errno } from "../src/island/system/protocol.ts";
import { DatagramEntry, StreamEntry } from "../src/island/system/table.ts";

const IPPROTO_IP = 0;
const IPPROTO_IPV6 = 41;
const IP_TTL = 2;
const IP_MULTICAST_TTL = 33;
const IP_MULTICAST_LOOP = 34;
const IP_ADD_MEMBERSHIP = 35;
const IP_DROP_MEMBERSHIP = 36;
const IPV6_UNICAST_HOPS = 16;

const group = [239, 77, 13, 8];
const loopback = [127, 0, 0, 1];

function int(value: number): Uint8Array {
	const bytes = new Uint8Array(4);
	new DataView(bytes.buffer).setInt32(0, value, true);
	return bytes;
}

/** The value of the option `name`, as a number. */
function read(entry: DatagramEntry, name: number): number | undefined {
	const bytes = getOption(entry, IPPROTO_IP, name, 4).bytes;
	return bytes === undefined ? undefined : new DataView(bytes.buffer).getInt32(0, true);
}

describe("a datagram socket's groups", () => {
	it("are joined once it is bound, and refused as Linux refuses them before and after", async () => {
		const entry = new DatagramEntry(AF_INET, 0);
		const request = Uint8Array.from([...group, ...loopback]);
		const join = (): number => setOption(entry, IPPROTO_IP, IP_ADD_MEMBERSHIP, request).errno;
		const leave = (): number => setOption(entry, IPPROTO_IP, IP_DROP_MEMBERSHIP, request).errno;
		expect([leave(), join(), join()]).toStrictEqual([Errno.ADDRNOTAVAIL, Errno.SUCCESS, Errno.ADDRINUSE]);
		expect((await bindDatagram(entry, { family: AF_INET, host: "0.0.0.0", port: 0 })).errno).toBe(Errno.SUCCESS);
		expect([join(), leave(), leave()]).toStrictEqual([Errno.ADDRINUSE, Errno.SUCCESS, Errno.ADDRNOTAVAIL]);
		expect(setOption(entry, IPPROTO_IP, IP_ADD_MEMBERSHIP, Uint8Array.from([...group, 192, 0, 2, 1])).errno).toBe(Errno.NODEV);
		expect(setOption(entry, IPPROTO_IP, IP_ADD_MEMBERSHIP, Uint8Array.from([...loopback, ...loopback])).errno).toBe(Errno.INVAL);
		expect(setOption(entry, IPPROTO_IP, IP_ADD_MEMBERSHIP, Uint8Array.from(group)).errno).toBe(Errno.INVAL);
		closeDatagram(entry);
	});

	it("are none of a stream's", () => {
		const entry = new StreamEntry(AF_INET, 0);
		expect(setOption(entry, IPPROTO_IP, IP_ADD_MEMBERSHIP, Uint8Array.from([...group, ...loopback])).errno).toBe(Errno.PROTO);
		expect(setOption(entry, IPPROTO_IP, IP_MULTICAST_TTL, int(3)).errno).toBe(Errno.INVAL);
	});
});

describe("a socket's limits of hops", () => {
	it("are kept within Linux's bounds, and -1 is the system's own", () => {
		const entry = new DatagramEntry(AF_INET, 0);
		const set = (name: number, value: number): number => setOption(entry, IPPROTO_IP, name, int(value)).errno;
		expect([set(IP_TTL, 0), set(IP_TTL, 256), set(IP_TTL, 9), read(entry, IP_TTL)]).toStrictEqual([Errno.INVAL, Errno.INVAL, Errno.SUCCESS, 9]);
		expect([set(IP_TTL, -1), read(entry, IP_TTL)]).toStrictEqual([Errno.SUCCESS, 64]);
		expect([set(IP_MULTICAST_TTL, 0), read(entry, IP_MULTICAST_TTL)]).toStrictEqual([Errno.SUCCESS, 0]);
		expect([set(IP_MULTICAST_LOOP, 7), read(entry, IP_MULTICAST_LOOP)]).toStrictEqual([Errno.SUCCESS, 1]);
	});

	it("of version six are a socket of version six's alone", () => {
		expect(setOption(new DatagramEntry(AF_INET, 0), IPPROTO_IPV6, IPV6_UNICAST_HOPS, int(5)).errno).toBe(Errno.NOPROTOOPT);
		expect(getOption(new DatagramEntry(AF_INET, 0), IPPROTO_IPV6, IPV6_UNICAST_HOPS, 4).errno).toBe(Errno.NOTSUP);
		expect(setOption(new DatagramEntry(AF_INET6, 0), IPPROTO_IPV6, IPV6_UNICAST_HOPS, int(5)).errno).toBe(Errno.SUCCESS);
	});
});
