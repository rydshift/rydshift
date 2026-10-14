import process from "node:process";

/** The environment variable that moves the playground off its default port. */
const PORT_VARIABLE = "PLAYGROUND_PORT";
const DEFAULT_PORT = 3000;

/**
 * The port the playground is served on: `PLAYGROUND_PORT`, or 3000. The server and the
 * browser tests both read it here, so they agree on where the page is.
 */
export function playgroundPort(): number {
	const requested = process.env[PORT_VARIABLE];
	if (requested === undefined) return DEFAULT_PORT;
	const port = Number(requested);
	if (!Number.isInteger(port) || port < 1 || port > 65535) {
		throw new Error(`${PORT_VARIABLE} must be a port number, found \`${requested}\``);
	}
	return port;
}
