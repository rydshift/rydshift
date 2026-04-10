import { Option, Vec } from "@mirror/typescript";
export namespace simpleExamples {
	export function add(a: number, b: number): number {
		return a + b;
	}
	export interface Person {
		name: string;
		age: number;
		email: string | null;
	}
	export type Color = "Blue" | "Red" | "Green";
	export type Message =
		| {
				readonly tag: "Write";
				0: string;
		  }
		| {
				readonly tag: "Quit";
		  }
		| {
				readonly tag: "Move";
				x: number;
				y: number;
		  };
	export namespace Person {
		export function make(name: string, age: number): Person {
			return {
				name: name,
				age: age,
				email: null,
			} as Person;
		}
		export function setEmail(self: Person, email: string): undefined {
			self.email = email;
		}
		export function greet(self: Person): string {
			return `Hello, my name is ${self.name}`;
		}
	}
	export function processNumbers(numbers: Vec<number>): Vec<number> {
		return numbers
			.asSlice()
			.filter((x) => x > 0)
			.map((x) => x * 2);
	}
	export function main(): undefined {
		let person = Person.make("Alice", 30);
		Person.set_email(person, "alice@example.com");
		(() => {
			console.log(`${Person.greet(person)}`);
		})();
		const numbers = undefined;
		const processed = processNumbers(numbers);
		(() => {
			console.log(
				`Processed numbers: ${Array.isArray(processed) ? processed.join(",") : processed}`,
			);
		})();
	}
}
