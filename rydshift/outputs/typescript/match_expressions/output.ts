import { Option, Result, match } from "@mirror/typescript";
export namespace matchExpressions {
	export type Color =
		| {
				readonly tag: "Rgb";
				0: number;
				1: number;
				2: number;
		  }
		| {
				readonly tag: "Blue";
		  }
		| {
				readonly tag: "Named";
				name: string;
		  }
		| {
				readonly tag: "Red";
		  }
		| {
				readonly tag: "Green";
		  };
	export interface Point {
		x: number;
		y: number;
	}
	export function testBasicMatch(value: number): string {
		return (() => {
			switch (value) {
				case 0: {
					return "zero";
				}
				case 1: {
					return "one";
				}
				case 2: {
					return "two";
				}
				default: {
					return "other";
				}
			}
		})();
	}
	export function testEnumMatch(color: Color): string {
		return match(color, {
			Red: () => "red",
			Green: () => "green",
			Blue: () => "blue",
			Rgb: ({ 0: r, 1: g, 2: b }) => `rgb(${r}, ${g}, ${b})`,
			Named: ({ name }) => `named: ${name}`,
		});
	}
	export function testTupleMatch(point: [number, number]): string {
		return (() => {
			const __match = point;
			if (__match.length === 2) {
				return "origin";
			}
			if (__match.length === 2) {
				const [_0, y] = __match;
				return `on y-axis at ${y}`;
			}
			if (__match.length === 2) {
				const [x, _1] = __match;
				return `on x-axis at ${x}`;
			}
			if (__match.length === 2) {
				const [x, y] = __match;
				return `point at (${x}, ${y})`;
			}
		})();
	}
	export function testStructMatch(point: Point): string {
		return (() => {
			const __match = point;
			return "origin";
		})();
	}
	export function testGuardClauses(value: number): string {
		return (() => {
			const __match = value;
			if (x < 0) {
				return "negative";
			}
			const x = __match;
		})();
	}
	export function testRangeMatch(value: number): string {
		return (() => {
			const __match = value;
			if (__match >= 1 && __match <= 5) {
				return "small";
			}
			if (__match >= 6 && __match <= 10) {
				return "medium";
			}
			if (__match >= 11 && __match <= 20) {
				return "large";
			}
			return "out of range";
		})();
	}
	export function testOrPatterns(value: string): string {
		return (() => {
			const __match = value;
			if (
				__match === "a" ||
				__match === "e" ||
				__match === "i" ||
				__match === "o" ||
				__match === "u"
			) {
				return "vowel";
			}
			if (__match >= "0" && __match <= "9") {
				return "digit";
			}
			if (
				(__match >= "A" && __match <= "Z") ||
				(__match >= "a" && __match <= "z")
			) {
				return "letter";
			}
			return "other";
		})();
	}
	export function testNestedMatch(
		optionTuple: [number, number] | null,
	): string {
		return (() => {
			const __match = optionTuple;
			const none = __match;
			return "no value";
		})();
	}
	export function testComplexEnumMatch(
		result:
			| {
					readonly ok: true;
					value: Point;
			  }
			| {
					readonly ok: false;
					error: string;
			  },
	): string {
		return match(result, {
			Ok: ({}) => "successful origin",
			Err: ({ 0: msg }) => `error: ${msg}`,
		});
	}
	export function testWildcardWithBinding(
		values: [number, number, number],
	): number {
		return (() => {
			const __match = values;
			if (x > 10) {
				return x;
			}
			if (__match.length === 3) {
				const [x, _2, _3] = __match;
			}
			if (y > 10) {
				return y;
			}
			if (__match.length === 3) {
				const [_4, y, _5] = __match;
			}
			if (z > 10) {
				return z;
			}
			if (__match.length === 3) {
				const [_6, _7, z] = __match;
			}
			if (__match.length === 3) {
				const [x, y, z] = __match;
				return x + y + z;
			}
		})();
	}
}
