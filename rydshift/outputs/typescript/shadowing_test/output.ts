import { Option } from "@mirror/typescript";
export namespace shadowingTest {
	export function basicShadow(): number {
		const x = 5;
		const x$1 = x + 10;
		return x$1 * 2;
	}
	export function typeShadow(): number {
		const x = "5";
		const x$1 = (() => {
			const __n = Number(x);
			return Number.isNaN(__n)
				? ({
						ok: false,
						error: {
							tag: "ParseIntError",
						},
					} as const)
				: ({
						ok: true,
						value: __n,
					} as const);
		})();
		return x$1 + 5;
	}
	export function nestedShadow(): number {
		const x = 1;
		const result = 10;
		return x + result;
	}
	export function closureShadow(): number {
		const x = 5;
		const getX = () => x;
		const x$1 = 100;
		return undefined + x$1;
	}
	export function paramShadow(x: number): number {
		const x$1 = x * 2;
		return x$1 + 1;
	}
	export function loopShadow(): number {
		let sum = 0;
		(() => {
			for (const x of [1, 2, 3]) {
				const x$1 = x * 10;
				sum += x$1;
			}
		})();
		return sum;
	}
	export function multiShadow(): number {
		const a = 1;
		const b = 2;
		const a$1 = a + b;
		const b$1 = a$1 + b;
		const a$2 = a$1 + b$1;
		return a$2 + b$1;
	}
	export function matchShadow(opt: number | null): number {
		const x = 100;
		return (() => {
			const __match = opt;
			if (__match !== null) {
				const x$1 = __match;
				return x$1 + 1;
			}
			const none = __match;
			return x;
		})();
	}
	export function runTests(): undefined {
		(() => {
			console.log(`basic_shadow: ${basicShadow()}`);
		})();
		(() => {
			console.log(`type_shadow: ${typeShadow()}`);
		})();
		(() => {
			console.log(`nested_shadow: ${nestedShadow()}`);
		})();
		(() => {
			console.log(`closure_shadow: ${closureShadow()}`);
		})();
		(() => {
			console.log(`param_shadow(5): ${paramShadow(5)}`);
		})();
		(() => {
			console.log(`loop_shadow: ${loopShadow()}`);
		})();
		(() => {
			console.log(`multi_shadow: ${multiShadow()}`);
		})();
		(() => {
			console.log(`match_shadow(Some(10)): ${matchShadow(10)}`);
		})();
		(() => {
			console.log(`match_shadow(None): ${matchShadow(null)}`);
		})();
	}
}
