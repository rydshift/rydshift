import { Formatter, toString as toStringFormatter } from "../fmt/fmt.ts";
import { exit, ProcessExit, writeStderr } from "../io/io.ts";
import { RustPanic } from "../lang/panic.ts";
import type { Result } from "../result/index.ts";
import type { Debug } from "../lang/traits.ts";

/** The exit status of a process whose main thread panicked. */
const PANIC_STATUS = 101;

/** Ends the process with `status`; where there is no process, the program is simply over. */
function terminate(status: number): undefined {
	try {
		exit(status);
	} catch (error: unknown) {
		if (!(error instanceof ProcessExit)) throw error;
	}
}

/**
 * Runs `body` as the main thread: a panic is reported on standard error and ends the process
 * with status 101, as in Rust. Rust also prints the panic's source location, which generated
 * code does not carry.
 */
function mainThread(body: () => undefined): undefined {
	try {
		body();
	} catch (error: unknown) {
		if (error instanceof ProcessExit) return;
		if (!(error instanceof RustPanic)) throw error;
		writeStderr(`\nthread 'main' panicked:\n${error.message}\n`);
		terminate(PANIC_STATUS);
	}
}

/** A binary's `fn main()`. */
export function run(main: () => undefined): undefined {
		mainThread(main);
	}

/**
	 * A binary's `fn main() -> Result<(), E>`: an error is printed as `Error: {error:?}` and ends
	 * the process with status 1, like `Termination` for `Result`.
	 */
export function runResult<E>(main: () => Result<undefined, E>, debug: Debug<E>): undefined {
		mainThread(() => {
			const result = main();
			if (result.ok) return;
			const formatter = new Formatter();
			debug.fmt(result.error, formatter);
			writeStderr(`Error: ${toStringFormatter(formatter)}\n`);
			terminate(1);
		});
	}
