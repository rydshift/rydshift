// The order the generator writes things in: by UTF-16 code units, which neither the engine's
// locale data nor the order a directory lists its files in can change.
export function codeUnitOrder(first: string, second: string): number {
	return first < second ? -1 : first > second ? 1 : 0;
}
