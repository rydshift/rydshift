import {
	type Add,
	BTreeMap,
	HashMap,
	HashSet,
	Slice,
	Vec,
	VecDeque,
} from "@mirror/typescript";
export const ANSWER = 42;
export const PLANCK = 6.62607015e-34;
export const FLAG = true;
export const EMOJI = "🦀";
export type UserId = bigint;
export interface Cents {
	0: bigint;
}
export namespace Cents {
	export function add(self: Cents, rhs: Cents): Cents {
		return {
			0: BigInt(self[0] + BigInt(rhs[0])),
		} as Cents;
	}
}
export interface Tagged<T> {
	0: T;
	1: string;
}
export interface Summarize {
	summary(): string;
}
export interface Container {
	readonly Item?: unknown;
	len(): number;
	get(i: number): this["Item"] | null;
}
export interface Mathy<T extends number | bigint | string> {
	addThree(a: T, b: T, c: T): T;
}
export interface Matrix<T> {
	0: Vec<Vec<T>>;
}
export interface User {
	id: bigint;
	name: string;
	age: number;
	balance: Cents;
	tags: Vec<string>;
	prefs: BTreeMap<string, string>;
}
export interface Point {
	0: number;
	1: number;
}
export namespace Unit {}
export namespace User {
	export function summary(self: User): string {
		return `${self.name} (${self.age})`;
	}
}
export type Status = "Active" | "Inactive";
export type Message =
	| {
			readonly tag: "Move";
			x: number;
			y: number;
	  }
	| {
			readonly tag: "Write";
			0: string;
	  }
	| {
			readonly tag: "Quit";
	  }
	| {
			readonly tag: "ChangeColor";
			0: number;
			1: number;
			2: number;
	  };
export type AppError =
	| {
			readonly tag: "Io";
			code: number;
			reason: string;
	  }
	| {
			readonly tag: "NotFound";
	  }
	| {
			readonly tag: "Invalid";
			0: string;
	  };
export namespace AppError {
	export function fmt(self: AppError, f: unknown): unknown {
		return (() => {
			const __match = self;
			switch (__match.tag) {
				case "NotFound": {
					return undefined;
				}
				case "Invalid": {
					const { [0]: s } = __match;
					return undefined;
				}
				case "Io": {
					const { code, reason } = __match;
					return undefined;
				}
			}
		})();
	}
}
export interface RefHolder {
	s: string;
}
export function longest(x: string, y: string): string {
	return x.length >= y.length ? x : y;
}
export function accumulate<T>(values: Slice<T>): number {
	return values.len();
}
export function addGeneric<T>(a: T, b: T, tImpl: Add<T>): T {
	return ((__dbg) => {
		console.log(__dbg);
		return __dbg;
	})(tImpl.add(a, b));
}
export function histogram(words: Slice<string>): BTreeMap<string, number> {
	const map = BTreeMap.new<string, number>();
	(() => {
		for (const w of words) {
			map.insert(structuredClone(w), (map.get(structuredClone(w)) ?? 0) + 1);
		}
	})();
	return map;
}
export function transformNumbers(nums: Slice<bigint>): Vec<bigint> {
	return Vec.from(
		nums
			.map((__v, __i) => [__i, __v] as [number, bigint])
			.filter(([i, _0]) => i % 2 === 0)
			.map(([_1, n]) => BigInt(n) * BigInt(2))
			.slice(0, 10),
	);
}
export interface Boxed<T> {
	0: T;
}
export function sharedUsers(u: User): [User, User] {
	return [structuredClone(u), u];
}
export function handleMessage(msg: Message): string {
	return (() => {
		const __match = msg;
		switch (__match.tag) {
			case "Quit": {
				return "quit";
			}
			case "Move": {
				const { x, y } = __match;
				if (x === 0 && y === 0) {
					return "origin";
				}
				return `move to (${x}, ${y})`;
			}
			case "Write": {
				const { [0]: s } = __match;
				if (s.length === 0) {
					return "empty";
				}
				return `write: ${s}`;
			}
			case "ChangeColor": {
				const { [0]: r, [1]: g, [2]: b } = __match;
				if (r === 0 && g === 0 && b === 0) {
					return "black";
				}
				return `rgb(${r},${g},${b})`;
			}
		}
	})();
}
export function parsePositive(s: string):
	| {
			readonly ok: true;
			value: number;
	  }
	| {
			readonly ok: false;
			error: AppError;
	  } {
	const n = Number(s);
	if (Number.isNaN(n))
		return {
			ok: false,
			error: {
				tag: "Invalid",
				0: s,
			} as const,
		} as const;
	if (n === 0) {
		return {
			ok: false,
			error: {
				tag: "Invalid",
				0: "zero",
			} as const,
		} as const;
	}
	return {
		ok: true,
		value: n,
	} as const;
}
export function firstEven(nums: Slice<number>): number | null {
	return nums.find((n) => n % 2 === 0) ?? null;
}
export function tri(n: number): number {
	return (n * (n + 1)) / 2;
}
export interface Id<T> {
	raw: bigint;
	marker: T;
}
export function collectionsLab(): [
	VecDeque<number>,
	HashSet<string>,
	HashMap<string, bigint>,
] {
	const dq = new VecDeque<number>([1, 2, 3]);
	dq.pushFront(0);
	dq.pushBack(4);
	const set = HashSet.new<string>();
	(() => {
		for (const s of ["a", "b", "c", "a"]) {
			set.insert(s);
		}
	})();
	const map = HashMap.new<string, bigint>();
	(() => {
		for (const [k, v] of [
			["x", BigInt("1")],
			["y", BigInt("2")],
			["z", BigInt("3")],
		] as [string, bigint][]) {
			map.insert(k, v);
		}
	})();
	return [dq, set, map];
}
export function matrixDemo(): number {
	const m = {
		0: Vec.from<Vec<number>>([
			Vec.from<number>([1, 2, 3]),
			Vec.from<number>([4, 5, 6]),
		]),
	} as Matrix<number>;
	m[0][1][2] += 10;
	const s = m[0].flat().reduce((__a, __b) => __a + __b, 0);
	return s;
}
export function lookupUser(
	map: HashMap<UserId, User>,
	id: UserId,
):
	| {
			readonly ok: true;
			value: User;
	  }
	| {
			readonly ok: false;
			error: AppError;
	  } {
	return (() => {
		const __opt = map.get(id) ?? null;
		return __opt !== null
			? ({
					ok: true,
					value: __opt,
				} as const)
			: ({
					ok: false,
					error: {
						tag: "NotFound",
					} as const,
				} as const);
	})();
}
export function main(): undefined {
	const a = ANSWER;
	const b = BigInt("9007199254740992");
	const c = BigInt("1000000000000000000000000000000");
	const pi = Math.PI;
	const ok = FLAG;
	const letter = EMOJI;
	console.log(`prims: ${a} ${b} ${c} ${pi} ${ok} ${letter}`);
	console.error(
		`stderr: ${`Cents: ${
			{
				0: BigInt(123),
			} as Cents
		}`}`,
	);
	const u = {
		id: BigInt(7),
		name: "Jakob",
		age: 25,
		balance: {
			0: BigInt(2500),
		} as Cents,
		tags: Vec.from<unknown>(["dev", "rust"]),
		prefs: new BTreeMap<string, string>([["theme", "dark"]] as [
			string,
			string,
		][]),
	} as User;
	(() => {
		if (!(u.age > 18)) throw new Error("must be adult");
	})();
	console.log(`summary = ${User.summary(u)}`);
	const p = {
		0: 1.0,
		1: 2.5,
	} as Point;
	const _unit = undefined;
	const { [0]: x, [1]: y }: Point = p;
	console.log(`point: ${x}, ${y}`);
	const s1 = "alpha";
	const s2 = "alphabet";
	const longer = longest(s1, s2);
	const holder = {
		s: longer,
	} as RefHolder;
	((__dbg) => {
		console.log(__dbg);
		return __dbg;
	})(holder);
	const maybe = firstEven(Slice.from<number>([1, 3, 5, 8, 9]));
	console.log(`first_even: ${maybe ?? -(1)}`);
	(() => {
		const __match = parsePositive("13");
		switch (__match.ok) {
			case true: {
				const n = __match;
				return console.log(`n=${n}`);
			}
			case false: {
				const e = __match;
				return console.error(`err=${e}`);
			}
		}
	})();
	const nums = Vec.rangeBigInt(0, 20, true);
	const tx = transformNumbers(nums.asSlice());
	console.log(`transform: ${tx}`);
	const words = Vec.from<string>(["ab", "cd", "ab"]);
	const hist = histogram(words.asSlice());
	(() => {
		for (const [i, [k, v]] of Array.from(hist).map(
			(__v, __i) => [__i, __v] as [number, [string, number]],
		)) {
			console.log(`#${i} ${k} -> ${v}`);
		}
	})();
	const [_rcu, _arcu] = sharedUsers(structuredClone(u));
	const boxed = {
		0: u.balance,
	} as Boxed<Cents>;
	console.log(`boxed cents = ${boxed[0][0]}`);
	const [dq, set, map] = collectionsLab();
	console.log(`dq=${dq} set.len=${set.len()} has_x=${map.containsKey("x")}`);
	const sum = matrixDemo();
	console.log(`matrix sum = ${sum}`);
	(() => {
		for (const msg of [
			{
				tag: "Quit",
			} as const,
			{
				tag: "Move",
				x: 0,
				y: 0,
			} as const,
			{
				tag: "Move",
				x: 3,
				y: -2,
			} as const,
			{
				tag: "Write",
				0: "",
			} as const,
			{
				tag: "Write",
				0: "hey",
			} as const,
			{
				tag: "ChangeColor",
				0: 0,
				1: 0,
				2: 0,
			} as const,
			{
				tag: "ChangeColor",
				0: 10,
				1: 20,
				2: 30,
			} as const,
		]) {
			console.log(`msg -> ${handleMessage(msg)}`);
		}
	})();
	function first<C extends Container>(c: C): C["Item"] | null {
		return c.get(0) ?? null;
	}
	const users = Vec.from<User>([u]);
	console.log(
		`first user? ${first(users)
			.map((u) => structuredClone(u.name))
			.unwrapOrDefault()}`,
	);
	const tid = {
		0: BigInt("12345678901234567890"),
		1: "txn",
	} as Tagged<bigint>;
	console.log(`tagged = ${tid[0]} (${tid[1]})`);
	sum < 0
		? (() => {
				throw new Error("unreachable code reached");
			})()
		: undefined;
}
