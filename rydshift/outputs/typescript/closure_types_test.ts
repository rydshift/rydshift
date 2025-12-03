import { Vec } from "@mirror/typescript";
export function testClosureWithExplicitTypes(): number {
	const add = (x: number, y: number) => x + y;
	return undefined;
}
export function testClosureInIterator(): undefined {
	const nums = Vec.from<number>([1, 2, 3, 4, 5]);
	const doubled = nums.asSlice().map((x: number) => x * 2);
	console.log(`${doubled}`);
}
export function testFilterClosure(): undefined {
	const nums = Vec.from<number>([1, 2, 3, 4, 5]);
	const evens = nums.asSlice().filter((n: number) => n % 2 === 0);
	console.log(`${evens}`);
}
export function main(): undefined {
	const result = testClosureWithExplicitTypes();
	console.log(`Result: ${result}`);
	testClosureInIterator();
	testFilterClosure();
}
