// Lookups in the Unicode tables generated from Rust's own answers (`unicode.ts`), and the
// decoding of the compact text each table is generated as.

function numbers(text: string): number[] {
	return text.split(",").map((value) => Number.parseInt(value, 36));
}

/** Ranges written as the gap from the last range's end to each first, and each one's span. */
export function rangesFrom(text: string): readonly number[] {
	const encoded = numbers(text);
	const ranges: number[] = [];
	let previous = 0;
	for (let index = 0; index < encoded.length; index += 2) {
		const first = previous + (encoded[index] ?? 0);
		previous = first + (encoded[index + 1] ?? 0);
		ranges.push(first, previous);
	}
	return ranges;
}

/** Runs written as the gap from the last run's end to each first, its span, step and what it adds. */
export function runsFrom(text: string): readonly number[] {
	const encoded = numbers(text);
	const runs: number[] = [];
	let previous = 0;
	for (let index = 0; index < encoded.length; index += 4) {
		const first = previous + (encoded[index] ?? 0);
		previous = first + (encoded[index + 1] ?? 0);
		runs.push(first, previous, encoded[index + 2] ?? 1, encoded[index + 3] ?? 0);
	}
	return runs;
}

/** Expansions, written as they are held. */
export function expansionsFrom(text: string): readonly number[] {
	return numbers(text);
}

/** Whether `code` is in `ranges`, sorted pairs of the first and the last code point of each. */
export function inRanges(ranges: readonly number[], code: number): boolean {
	let low = 0;
	let high = ranges.length / 2 - 1;
	while (low <= high) {
		const middle = (low + high) >> 1;
		const first = ranges[middle * 2] ?? 0;
		const last = ranges[middle * 2 + 1] ?? 0;
		if (code < first) high = middle - 1;
		else if (code > last) low = middle + 1;
		else return true;
	}
	return false;
}

/**
 * What `code` maps to: by the runs of four (first, last, step, what is added) it falls in, by
 * the expansions (the code point, how many, and them), or to itself.
 */
export function mapped(runs: readonly number[], expansions: readonly number[], code: number): string {
	let low = 0;
	let high = runs.length / 4 - 1;
	while (low <= high) {
		const middle = (low + high) >> 1;
		const first = runs[middle * 4] ?? 0;
		const last = runs[middle * 4 + 1] ?? 0;
		if (code < first) high = middle - 1;
		else if (code > last) low = middle + 1;
		else {
			const step = runs[middle * 4 + 2] ?? 1;
			// A code point a run of every other one steps over is not mapped by it.
			if ((code - first) % step === 0) return String.fromCodePoint(code + (runs[middle * 4 + 3] ?? 0));
			break;
		}
	}
	for (let position = 0; position < expansions.length; ) {
		const length = expansions[position + 1] ?? 0;
		if (expansions[position] === code) return String.fromCodePoint(...expansions.slice(position + 2, position + 2 + length));
		position += 2 + length;
	}
	return String.fromCodePoint(code);
}
