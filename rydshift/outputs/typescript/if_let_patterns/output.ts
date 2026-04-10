import { Option, Result, Vec } from "@mirror/typescript";
export namespace ifLetPatterns {
	export type Color =
		| {
				readonly tag: "Green";
		  }
		| {
				readonly tag: "Rgb";
				0: number;
				1: number;
				2: number;
		  }
		| {
				readonly tag: "Red";
		  }
		| {
				readonly tag: "Named";
				name: string;
		  }
		| {
				readonly tag: "Blue";
		  };
	export interface Point {
		x: number;
		y: number;
	}
	export interface User {
		name: string;
		age: number;
		email: Option;
	}
	export function testBasicIfLet(maybeValue: number | null): string {
		return maybeValue !== null
			? (() => {
					const value = maybeValue;
					return `Got value: ${value}`;
				})()
			: "No value";
	}
	export function testIfLetResult(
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
		return result.ok === true
			? (() => {
					const success = result.value;
					return `Success: ${success}`;
				})()
			: "Failed";
	}
	export function testIfLetEnum(color: Color): string {
		return color.tag === "Rgb"
			? (() => {
					const { [0]: r, [1]: g, [2]: b } = color;
					return `RGB color: (${r}, ${g}, ${b})`;
				})()
			: color.tag === "Named"
				? (() => {
						const { name } = color;
						return `Named color: ${name}`;
					})()
				: "Basic color";
	}
	export function testIfLetTuple(pointTuple: [number, number] | null): string {
		return pointTuple !== null
			? (() => {
					const [x, y] = pointTuple;
					return `Point at (${x}, ${y})`;
				})()
			: "No point";
	}
	export function testIfLetStruct(maybePoint: Point | null): string {
		return maybePoint !== null
			? (() => {
					const { x, y } = maybePoint;
					return `Point with coordinates x=${x}, y=${y}`;
				})()
			: "No point available";
	}
	export function testIfLetNestedStruct(user: User): string {
		return user.email !== null
			? (() => {
					const email = user.email;
					return `User ${user.name} has email: ${email}`;
				})()
			: `User ${user.name} has no email`;
	}
	export function testComplexIfLet(
		result:
			| {
					readonly ok: true;
					value: Point | null;
			  }
			| {
					readonly ok: false;
					error: string;
			  },
	): string {
		return result.ok === true
			? (() => {
					const { x, y } = result.value;
					return `Successfully got point at (${x}, ${y})`;
				})()
			: result.ok === true
				? (() => {
						const none = result.value;
						return "Successfully got no point";
					})()
				: result.ok === false
					? (() => {
							const error = result.error;
							return `Error occurred: ${error}`;
						})()
					: "Unknown state";
	}
	export function testIfLetWithAdditionalConditions(
		maybeValue: number | null,
	): string {
		return maybeValue !== null
			? (() => {
					const value = maybeValue;
					return value > 10 ? `Large value: ${value}` : `Small value: ${value}`;
				})()
			: "No value to check";
	}
	export function testMultipleIfLetChains(
		first: number | null,
		second: string | null,
		third:
			| {
					readonly ok: true;
					value: boolean;
			  }
			| {
					readonly ok: false;
					error: string;
			  },
	): string {
		return first !== null
			? (() => {
					const num = first;
					return second !== null
						? (() => {
								const text = second;
								return third.ok === true
									? (() => {
											const flag = third.value;
											return `All values: ${num}, ${text}, ${flag}`;
										})()
									: `First two values: ${num}, ${text}`;
							})()
						: `Only first value: ${num}`;
				})()
			: "No values available";
	}
	export function testIfLetWithGuardLikeLogic(maybeUser: User | null): string {
		return maybeUser !== null
			? (() => {
					const user = maybeUser;
					return user.age >= 18
						? `Adult user: ${user.name}`
						: `Minor user: ${user.name}`;
				})()
			: "No user";
	}
	export function testIfLetDestructuringComplex(
		data:
			| [
					string,
					Point,
					(
						| {
								readonly ok: true;
								value: number;
						  }
						| {
								readonly ok: false;
								error: string;
						  }
					),
			  ]
			| null,
	): string {
		return data !== null
			? (() => {
					const [name, { x, y }, value] = data;
					return `Complex data: ${name} at (${x}, ${y}) with value ${value}`;
				})()
			: "Invalid or incomplete data";
	}
	export function testIfLetWithMutableBinding(
		maybeVec: Vec<number> | null,
	): number {
		return maybeVec !== null
			? (() => {
					const vec = maybeVec;
					vec.push(42);
					return vec.length;
				})()
			: 0;
	}
	export function testIfLetPatternAlternatives(
		value:
			| {
					readonly ok: true;
					value: number | null;
			  }
			| {
					readonly ok: false;
					error: string;
			  },
	): string {
		return value.ok === true
			? (() => {
					const n = value.value;
					return `Got number: ${n}`;
				})()
			: value.ok === true
				? (() => {
						const none = value.value;
						return "Got empty option";
					})()
				: "Got error";
	}
}
