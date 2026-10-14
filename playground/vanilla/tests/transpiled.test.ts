/**
 * Unit tests for transpiled TypeScript code (Vanilla Playground)
 *
 * These tests verify that the Rust-to-TypeScript transpiler
 * generates correct, usable TypeScript code.
 *
 * Run `deno task transpile` first to generate the bindings.
 */
import { describe, it as test } from "@std/testing/bdd";
import { expect } from "@std/expect";
import * as path from "node:path";
import * as fs from "node:fs";

const GENERATED_DIR = path.resolve(import.meta.dirname!, "..", "generated");
const LIB_PATH = path.join(GENERATED_DIR, "lib.js");

describe("Vanilla Playground - Generated Files", () => {
	test("should have generated directory after transpile", () => {
		const exists = fs.existsSync(GENERATED_DIR);
		expect(exists).toBe(true);
	});

	test("should have generated lib.js after transpile", () => {
		const exists = fs.existsSync(LIB_PATH);
		expect(exists).toBe(true);
	});

	test("should be valid JavaScript (can be imported)", async () => {
		const mod = await import(LIB_PATH);
		expect(mod).toBeDefined();
	});
});

describe("User Struct", () => {
	test("should create a User with User.make()", async () => {
		const { User } = await import(LIB_PATH);
		const user = User.make(1, "Alice", "alice@example.com");

		expect(user.id).toBe(1);
		expect(user.name).toBe("Alice");
		expect(user.email).toBe("alice@example.com");
		expect(user.active).toBe(true);
	});

	test("should check if user is active with User.isActive()", async () => {
		const { User } = await import(LIB_PATH);
		const user = User.make(1, "Bob", "bob@example.com");

		expect(User.isActive(user)).toBe(true);
	});

	test("should deactivate user with User.deactivate()", async () => {
		const { User } = await import(LIB_PATH);
		const user = User.make(1, "Charlie", "charlie@example.com");

		expect(user.active).toBe(true);
		User.deactivate(user);
		expect(user.active).toBe(false);
		expect(User.isActive(user)).toBe(false);
	});

	test("should format display name with User.displayName()", async () => {
		const { User } = await import(LIB_PATH);
		const user = User.make(1, "Diana", "diana@example.com");

		expect(User.displayName(user)).toBe("Diana (diana@example.com)");
	});
});

describe("Counter Struct", () => {
	test("should create a Counter with Counter.make()", async () => {
		const { Counter } = await import(LIB_PATH);
		const counter = Counter.make();

		expect(Counter.get(counter)).toBe(0);
	});

	test("should create a Counter with initial value using Counter.withValue()", async () => {
		const { Counter } = await import(LIB_PATH);
		const counter = Counter.withValue(10);

		expect(Counter.get(counter)).toBe(10);
	});

	test("should increment counter", async () => {
		const { Counter } = await import(LIB_PATH);
		const counter = Counter.make();

		Counter.increment(counter);
		expect(Counter.get(counter)).toBe(1);

		Counter.increment(counter);
		expect(Counter.get(counter)).toBe(2);
	});

	test("should decrement counter", async () => {
		const { Counter } = await import(LIB_PATH);
		const counter = Counter.withValue(5);

		Counter.decrement(counter);
		expect(Counter.get(counter)).toBe(4);
	});

	test("should add to counter", async () => {
		const { Counter } = await import(LIB_PATH);
		const counter = Counter.make();

		Counter.add(counter, 10);
		expect(Counter.get(counter)).toBe(10);

		Counter.add(counter, -3);
		expect(Counter.get(counter)).toBe(7);
	});

	test("should reset counter", async () => {
		const { Counter } = await import(LIB_PATH);
		const counter = Counter.withValue(100);

		Counter.reset(counter);
		expect(Counter.get(counter)).toBe(0);
	});
});

describe("Status Enum", () => {
	test("should export Status type", async () => {
		const mod = await import(LIB_PATH);
		// Status is a type alias, so we just check the module exports
		expect(mod).toBeDefined();
	});

	test("should be able to create Status variants manually", async () => {
		// Since Status is a discriminated union, we can create values directly
		const success: { readonly tag: "Success" } = { tag: "Success" };
		const pending: { readonly tag: "Pending" } = { tag: "Pending" };
		const failed: { readonly tag: "Failed"; 0: string } = {
			tag: "Failed",
			0: "Something went wrong",
		};

		expect(success.tag).toBe("Success");
		expect(pending.tag).toBe("Pending");
		expect(failed.tag).toBe("Failed");
		expect(failed[0]).toBe("Something went wrong");
	});
});

describe("Math Functions", () => {
	test("should add two numbers", async () => {
		const { add } = await import(LIB_PATH);

		expect(add(2, 3)).toBe(5);
		expect(add(-1, 1)).toBe(0);
		expect(add(0, 0)).toBe(0);
	});

	test("should multiply two numbers", async () => {
		const { multiply } = await import(LIB_PATH);

		expect(multiply(2, 3)).toBe(6);
		expect(multiply(-2, 3)).toBe(-6);
		expect(multiply(0, 100)).toBe(0);
	});

	test("should calculate factorial", async () => {
		const { factorial } = await import(LIB_PATH);

		expect(factorial(0)).toBe(1);
		expect(factorial(1)).toBe(1);
		expect(factorial(5)).toBe(120);
		expect(factorial(10)).toBe(3628800);
	});

	test("should check if number is even", async () => {
		const { isEven } = await import(LIB_PATH);

		expect(isEven(0)).toBe(true);
		expect(isEven(2)).toBe(true);
		expect(isEven(4)).toBe(true);
		expect(isEven(1)).toBe(false);
		expect(isEven(3)).toBe(false);
		expect(isEven(-2)).toBe(true);
		expect(isEven(-3)).toBe(false);
	});
});

describe("String Functions", () => {
	test("should greet by name", async () => {
		const { greet } = await import(LIB_PATH);

		expect(greet("World")).toBe("Hello, World!");
		expect(greet("Rust")).toBe("Hello, Rust!");
		expect(greet("")).toBe("Hello, !");
	});
});

describe("Island", () => {
	test("should hash a text's bytes in the island", async () => {
		const { checksum } = await import(LIB_PATH);

		expect(checksum("hello")).toBe(1335831723);
		expect(checksum("")).toBe(2166136261);
		expect(checksum("café \u{1F600}")).toBe(3693638546);
	});

	test("should give back a list of pairs from the island", async () => {
		const { byteCounts } = await import(LIB_PATH);

		expect(byteCounts("banana")).toEqual([[97, 3], [110, 2], [98, 1]]);
		expect(byteCounts("")).toEqual([]);
	});

	test("should throw a panic in the island as the panic it is, and go on", async () => {
		const { byteAt } = await import(LIB_PATH);

		expect(byteAt("abc", 2)).toBe(99);
		expect(() => byteAt("abc", 7)).toThrow("index 7 is past the end of 3 bytes");
		expect(byteAt("abc", 0)).toBe(97);
	});
});
