// Counts the results an oracle compares with Rust's, and reports the ones that disagree.

let mismatches = 0;
let compared = 0;
/** How many results of each kind disagree, by the first word of their label. */
const kinds = new Map<string, number>();

/** Counts one result, and reports the first few that disagree. */
export function compare(label: string, expected: string, actual: string): void {
	compared += 1;
	if (expected === actual) return;
	mismatches += 1;
	const kind = label.split(" ")[0] ?? label;
	kinds.set(kind, (kinds.get(kind) ?? 0) + 1);
	if ((kinds.get(kind) ?? 0) <= 6) console.error(`${label}\n  rust:    ${expected}\n  runtime: ${actual}`);
}

/** Says how many results agreed, and fails the run when any did not. */
export function finish(what: string): void {
	console.log(`${compared - mismatches} of ${compared} ${what} results agree with Rust's`);
	if (mismatches > 0) {
		console.error(`${mismatches} disagree: ${[...kinds].map(([kind, count]) => `${kind} ${count}`).join(", ")}`);
		Deno.exit(1);
	}
}
