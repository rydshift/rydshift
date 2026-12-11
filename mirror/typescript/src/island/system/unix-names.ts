// What closing a Unix socket's listener leaves, as Linux leaves it. Node removes the file a
// listener's path names once it closes it, which Linux never does: the file stays until the program
// removes it, and a later `bind` of the path fails while it is there.

import type { UnixName } from "./addresses.ts";
import { fileSystem } from "./files.ts";
import { errorCode, type NodeServer } from "./node.ts";

/** Whether `call` failed because what it names is missing; any other failure is the host's. */
function missing(call: () => unknown): boolean {
	try {
		call();
		return false;
	} catch (error) {
		if (errorCode(error) === "ENOENT") return true;
		throw error;
	}
}

/** Closes `server`, keeping the file at the path of `name`, a listener's, where it has one. */
export function closeServer(server: NodeServer, name: UnixName | undefined): undefined {
	if (name === undefined || name.path.startsWith("\0")) {
		server.close();
		return undefined;
	}
	const fs = fileSystem();
	const kept = `${name.path}.${crypto.randomUUID()}`;
	// The file is linked aside before Node removes it, and put back after.
	if (missing(() => fs.linkSync(name.path, kept))) {
		server.close();
		return undefined;
	}
	server.close();
	if (missing(() => fs.lstatSync(name.path, { bigint: true }))) fs.renameSync(kept, name.path);
	else fs.unlinkSync(kept);
	return undefined;
}
