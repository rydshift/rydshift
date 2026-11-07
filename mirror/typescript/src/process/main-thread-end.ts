// What runs as the program's main thread ends, once `main` has returned or panicked and before
// the process ends: its `thread_local!` values are dropped then, the translated program's and
// its island's, as Rust drops a main thread's at exit.
import { abort, writeStderr } from "../io/io.ts";
import { drop } from "../lang/dyn.ts";
import { RustPanic } from "../lang/panic.ts";

const endings: (() => undefined)[] = [];

/** Runs `ending` as the program's main thread ends. */
export function atMainThreadEnd(ending: () => undefined): undefined {
	endings.push(ending);
}

/** Ends the program's main thread: each ending registered, the last registered first. */
export function endMainThread(): undefined {
	for (let ending = endings.pop(); ending !== undefined; ending = endings.pop()) ending();
}

/**
 * Ends the main thread of a program whose `main` panicked: Rust's runtime drops the panic's
 * payload first, and aborts where that drop panics too.
 */
export function endPanickedMainThread(panicked: unknown): undefined {
	if (panicked instanceof RustPanic && panicked.payload.kind === "value") {
		try {
			drop(panicked.payload.object);
		} catch (error: unknown) {
			if (!(error instanceof RustPanic)) throw error;
			writeStderr("fatal runtime error: drop of the panic payload panicked, aborting\n");
			abort();
		}
	}
	endMainThread();
}
