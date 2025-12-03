import { Slice, Vec } from "@mirror/typescript";
export function testSlicePatterns(arr: Slice<number>): string {
	return (() => {
		const __match = arr;
		if (__match.length === 0) {
			return "empty";
		}
		if (__match.length === 1) {
			const [first] = __match;
			return `single: ${first}`;
		}
		if (__match.length === 2) {
			const [first, second] = __match;
			return `pair: ${first}, ${second}`;
		}
		if (__match.length >= 1) {
			const [first, ...rest] = __match;
			return `first ${first} with ${rest.length} rest`;
		}
	})();
}
export function testSliceFirstLast(arr: Slice<number>): string {
	return (() => {
		const __match = arr;
		if (__match.length >= 2) {
			const first = __match[0];
			const last = __match[__match.length - 1];
			return `first: ${first}, last: ${last}`;
		}
		if (__match.length === 1) {
			const [single] = __match;
			return `single: ${single}`;
		}
		if (__match.length === 0) {
			return "empty";
		}
	})();
}
export function main(): undefined {
	const a = Vec.from<number>([1, 2, 3, 4, 5]);
	const b = Vec.from<number>([1]);
	const c = Vec.from<unknown>([]);
	console.log(`${testSlicePatterns(a.asSlice())}`);
	console.log(`${testSlicePatterns(b.asSlice())}`);
	console.log(`${testSlicePatterns(c.asSlice())}`);
	console.log(`${testSliceFirstLast(a.asSlice())}`);
	console.log(`${testSliceFirstLast(b.asSlice())}`);
	console.log(`${testSliceFirstLast(c.asSlice())}`);
}
