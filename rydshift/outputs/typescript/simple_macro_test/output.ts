export namespace simpleMacroTest {
	export function testPanic(): undefined {
		(() => {
			(() => {
				throw new Error("This is a panic message");
			})();
		})();
	}
	export function testAssert(): undefined {
		!true
			? (() => {
					throw new Error("assertion failed: true");
				})()
			: undefined;
	}
	export function testDbg(): number {
		const x = 5;
		return (() => {
			const __match = x * 2;
			const tmp = __match;
			return (() => {
				(() => {
					console.error(
						`[${"rydshift/src/lib/simple_macro_test.rs"}:${12}:${5}] ${"x * 2"} = ${Array.isArray(tmp) ? tmp.join(",") : tmp}`,
					);
				})();
				return tmp;
			})();
		})();
	}
	export function testUnreachable(): undefined {
		false
			? (() => {
					(() => {
						throw new Error("internal error: entered unreachable code");
					})();
				})()
			: undefined;
	}
	export function main(): undefined {
		testAssert();
		const result = testDbg();
		(() => {
			console.log(`Result: ${result}`);
		})();
	}
}
