export namespace consoleTest {
	export function testBasicPrintln(): undefined {
		(() => {
			console.log("");
		})();
		(() => {
			console.log("Hello, world!");
		})();
		(() => {
			console.log("This is a simple message");
		})();
	}
	export function testPrintlnWithVariables(): undefined {
		const name = "Alice";
		const age = 30;
		const score = 95.5;
		(() => {
			console.log(`Name: ${name}`);
		})();
		(() => {
			console.log(`Age: ${age}`);
		})();
		(() => {
			console.log(`Score: ${score}`);
		})();
		(() => {
			console.log(`User ${name} is ${age} years old with score ${score}`);
		})();
	}
	export function testPrintlnWithExpressions(): undefined {
		const x = 10;
		const y = 20;
		(() => {
			console.log(`x + y = ${x + y}`);
		})();
		(() => {
			console.log(`x * y = ${x * y}`);
		})();
		(() => {
			console.log(`Result: ${x > y ? "x is greater" : "y is greater"}`);
		})();
	}
	export function testPrintWithoutNewline(): undefined {
		(() => {
			console.log("This is ");
		})();
		(() => {
			console.log("printed ");
		})();
		(() => {
			console.log("without newlines");
		})();
	}
	export function testEprintlnErrorOutput(): undefined {
		(() => {
			console.error("This is an error message");
		})();
		(() => {
			console.error(`Error code: ${404}`);
		})();
		(() => {
			console.error("Failed to process: user_data.json");
		})();
	}
	export function testComplexFormatting(): undefined {
		const userName = "Bob";
		const userId = 12345;
		const isActive = true;
		const balance = 1250.75;
		(() => {
			console.log("User Profile:");
		})();
		(() => {
			console.log(`  ID: ${userId}`);
		})();
		(() => {
			console.log(`  Name: ${userName}`);
		})();
		(() => {
			console.log(`  Active: ${isActive}`);
		})();
		(() => {
			console.log(`  Balance: $${balance}`);
		})();
	}
	export interface User {
		name: string;
		age: number;
		email: string;
	}
	export function testPrintlnWithStructs(): undefined {
		const user = {
			name: "Charlie",
			age: 25,
			email: "charlie@example.com",
		} as User;
		(() => {
			console.log(`User: ${user.name} (${user.age}) - ${user.email}`);
		})();
	}
	export function testPrintlnWithArraysAndVectors(): undefined {
		const numbers = [1, 2, 3, 4, 5];
		const names = undefined;
		(() => {
			console.log(
				`Numbers array: ${Array.isArray(numbers) ? numbers.join(",") : numbers}`,
			);
		})();
		(() => {
			console.log(
				`Names vector: ${Array.isArray(names) ? names.join(",") : names}`,
			);
		})();
		(() => {
			for (const [i, name] of names.map((__v, __i) => [__i, __v] as const)) {
				(() => {
					console.log(`  ${i}: ${name}`);
				})();
			}
		})();
	}
	export function testDebugOutput(): undefined {
		const point = [10, 20];
		const maybeValue = 42;
		const result = {
			ok: true,
			value: "success",
		} as const;
		(() => {
			console.log(`Point: ${Array.isArray(point) ? point.join(",") : point}`);
		})();
		(() => {
			console.log(
				`Maybe value: ${Array.isArray(maybeValue) ? maybeValue.join(",") : maybeValue}`,
			);
		})();
		(() => {
			console.log(
				`Result: ${Array.isArray(result) ? result.join(",") : result}`,
			);
		})();
	}
	export function testMixedConsoleMethods(): undefined {
		(() => {
			console.log("Starting process...");
		})();
		(() => {
			console.log("Loading");
		})();
		(() => {
			for (const i of Array.from(
				{
					length: 3 - 1 + 1,
				},
				(_, __i) => 1 + __i,
			)) {
				(() => {
					console.log(".");
				})();
				(() => {
					console.log(` Step ${i}`);
				})();
			}
		})();
		(() => {
			console.log("Process completed successfully!");
		})();
		(() => {
			console.error("Warning: Some non-critical errors occurred");
		})();
	}
	export function main(): undefined {
		testBasicPrintln();
		testPrintlnWithVariables();
		testPrintlnWithExpressions();
		testPrintWithoutNewline();
		testEprintlnErrorOutput();
		testComplexFormatting();
		testPrintlnWithStructs();
		testPrintlnWithArraysAndVectors();
		testDebugOutput();
		testMixedConsoleMethods();
	}
}
