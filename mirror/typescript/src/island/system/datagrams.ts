// The island's datagram sockets, as Node's `dgram` runs them. A socket the island never bound is
// bound to any address as it first sends or connects, as the system binds one, and what arrives
// is held until the island receives it.

import { type Answer, errnoOf, gives, hosted, refused, SUCCESS } from "./answer.ts";
import { AF_INET6, addressBytes, anyHost, type Endpoint, unspecified } from "./addresses.ts";
import { joinKept } from "./multicast.ts";
import { dgramModule } from "./node.ts";
import { applyDatagramOptions, reusesAddress, timeout, v6Only } from "./options.ts";
import { Errno } from "./protocol.ts";
import { MSG_PEEK, MSG_TRUNC, nonblocking, takeError } from "./streams.ts";
import { type DatagramEntry, until } from "./table.ts";

/** The most bytes a datagram of version four and of version six carries. */
const LARGEST_V4 = 65_507;
const LARGEST_V6 = 65_527;

export function datagramReadable(entry: DatagramEntry): boolean {
	return entry.received.length > 0 || entry.error !== 0;
}

/** Makes and binds Node's socket of `entry` to `endpoint`, once it listens or fails. */
export async function bindDatagram(entry: DatagramEntry, endpoint: Endpoint): Promise<Answer> {
	if (entry.socket !== undefined) return refused(Errno.INVAL);
	const socket = dgramModule().createSocket({ type: entry.family === AF_INET6 ? "udp6" : "udp4", reuseAddr: reusesAddress(entry), ipv6Only: v6Only(entry) });
	let failure = 0;
	let listening = false;
	const failed = (error: Error): undefined => {
		failure = errnoOf(error);
		entry.changed();
		return undefined;
	};
	socket.once("error", failed);
	socket.bind({ port: endpoint.port, address: endpoint.host, exclusive: true }, () => {
		listening = true;
		entry.changed();
	});
	await until([entry], () => listening || failure !== 0);
	socket.off("error", failed);
	if (failure !== 0) {
		socket.close();
		return refused(failure);
	}
	entry.socket = socket;
	socket.on("message", (data, from) => {
		entry.received.push({ data: Uint8Array.from(data), host: from.address, port: from.port });
		entry.changed();
	});
	socket.on("error", (error) => {
		entry.error = errnoOf(error);
		entry.changed();
	});
	return hosted(() => {
		applyDatagramOptions(entry);
		return joinKept(entry);
	});
}

/** Binds `entry` to any address of its family where the island did not, as the system does. */
function bound(entry: DatagramEntry): Answer | Promise<Answer> {
	if (entry.socket !== undefined) return SUCCESS;
	return bindDatagram(entry, { family: entry.family, host: anyHost(entry.family), port: 0 });
}

/** `connect`: every datagram goes to `endpoint`, and only its come in. */
export async function connectDatagram(entry: DatagramEntry, endpoint: Endpoint): Promise<Answer> {
	const binding = await bound(entry);
	if (binding.errno !== Errno.SUCCESS) return binding;
	const socket = entry.socket;
	if (socket === undefined) return refused(Errno.BADF);
	if (entry.peer !== undefined) socket.disconnect();
	let done = false;
	let failure = 0;
	socket.connect(endpoint.port, endpoint.host, (error) => {
		if (error !== undefined && error !== null) failure = errnoOf(error);
		done = true;
		entry.changed();
	});
	await until([entry], () => done);
	if (failure !== 0) return refused(failure);
	entry.peer = { host: endpoint.host, port: endpoint.port };
	return SUCCESS;
}

/** `sendto` of a datagram: to `endpoint`, or to the peer, once Node has sent it. */
export async function sendDatagram(entry: DatagramEntry, data: Uint8Array, endpoint: Endpoint | undefined): Promise<Answer> {
	const failed = takeError(entry);
	if (failed !== undefined) return failed;
	if (endpoint === undefined && entry.peer === undefined) return refused(Errno.DESTADDRREQ);
	if (endpoint !== undefined && entry.peer !== undefined) return refused(Errno.ISCONN);
	if (data.length > (entry.family === AF_INET6 ? LARGEST_V6 : LARGEST_V4)) return refused(Errno.MSGSIZE);
	const binding = await bound(entry);
	if (binding.errno !== Errno.SUCCESS) return binding;
	const socket = entry.socket;
	if (socket === undefined) return refused(Errno.BADF);
	let done = false;
	let failure = 0;
	socket.send(Uint8Array.from(data), endpoint?.port, endpoint?.host, (error) => {
		if (error !== null) failure = errnoOf(error);
		done = true;
		entry.changed();
	});
	await until([entry], () => done);
	return failure === 0 ? gives([BigInt(data.length)]) : refused(failure);
}

/**
 * `recvfrom` of a datagram: as much of the first as `capacity` holds, the rest of it lost, and
 * where it came from. `MSG_TRUNC` gives its whole length; `MSG_PEEK` leaves it to be received.
 */
export async function receiveDatagram(entry: DatagramEntry, capacity: number, flags: number): Promise<Answer> {
	if (!datagramReadable(entry)) {
		if (nonblocking(entry, flags)) return refused(Errno.AGAIN);
		if (!(await until([entry], () => datagramReadable(entry), timeout(entry, "receive")))) return refused(Errno.AGAIN);
	}
	const failed = takeError(entry);
	if (failed !== undefined) return failed;
	const first = (flags & MSG_PEEK) !== 0 ? entry.received[0] : entry.received.shift();
	if (first === undefined) return refused(Errno.AGAIN);
	const copied = first.data.subarray(0, capacity);
	const address = addressBytes(entry.family, first.host, first.port);
	const bytes = new Uint8Array(copied.length + address.length);
	bytes.set(copied);
	bytes.set(address, copied.length);
	const reported = (flags & MSG_TRUNC) !== 0 ? first.data.length : copied.length;
	return gives([BigInt(reported), BigInt(copied.length)], bytes);
}

export function datagramLocalAddress(entry: DatagramEntry): Answer {
	const socket = entry.socket;
	if (socket === undefined) return gives([], unspecified(entry.family));
	const address = socket.address();
	return gives([], addressBytes(entry.family, address.address, address.port));
}

export function datagramPeerAddress(entry: DatagramEntry): Answer {
	if (entry.peer === undefined) return refused(Errno.NOTCONN);
	return gives([], addressBytes(entry.family, entry.peer.host, entry.peer.port));
}

export function closeDatagram(entry: DatagramEntry): Answer {
	entry.socket?.close();
	entry.changed();
	return SUCCESS;
}
