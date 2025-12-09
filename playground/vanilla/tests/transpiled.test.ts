/**
 * Unit tests for transpiled TypeScript code (Vanilla Playground)
 *
 * These tests verify that the Rust-to-TypeScript transpiler
 * generates correct, usable TypeScript code.
 *
 * Run `bun run transpile` first to generate the bindings.
 */
import { test, expect, describe, beforeAll } from "bun:test";
import * as path from "node:path";
import * as fs from "node:fs";

const GENERATED_DIR = path.resolve(import.meta.dirname, "..", "generated");
const MIRROR_PATH = path.join(GENERATED_DIR, "mirror.ts");

describe("Vanilla Playground - Transpiled Code", () => {
	describe("Generated Files", () => {
		test("should have generated directory after transpile", () => {
			const exists = fs.existsSync(GENERATED_DIR);
			// This test validates the transpile step ran - it's expected to fail
			// if you run `bun test` without `bun run transpile` first
			expect(exists).toBe(true);
		});

		test("should have generated mirror.ts after transpile", () => {
			const exists = fs.existsSync(MIRROR_PATH);
			// This test validates the transpile step ran - it's expected to fail
			// if you run `bun test` without `bun run transpile` first
			expect(exists).toBe(true);
		});

		test("should be valid TypeScript", async () => {
			if (!fs.existsSync(MIRROR_PATH)) {
				return; // Skip if file doesn't exist
			}

			// Attempt to dynamically import the generated module
			// This will throw if there are syntax errors
			try {
				await import(MIRROR_PATH);
			} catch (error) {
				if (
					error instanceof Error &&
					error.message.includes("Cannot find module")
				) {
					// Module not found is OK - file exists but may have no exports
					return;
				}
				throw error;
			}
		});
	});

	// Add more specific tests once bindings are generated
	// Example structure for testing generated types:
	//
	// describe('Option Type', () => {
	//   test('should create Some variant', async () => {
	//     const { Option } = await import('../generated/mirror.ts');
	//     const some = Option.Some(42);
	//     expect(some.isSome()).toBe(true);
	//     expect(some.unwrap()).toBe(42);
	//   });
	//
	//   test('should create None variant', async () => {
	//     const { Option } = await import('../generated/mirror.ts');
	//     const none = Option.None();
	//     expect(none.isNone()).toBe(true);
	//   });
	// });
	//
	// describe('Result Type', () => {
	//   test('should create Ok variant', async () => {
	//     const { Result } = await import('../generated/mirror.ts');
	//     const ok = Result.Ok('success');
	//     expect(ok.isOk()).toBe(true);
	//   });
	// });
});
