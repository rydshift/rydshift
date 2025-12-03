import { Slice, Vec } from "@mirror/typescript";
export interface Point {
	x: number;
	y: number;
}
export interface User {
	name: string;
	age: number;
	email: string | null;
}
export interface Rectangle {
	topLeft: Point;
	bottomRight: Point;
}
export type Color =
	| {
			readonly tag: "Red";
	  }
	| {
			readonly tag: "Rgb";
			0: number;
			1: number;
			2: number;
	  }
	| {
			readonly tag: "Named";
			name: string;
	  }
	| {
			readonly tag: "Blue";
	  }
	| {
			readonly tag: "Green";
	  };
export function testTupleParams(arg0: [number, number]): number {
	const [x, y] = arg0;
	return x + y;
}
export function testStructParams(arg0: Point): number {
	const { x, y } = arg0;
	return x * y;
}
export function testMixedParams(
	name: string,
	arg1: Point,
	age: number,
): string {
	const { x, y } = arg1;
	return `${name} is ${age} years old and lives at (${x}, ${y})`;
}
export function testNestedTupleParams(
	arg0: [[number, number], [number, number]],
): number {
	const [[a, b], [c, d]] = arg0;
	return a + b + c + d;
}
export function testNestedStructParams(arg0: Rectangle): number {
	const {
		topLeft: { x: x1, y: y1 },
		bottomRight: { x: x2, y: y2 },
	} = arg0;
	return (x2 - x1) * (y2 - y1);
}
export function testStructRenamedParams(arg0: Point): number {
	const { x: width, y: height } = arg0;
	return width * height;
}
export function testTupleStructParams(color: Color): number {
	return (() => {
		const __match = color;
		switch (__match.tag) {
			case "Rgb": {
				const { [0]: r, [1]: g, [2]: b } = __match;
				return (r + g + b) / 3;
			}
			default: {
				return 0;
			}
		}
	})();
}
export function testComplexNestedParams(arg0: [User, Point]): string {
	const [{ name, age, email }, { x, y }] = arg0;
	return (() => {
		const __match = email;
		if (__match !== null) {
			const emailAddr = __match;
			return `${name} (${age}) at (${x}, ${y}) - ${emailAddr}`;
		}
		const none = __match;
		return `${name} (${age}) at (${x}, ${y})`;
	})();
}
export function testMultipleTupleParams(
	arg0: [number, number],
	arg1: [number, number],
): number {
	const [a, b] = arg0;
	const [c, d] = arg1;
	return a * c + b * d;
}
export function testMultipleStructParams(arg0: Point, arg1: Point): number {
	const { x: x1, y: y1 } = arg0;
	const { x: x2, y: y2 } = arg1;
	const dx = x2 - x1;
	const dy = y2 - y1;
	return Math.sqrt(dx * dx + dy * dy);
}
export function testPartialDestructuring(arg0: Point): number {
	const { x } = arg0;
	return x * 2;
}
export function testArrayDestructuring(arg0: Vec<number>): number {
	const [first, second, third] = arg0;
	return first + second + third;
}
export function testSlicePatternDestructuring(slice: Slice<number>): number {
	return (() => {
		const __match = slice;
		if (__match.length >= 1) {
			const [first, ...rest] = __match;
			return first + rest.length;
		}
		return 0;
	})();
}
export function testReferenceDestructuring(arg0: Point): number {
	const { x, y } = arg0;
	return x + y;
}
export function testMutReferenceDestructuring(point: Point): number {
	point.x += 1;
	point.y += 1;
	return point.x + point.y;
}
export function testOptionDestructuring(option: number | null): number {
	return (() => {
		const __match = option;
		if (__match !== null) {
			const value = __match;
			return value * 2;
		}
		const none = __match;
		return 0;
	})();
}
export function testResultDestructuring(
	result:
		| {
				readonly ok: true;
				value: string;
		  }
		| {
				readonly ok: false;
				error: string;
		  },
): string {
	return (() => {
		const __match = result;
		switch (__match.ok) {
			case true: {
				const value = __match;
				return `Success: ${value}`;
			}
			case false: {
				return "Error occurred";
			}
		}
	})();
}
export function testEnumDestructuring(color: Color): string {
	return (() => {
		const __match = color;
		switch (__match.tag) {
			case "Named": {
				const { name } = __match;
				return `Color name: ${name}`;
			}
			default: {
				return "Other color";
			}
		}
	})();
}
export function testTripleNested(arg0: [User, Rectangle]): string {
	const [user, rectangle] = arg0;
	return (() => {
		const __match = user.email;
		if (__match !== null) {
			const email = __match;
			return (() => {
				const {
					topLeft: { x: x1, y: y1 },
					bottomRight: { x: x2, y: y2 },
				} = rectangle;
				return `${user.name} (${user.age}, ${email}) owns rectangle from (${x1},${y1}) to (${x2},${y2})`;
			})();
		}
		const none = __match;
		return "User has no email";
	})();
}
export function testMixedTupleDestructuring(
	arg0: [string, Point, Vec<number>],
): string {
	const [name, { x, y }, values] = arg0;
	return `${name} at (${x}, ${y}) with ${values.len()} values`;
}
export function testClosureWithDestructuring(): number {
	const points = Vec.from<[number, number]>([
		[1, 2],
		[3, 4],
		[5, 6],
	]);
	return points
		.asSlice()
		.map(([x, y]) => x + y)
		.reduce((__a, __b) => __a + __b, 0);
}
export function testGenericDestructuring<T>(option: T | null): T | null {
	return option;
}
export function testWhereClauseDestructuring<T>(arg0: Point): T {
	const { x, y } = arg0;
	return undefined;
}
