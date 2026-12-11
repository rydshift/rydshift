// What an island thread's C library hands its host between two calls of WASI's, which have no
// room for it: the mode its next file or directory is created with, and the rest of the status of
// the last file it read one of.

/** The mode the C library gives where it forgets the one it gave, `(mode_t)-1`. */
const FORGOTTEN = 0xffffffff;
/** Owner, group, the device a special file is, block size and blocks, none known. */
const NO_REST: readonly bigint[] = [0n, 0n, 0n, 0n, 0n];

export class ThreadFiles {
	#creation: number | undefined = undefined;
	#rest: readonly bigint[] = NO_REST;

	/** The mode the next creation takes, which `open` or `mkdir` gives just before it and forgets after. */
	creating(mode: number): undefined {
		this.#creation = mode === FORGOTTEN ? undefined : mode;
		return undefined;
	}

	/** The mode a creation takes, `fallback` where none was given, which it takes once. */
	created(fallback: number): number {
		const mode = this.#creation ?? fallback;
		this.#creation = undefined;
		return mode;
	}

	/** Keeps what a status read gave past WASI's own, or forgets it where `rest` is absent or short. */
	read(rest: readonly bigint[] | undefined): undefined {
		this.#rest = rest !== undefined && rest.length >= NO_REST.length ? rest.slice(0, NO_REST.length) : NO_REST;
		return undefined;
	}

	/** The rest of the last status read. */
	get rest(): readonly bigint[] {
		return this.#rest;
	}
}
