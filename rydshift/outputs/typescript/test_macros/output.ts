export namespace testMacros {
	export function testPanicMacros(): undefined {
		(() => {
			(() => {
				throw new Error("This is a panic message");
			})();
		})();
	}
	export function testAssertMacros(x: number, y: number): undefined {
		if (!(x > 0)) {
			return (() => {
				throw new Error("assertion failed: x > 0");
			})();
		}
		!(x < y)
			? (() => {
					(() => {
						throw new Error("x should be less than y");
					})();
				})()
			: undefined;
	}
	export function testDbgMacros(value: number): number {
		const result = (() => {
			const __match = value * 2;
			const tmp = __match;
			return (() => {
				(() => {
					console.error(
						`[${"rydshift/src/lib/test_macros.rs"}:${12}:${18}] ${"value * 2"} = ${Array.isArray(tmp) ? tmp.join(",") : tmp}`,
					);
				})();
				return tmp;
			})();
		})();
		[
			(() => {
				const __match = result;
				const tmp = __match;
				return (() => {
					(() => {
						console.error(
							`[${"rydshift/src/lib/test_macros.rs"}:${13}:${5}] ${"result"} = ${Array.isArray(tmp) ? tmp.join(",") : tmp}`,
						);
					})();
					return tmp;
				})();
			})(),
			(() => {
				const __match = value;
				const tmp = __match;
				return (() => {
					(() => {
						console.error(
							`[${"rydshift/src/lib/test_macros.rs"}:${13}:${5}] ${"value"} = ${Array.isArray(tmp) ? tmp.join(",") : tmp}`,
						);
					})();
					return tmp;
				})();
			})(),
		];
		return result;
	}
	export function testUnreachableMacros(): undefined {
		if (false) {
			(() => {
				throw new Error("internal error: entered unreachable code");
			})();
		}
		if (true) {
			return;
		}
		(() => {
			(() => {
				throw new Error(
					`internal error: entered unreachable code: ${undefined}`,
				);
			})();
		})();
	}
	export function main(): undefined {
		const x = 5;
		const _y = 10;
		if (!(x > 0)) {
			return (() => {
				throw new Error("assertion failed: x > 0");
			})();
		}
		const doubled = (() => {
			const __match = x * 2;
			const tmp = __match;
			return (() => {
				(() => {
					console.error(
						`[${"rydshift/src/lib/test_macros.rs"}:${35}:${19}] ${"x * 2"} = ${Array.isArray(tmp) ? tmp.join(",") : tmp}`,
					);
				})();
				return tmp;
			})();
		})();
		if (x < 0) {
			(() => {
				(() => {
					throw new Error("x cannot be negative");
				})();
			})();
		}
		(() => {
			console.log(`All tests passed, x = ${x}, doubled = ${doubled}`);
		})();
	}
}
