export function testPanicMacros(): undefined {
	(() => {
		throw new Error("This is a panic message");
	})();
}
export function testAssertMacros(x: number, y: number): undefined {
	(() => {
		if (!(x > 0)) throw new Error("assertion failed");
	})();
	(() => {
		if (!'x < y , "x should be less than y"')
			throw new Error("assertion failed");
	})();
}
export function testDbgMacros(value: number): number {
	const result = ((__dbg) => {
		console.log(__dbg);
		return __dbg;
	})(value * 2);
	((__dbg) => {
		console.log(__dbg);
		return __dbg;
	})(result);
	return result;
}
export function testUnreachableMacros(): undefined {
	if (false) {
		(() => {
			throw new Error("unreachable code reached");
		})();
	}
	if (true) {
		return;
	}
	(() => {
		throw new Error("unreachable code reached");
	})();
}
export function main(): undefined {
	const x = 5;
	const _y = 10;
	(() => {
		if (!(x > 0)) throw new Error("assertion failed");
	})();
	const doubled = ((__dbg) => {
		console.log(__dbg);
		return __dbg;
	})(x * 2);
	if (x < 0) {
		(() => {
			throw new Error("x cannot be negative");
		})();
	}
	console.log(`All tests passed, x = ${x}, doubled = ${doubled}`);
}
