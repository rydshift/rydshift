export interface Vector2 {
	x: number;
	y: number;
}
export namespace Vector2 {
	export function add(self: Vector2, other: Vector2): Vector2 {
		return {
			x: self.x + other.x,
			y: self.y + other.y,
		} as Vector2;
	}
}
export function level1(): undefined {
	const v1 = {
		x: 1,
		y: 2,
	} as Vector2;
	const v2 = {
		x: 3,
		y: 4,
	} as Vector2;
	const v3 = v1 + v2;
	console.log(`${v3}`);
}
export interface SmartBox<T> {
	value: T;
}
export interface User {
	name: string;
}
export namespace User {
	export function say_hello(self: User): undefined {
		console.log(`Hello ${self.name}`);
	}
}
export function level2(): undefined {
	const myBox = {
		value: {
			name: "Rust",
		} as User,
	} as SmartBox;
	User.say_hello(myBox);
}
export function level3(): undefined {
	const data = 5;
	let mutRef1 = data.borrowMut();
	let mutRef2 = data.borrowMut();
	mutRef1 += 1;
	mutRef2 += 1;
}
export declare const globalLock: number;
export function dangerousFunction(): undefined {
	const _guard = undefined.lock();
}
export function level4(): undefined {
	dangerousFunction();
	const _guard2 = undefined.lock();
}
export function level5(): undefined {
	const x = "5";
	const x = (() => {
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
	const x = x + 5;
	console.log(`${x}`);
}
