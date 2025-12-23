import { Slice } from "@mirror/typescript";
export namespace slicePatternTest {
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
		const a = undefined;
		const b = undefined;
		const c = undefined;
		(() => {
			console.log(`${testSlicePatterns(a)}`);
		})();
		(() => {
			console.log(`${testSlicePatterns(b)}`);
		})();
		(() => {
			console.log(`${testSlicePatterns(c.asSlice())}`);
		})();
		(() => {
			console.log(`${testSliceFirstLast(a)}`);
		})();
		(() => {
			console.log(`${testSliceFirstLast(b)}`);
		})();
		(() => {
			console.log(`${testSliceFirstLast(c.asSlice())}`);
		})();
	}
}
