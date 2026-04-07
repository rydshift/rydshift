export namespace mathematicalOperations {
	export function add(a: number, b: number): number {
		return a + b;
	}
	export function subtract(x: number, y: number): number {
		return x - y;
	}
	export function multiply(num1: number, num2: number): number {
		return num1 * num2;
	}
	export function divide(dividend: number, divisor: number): number {
		return divisor !== 0.0 ? dividend / divisor : 0.0;
	}
	export function calculateArea(width: number, height: number): number {
		return width * height;
	}
	export function calculatePerimeter(width: number, height: number): number {
		return 2.0 * (width + height);
	}
	export function isEven(number: number): boolean {
		return number % 2 === 0;
	}
	export function isPositive(value: number): boolean {
		return value > 0.0;
	}
	export function absoluteValue(number: number): number {
		return number < 0.0 ? -number : number;
	}
	export function maxOfTwo(a: number, b: number): number {
		return a > b ? a : b;
	}
	export function minOfTwo(x: number, y: number): number {
		return x < y ? x : y;
	}
	export function square(number: number): number {
		return number * number;
	}
	export function cube(value: number): number {
		return value * value * value;
	}
	export function calculateCompoundInterest(
		principal: number,
		rate: number,
		time: number,
	): number {
		const base = 1.0 + rate;
		const amount = principal * base ** time;
		return amount - principal;
	}
	export function celsiusToFahrenheit(celsius: number): number {
		return (celsius * 9.0) / 5.0 + 32.0;
	}
	export function fahrenheitToCelsius(fahrenheit: number): number {
		return ((fahrenheit - 32.0) * 5.0) / 9.0;
	}
	export function calculateBmi(weightKg: number, heightM: number): number {
		return (weightKg / heightM) * heightM;
	}
	export function calculateDistance(
		x1: number,
		y1: number,
		x2: number,
		y2: number,
	): number {
		const dx = x2 - x1;
		const dy = y2 - y1;
		return Math.sqrt(dx * dx + dy * dy);
	}
	export function sumOfRange(start: number, end: number): number {
		let total = 0;
		let current = start;
		(() => {
			while (current <= end) {
				total += current;
				current += 1;
			}
		})();
		return total;
	}
	export function factorial(n: number): number {
		return n <= 1 ? 1 : n * factorial(n - 1);
	}
}
