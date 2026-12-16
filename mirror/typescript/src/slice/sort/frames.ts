// The layouts a call hands, while it runs, the methods of the program's impls of other crates'
// traits that the code it calls reaches and that key a value by one of their own type parameters,
// which that code's calls of them hand none of. A method reads the innermost frame that names it.
import type { SortLayout } from "./layout.ts";

const frames: ReadonlyMap<string, readonly SortLayout[]>[] = [];

/** Runs `call` with `entries`, each a method's key and the layouts of its own type parameters. */
export function framing<T>(entries: readonly (readonly [string, readonly SortLayout[]])[], call: () => T): T {
	frames.push(new Map(entries));
	try {
		return call();
	} finally {
		frames.pop();
	}
}

/** The layout of the own type parameter at `position` of the method `member`. */
export function framed(member: string, position: number): SortLayout {
	for (let index = frames.length - 1; index >= 0; index -= 1) {
		const layout = frames[index]?.get(member)?.[position];
		if (layout !== undefined) {
			return layout;
		}
	}
	throw new Error(`rydshift: ${member} runs under no call that hands the layouts of its own type parameters`);
}
