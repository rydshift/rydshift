// What the worker of an island's descriptors reaches of Node's modules, which Deno gives too:
// as much of each as it calls.

export interface NodeAddress {
	readonly address: string;
	readonly family: string | number;
	readonly port: number;
}

export interface NodeSocket {
	readonly remoteAddress?: string;
	readonly remotePort?: number;
	readonly writableLength: number;
	address(): NodeAddress | Record<string, never>;
	connect(options: { port: number; host: string; family: number; localAddress?: string; localPort?: number } | { path: string }): NodeSocket;
	write(data: Uint8Array, done?: (error?: Error | null) => void): boolean;
	end(): NodeSocket;
	destroy(): NodeSocket;
	pause(): NodeSocket;
	resume(): NodeSocket;
	setNoDelay(noDelay: boolean): NodeSocket;
	setKeepAlive(enable: boolean, delay?: number): NodeSocket;
	on(event: "data", listener: (data: Uint8Array) => void): NodeSocket;
	on(event: "connect" | "end" | "close" | "drain", listener: () => void): NodeSocket;
	on(event: "error", listener: (error: Error) => void): NodeSocket;
}

export interface NodeServer {
	address(): NodeAddress | string | null;
	listen(options: { port: number; host: string; backlog: number; exclusive: boolean; ipv6Only: boolean } | { path: string; backlog: number; exclusive: boolean }): NodeServer;
	close(): NodeServer;
	on(event: "connection", listener: (socket: NodeSocket) => void): NodeServer;
	on(event: "listening", listener: () => void): NodeServer;
	on(event: "error", listener: (error: Error) => void): NodeServer;
}

export interface NetModule {
	Socket: new (options: { allowHalfOpen: boolean }) => NodeSocket;
	createServer(options: { allowHalfOpen: boolean; pauseOnConnect: boolean }): NodeServer;
}

export interface NodeUdpSocket {
	address(): NodeAddress;
	remoteAddress(): NodeAddress;
	bind(options: { port: number; address: string; exclusive: boolean }, listening: () => void): void;
	connect(port: number, address: string, connected: (error?: Error | null) => void): void;
	disconnect(): void;
	send(data: Uint8Array, port: number | undefined, address: string | undefined, sent: (error: Error | null) => void): void;
	close(): void;
	setBroadcast(flag: boolean): void;
	setTTL(ttl: number): number;
	setMulticastTTL(ttl: number): number;
	setMulticastLoopback(flag: boolean): boolean;
	addMembership(group: string, through?: string): void;
	dropMembership(group: string, through?: string): void;
	setRecvBufferSize(size: number): void;
	setSendBufferSize(size: number): void;
	on(event: "message", listener: (data: Uint8Array, from: { address: string; port: number }) => void): NodeUdpSocket;
	on(event: "error", listener: (error: Error) => void): NodeUdpSocket;
	once(event: "error", listener: (error: Error) => void): NodeUdpSocket;
	off(event: "error", listener: (error: Error) => void): NodeUdpSocket;
}

export interface DgramModule {
	createSocket(options: { type: "udp4" | "udp6"; reuseAddr: boolean; ipv6Only: boolean }): NodeUdpSocket;
}

export interface LookupAddress {
	readonly address: string;
	readonly family: number;
}

export interface DnsModule {
	lookup(
		hostname: string,
		options: { all: true; family: number; hints: number; order: "verbatim" },
		found: (error: Error | null, addresses: LookupAddress[]) => void,
	): void;
	readonly ADDRCONFIG: number;
	readonly V4MAPPED: number;
}

export interface ParentPort {
	on(event: "message", listener: (data: unknown) => void): void;
	postMessage(message: unknown): void;
}

export interface WorkerThreadsModule {
	readonly parentPort: ParentPort | null;
	Worker: new (url: URL) => NodeWorker;
}

export interface NodeWorker {
	postMessage(message: unknown): void;
	unref(): void;
	on(event: "error", listener: (error: Error) => void): void;
	on(event: "message", listener: (data: unknown) => void): void;
}

/** What a child reads its standard input from. */
export interface NodeWritable {
	readonly writableLength: number;
	write(data: Uint8Array, done?: (error?: Error | null) => void): boolean;
	end(): void;
	destroy(): void;
	on(event: "drain" | "close", listener: () => void): void;
	on(event: "error", listener: (error: Error) => void): void;
}

/** What a child writes its standard output or error to. */
export interface NodeReadable {
	pause(): void;
	resume(): void;
	destroy(): void;
	on(event: "data", listener: (data: Uint8Array) => void): void;
	on(event: "end" | "close", listener: () => void): void;
	on(event: "error", listener: (error: Error) => void): void;
}

export interface NodeChild {
	readonly pid?: number;
	readonly stdin: NodeWritable | null;
	readonly stdout: NodeReadable | null;
	readonly stderr: NodeReadable | null;
	on(event: "exit", listener: (code: number | null, signal: string | null) => void): void;
	on(event: "error", listener: (error: Error) => void): void;
}

/** A child's standard stream: inherited, ignored, piped, a descriptor, or a socket. */
export type NodeStdio = "inherit" | "ignore" | "pipe" | number | NodeSocket;

export interface SpawnOptions {
	argv0: string;
	cwd?: string;
	env: Record<string, string>;
	stdio: [NodeStdio, NodeStdio, NodeStdio];
	uid?: number;
	gid?: number;
	detached: boolean;
}

export interface ChildProcessModule {
	spawn(file: string, args: readonly string[], options: SpawnOptions): NodeChild;
}

/** The calls of Node's `fs` that do not wait, for what may never be ready to read or write. */
export interface FileCallbacks {
	read(fd: number, buffer: Uint8Array, offset: number, length: number, position: null, done: (error: Error | null, read: number) => void): void;
	write(fd: number, buffer: Uint8Array, offset: number, length: number, position: null, done: (error: Error | null, written: number) => void): void;
}

/** The process the worker runs in, which signals a child. */
export interface HostProcess {
	kill(pid: number, signal: number): void;
}

interface Builtins {
	kill?(pid: number, signal: number): void;
	getBuiltinModule?(name: "node:child_process"): ChildProcessModule;
	getBuiltinModule?(name: "node:fs"): FileCallbacks;
	getBuiltinModule?(name: "node:net"): NetModule;
	getBuiltinModule?(name: "node:dgram"): DgramModule;
	getBuiltinModule?(name: "node:dns"): DnsModule;
	getBuiltinModule?(name: "node:worker_threads"): WorkerThreadsModule;
	getBuiltinModule?(name: "node:os"): OsModule;
}

/** An address of one of the host's network interfaces, of version six with its scope. */
export interface NodeInterfaceAddress {
	readonly address: string;
	readonly scopeid?: number;
}

/** Node's `os`, by what an island asks of it: the calling thread's scheduling priority, the system's name and processors, and its network interfaces. */
export interface OsModule {
	hostname(): string;
	availableParallelism(): number;
	networkInterfaces(): Readonly<Record<string, readonly NodeInterfaceAddress[] | undefined>>;
	getPriority(pid: number): number;
	setPriority(pid: number, priority: number): void;
}

declare const process: Builtins | undefined;

/** Node's `net`, which the worker runs where there is a process. */
export function netModule(): NetModule {
	const found = typeof process === "undefined" ? undefined : process.getBuiltinModule?.("node:net");
	if (found === undefined) throw new Error("the worker of an island's descriptors runs where there is no `node:net`");
	return found;
}

export function dgramModule(): DgramModule {
	const found = typeof process === "undefined" ? undefined : process.getBuiltinModule?.("node:dgram");
	if (found === undefined) throw new Error("the worker of an island's descriptors runs where there is no `node:dgram`");
	return found;
}

export function dnsModule(): DnsModule {
	const found = typeof process === "undefined" ? undefined : process.getBuiltinModule?.("node:dns");
	if (found === undefined) throw new Error("the worker of an island's descriptors runs where there is no `node:dns`");
	return found;
}

/** Node's `os`, where there is a process. */
export function osModule(): OsModule | undefined {
	return typeof process === "undefined" ? undefined : process.getBuiltinModule?.("node:os");
}

export function childProcessModule(): ChildProcessModule {
	const found = typeof process === "undefined" ? undefined : process.getBuiltinModule?.("node:child_process");
	if (found === undefined) throw new Error("the worker of an island's descriptors runs where there is no `node:child_process`");
	return found;
}

export function fileCallbacks(): FileCallbacks {
	const found = typeof process === "undefined" ? undefined : process.getBuiltinModule?.("node:fs");
	if (found === undefined) throw new Error("the worker of an island's descriptors runs where there is no `node:fs`");
	return found;
}

/** Sends `signal` to the process `pid`, or to the group `-pid`. */
export function signalProcess(pid: number, signal: number): undefined {
	const kill = typeof process === "undefined" ? undefined : process.kill;
	if (kill === undefined) throw new Error("the worker of an island's descriptors runs where no process can be signalled");
	kill.call(process, pid, signal);
	return undefined;
}

/** Node's `worker_threads`, where the program runs in a process that gives it. */
export function workerThreads(): WorkerThreadsModule | undefined {
	return typeof process === "undefined" ? undefined : process.getBuiltinModule?.("node:worker_threads");
}

/** The error code Node gives a failure, such as `ECONNREFUSED`. */
export function errorCode(error: unknown): string | undefined {
	if (typeof error !== "object" || error === null || !("code" in error)) return undefined;
	return typeof error.code === "string" ? error.code : undefined;
}
