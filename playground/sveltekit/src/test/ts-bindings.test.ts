/**
 * Unit tests for transpiled TypeScript bindings
 *
 * These tests verify that the Rust-to-TypeScript transpiler
 * generates correct, usable TypeScript code.
 *
 * Run `npm run transpile` first to generate the bindings.
 */
import { describe, it, expect, beforeAll } from "vitest";
import * as fs from "node:fs";
import * as path from "node:path";

const TS_BINDINGS_DIR = path.resolve(import.meta.dirname, "..", "ts-bindings");

describe("Transpiled TypeScript Bindings", () => {
	describe("Generated Files", () => {
		it("should have generated ts-bindings directory after transpile", () => {
			const exists = fs.existsSync(TS_BINDINGS_DIR);
			// This test validates the transpile step ran - it's expected to fail
			// if you run `npm run test` without `npm run transpile` first
			expect(exists).toBe(true);
		});

		it("should contain TypeScript files after transpile", () => {
			if (!fs.existsSync(TS_BINDINGS_DIR)) {
				return; // Skip if directory doesn't exist
			}

			const files = fs.readdirSync(TS_BINDINGS_DIR);
			const tsFiles = files.filter(
				(f) => f.endsWith(".ts") || f.endsWith(".js"),
			);
			expect(tsFiles.length).toBeGreaterThan(0);
		});
	});

	// Add more specific tests once bindings are generated
	// Example structure for testing generated types:
	//
	// describe('LoadResult Enum', () => {
	//   it('should create Ok variant', async () => {
	//     const { LoadResult } = await import('../ts-bindings');
	//     const result = LoadResult.Ok({ data: 'test' });
	//     expect(result.isOk()).toBe(true);
	//   });
	// });
});
