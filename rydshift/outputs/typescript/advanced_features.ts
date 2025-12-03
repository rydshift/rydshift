import { Vec } from "@mirror/typescript";
export function testBigintLiterals(): bigint {
	const bigI64 = BigInt("9007199254740993");
	const bigU64 = BigInt("18446744073709551615");
	const bigI128 = BigInt("170141183460469231731687303715884105727");
	const bigU128 = BigInt("340282366920938463463374607431768211455");
	return bigI64;
}
export function testBigintArithmetic(): bigint {
	const a = BigInt("1000000000000");
	const b = BigInt("2000000000000");
	return a + b;
}
export declare const staticNumber: number;
export declare const staticString: string;
export declare let mutableStatic: number;
export function getStaticNumber(): number {
	return undefined;
}
export function getStaticString(): string {
	return undefined;
}
export type Message =
	| {
			readonly tag: "Move";
			x: number;
			y: number;
	  }
	| {
			readonly tag: "Quit";
	  }
	| {
			readonly tag: "ChangeColor";
			r: number;
			g: number;
			b: number;
	  }
	| {
			readonly tag: "Write";
			0: string;
	  };
export function processMessage(msg: Message): string {
	return (() => {
		const __match = msg;
		switch (__match.tag) {
			case "Quit": {
				return "Quit message";
			}
			case "Move": {
				const { x, y } = __match;
				return `Move to (${x}, ${y})`;
			}
			case "Write": {
				const { [0]: text } = __match;
				return `Write: ${text}`;
			}
			case "ChangeColor": {
				const { r, g, b } = __match;
				return `Color: rgb(${r}, ${g}, ${b})`;
			}
		}
	})();
}
export function createMoveMessage(x: number, y: number): Message {
	return {
		tag: "Move",
		x: x,
		y: y,
	} as const;
}
export function createColorMessage(r: number, g: number, b: number): Message {
	return {
		tag: "ChangeColor",
		r: r,
		g: g,
		b: b,
	} as const;
}
export interface Point {
	x: number;
	y: number;
}
export namespace Point {
	export function make(x: number, y: number): Point {
		return {
			x: x,
			y: y,
		} as Point;
	}
	export function origin(): Point {
		return {
			x: 0.0,
			y: 0.0,
		} as Point;
	}
	export function distance_from_origin(self: Point): number {
		return Math.sqrt(self.x * self.x + self.y * self.y);
	}
	export function translate(self: Point, dx: number, dy: number): undefined {
		self.x += dx;
		self.y += dy;
	}
}
export function testPointMethods(): number {
	const p = Point.make(3.0, 4.0);
	return Point.distance_from_origin(p);
}
export type TrafficLight = "Red" | "Green" | "Yellow";
export namespace TrafficLight {
	export function duration(self: TrafficLight): number {
		return (() => {
			switch (self) {
				case "Red": {
					return 60;
				}
				case "Yellow": {
					return 5;
				}
				case "Green": {
					return 45;
				}
			}
		})();
	}
	export function next(self: TrafficLight): TrafficLight {
		return (() => {
			switch (self) {
				case "Red": {
					return "Green";
				}
				case "Yellow": {
					return "Red";
				}
				case "Green": {
					return "Yellow";
				}
			}
		})();
	}
	export function is_stop(self: TrafficLight): boolean {
		return (() => {
			const __match = self;
			if (__match === "Red" || __match === "Yellow") {
				return true;
			}
			if (__match === "Green") {
				return false;
			}
		})();
	}
}
export function testTrafficLight(): number {
	const light = "Red";
	return TrafficLight.duration(light);
}
export interface Drawable {
	area(): number;
	draw(): string;
	name(): string;
}
export interface Rectangle {
	width: number;
	height: number;
}
export namespace Rectangle {
	export function draw(self: Rectangle): string {
		return `Drawing rectangle ${self.width}x${self.height}`;
	}
	export function area(self: Rectangle): number {
		return self.width * self.height;
	}
	export function name(self: Rectangle): string {
		return "Rectangle";
	}
}
export interface Circle {
	radius: number;
}
export namespace Circle {
	export function draw(self: Circle): string {
		return `Drawing circle with radius ${self.radius}`;
	}
	export function area(self: Circle): number {
		return Math.PI * self.radius * self.radius;
	}
}
export function testDrawableRectangle(): number {
	const rect = {
		width: 10.0,
		height: 5.0,
	} as Rectangle;
	return Rectangle.area(rect);
}
export function testDrawableCircle(): number {
	const circle = {
		radius: 5.0,
	} as Circle;
	return Circle.area(circle);
}
export type Kilometers = number;
export type Miles = number;
export type Point2D = [number, number];
export type ResultString =
	| {
			readonly ok: true;
			value: string;
	  }
	| {
			readonly ok: false;
			error: string;
	  };
export function convertKmToMiles(km: Kilometers): Miles {
	return km * 0.621371;
}
export function distancePoint2D(p1: Point2D, p2: Point2D): number {
	const dx = p2[0] - p1[0];
	const dy = p2[1] - p1[1];
	return Math.sqrt(dx * dx + dy * dy);
}
export namespace mathUtils {
	export function add(a: number, b: number): number {
		return a + b;
	}
	export function multiply(a: number, b: number): number {
		return a * b;
	}
	export function isEven(n: number): boolean {
		return n % 2 === 0;
	}
}
export function testModuleFunctions(): number {
	return undefined;
}
export function unsafeFunction(): number {
	return 42;
}
export function functionWithUnsafeBlock(): number {
	const result = undefined;
	result;
}
export type Event =
	| {
			readonly tag: "Click";
			x: number;
			y: number;
			button: string;
	  }
	| {
			readonly tag: "KeyPress";
			key: string;
			modifiers: Vec<string>;
	  }
	| {
			readonly tag: "Custom";
			name: string;
			data: string;
	  }
	| {
			readonly tag: "Scroll";
			delta_x: number;
			delta_y: number;
	  };
export function describeEvent(event: Event): string {
	return (() => {
		const __match = event;
		switch (__match.tag) {
			case "Click": {
				const { x, y, button } = __match;
				return `Click at (${x}, ${y}) with ${button} button`;
			}
			case "KeyPress": {
				const { key, modifiers } = __match;
				if (modifiers.length === 0) {
					return `Key press: ${key}`;
				}
				return `Key press: ${key} with modifiers: ${modifiers}`;
			}
			case "Scroll": {
				const { deltaX, deltaY } = __match;
				return `Scroll by (${deltaX}, ${deltaY})`;
			}
			case "Custom": {
				const { name, data } = __match;
				return `Custom event '${name}': ${data}`;
			}
		}
	})();
}
export function asyncFetchData(): string {
	return "fetched data";
}
export function asyncProcess(): number {
	const data = undefined;
	return data.length;
}
