export function testPanic(): undefined {
	(() => {
		throw new Error("This is a panic message");
	})();
}
export function testAssert(): undefined {
	undefined;
}
export function testDbg(): number {
	const x = 5;
	return ((__dbg) => {
		console.log(__dbg);
		return __dbg;
	})(x * 2);
}
export function testUnreachable(): undefined {
	false
		? (() => {
				(() => {
					throw new Error("unreachable code reached");
				})();
			})()
		: undefined;
}
export function main(): undefined {
	testAssert();
	const result = testDbg();
	console.log(`Result: ${result}`);
}
