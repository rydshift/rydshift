#!/usr/bin/env -S deno run -A
/**
 * Test Syncer Script
 *
 * Crawls the rydshift lib modules and updates dispatch.rs with proper
 * function dispatching for all public functions.
 *
 * Handles edge cases:
 * - Impl methods vs standalone functions
 * - Nested submodules
 * - Complex types (structs, enums) with custom serialization
 * - Destructuring patterns in parameters
 * - Private types
 *
 * Usage: deno run -A tooling/test-harness/scripts/sync-dispatch.ts
 */

import { readFileSync, writeFileSync } from "fs";
import { join } from "path";

const LIB_DIR = join(import.meta.dir, "../../../rydshift/src/lib");
const DISPATCH_PATH = join(import.meta.dir, "../src/dispatch.rs");
const LIB_RS_PATH = join(import.meta.dir, "../src/lib.rs");

interface FunctionParam {
	name: string;
	type: string;
	originalPattern?: string; // For destructuring patterns
}

interface FunctionDef {
	name: string;
	params: FunctionParam[];
	returnType: string;
	isImplMethod: boolean;
	implType?: string; // The type this method belongs to (e.g., "Point", "Calculator")
	path: string[]; // Full path like ["advanced_features", "math_utils"]
}

interface StructDef {
	name: string;
	fields: { name: string; type: string; isPublic: boolean }[];
	hasDefault: boolean;
	hasSerialize: boolean;
}

interface EnumDef {
	name: string;
	variants: EnumVariant[];
}

interface EnumVariant {
	name: string;
	kind: "unit" | "tuple" | "struct";
	fields?: { name: string; type: string }[];
}

interface SubmoduleDef {
	name: string;
	functions: FunctionDef[];
	structs: StructDef[];
	enums: EnumDef[];
}

interface ModuleInfo {
	name: string;
	functions: FunctionDef[];
	structs: StructDef[];
	enums: EnumDef[];
	submodules: SubmoduleDef[];
	implBlocks: ImplBlock[];
}

interface ImplBlock {
	typeName: string;
	traitName?: string;
	methods: FunctionDef[];
}

// ============================================================================
// Parsing Functions
// ============================================================================

function parseModules(): string[] {
	const modRsPath = join(LIB_DIR, "mod.rs");
	const content = readFileSync(modRsPath, "utf-8");
	const moduleRegex = /pub\s+mod\s+(\w+)\s*;/g;
	const modules: string[] = [];
	let match;
	while ((match = moduleRegex.exec(content)) !== null) {
		modules.push(match[1]);
	}
	return modules;
}

function normalizeType(type: string): string {
	return type.trim().replace(/\s+/g, " ");
}

// Track brace depth to find matching braces
function findMatchingBrace(content: string, startIdx: number): number {
	let depth = 1;
	let i = startIdx;
	let inString = false;
	let inChar = false;
	let inLineComment = false;
	let inBlockComment = false;

	while (i < content.length && depth > 0) {
		const char = content[i];
		const nextChar = content[i + 1];

		if (inLineComment) {
			if (char === "\n") inLineComment = false;
		} else if (inBlockComment) {
			if (char === "*" && nextChar === "/") {
				inBlockComment = false;
				i++;
			}
		} else if (inString) {
			if (char === "\\" && nextChar) {
				i++; // Skip escaped char
			} else if (char === '"') {
				inString = false;
			}
		} else if (inChar) {
			if (char === "\\" && nextChar) {
				i++;
			} else if (char === "'") {
				inChar = false;
			}
		} else {
			if (char === "/" && nextChar === "/") {
				inLineComment = true;
				i++;
			} else if (char === "/" && nextChar === "*") {
				inBlockComment = true;
				i++;
			} else if (char === '"') {
				inString = true;
			} else if (char === "'" && content[i - 1] !== "&") {
				// Careful: &' is a lifetime, not a char
				inChar = true;
			} else if (char === "{") {
				depth++;
			} else if (char === "}") {
				depth--;
			}
		}
		i++;
	}
	return i;
}

// Parse a single parameter with potential destructuring
// Returns null for self params, or a FunctionParam with name, type, and optional pattern
function parseParam(paramStr: string, paramIndex: number = 0): FunctionParam | null {
	paramStr = paramStr.trim();
	if (!paramStr || paramStr === "self" || paramStr === "&self" || paramStr === "&mut self") {
		return null;
	}

	// Find the type separator - the last colon at depth 0
	let depth = 0;
	let lastColonIdx = -1;

	for (let i = 0; i < paramStr.length; i++) {
		const c = paramStr[i];
		if (c === "<" || c === "(" || c === "[" || c === "{") depth++;
		else if (c === ">" || c === ")" || c === "]" || c === "}") depth--;
		else if (c === ":" && depth === 0) lastColonIdx = i;
	}

	if (lastColonIdx === -1) return null;

	const pattern = paramStr.slice(0, lastColonIdx).trim();
	const type = normalizeType(paramStr.slice(lastColonIdx + 1));

	// Extract a simple name from the pattern
	let name: string;
	let originalPattern: string | undefined;

	// Check for destructuring patterns
	if (pattern.includes("{") || pattern.startsWith("[") || pattern.startsWith("(")) {
		originalPattern = pattern;
		// Generate a name from the type with index to ensure uniqueness
		const typeName = type
			.replace(/[^a-zA-Z0-9]/g, "_")
			.replace(/_+/g, "_")
			.replace(/^_|_$/g, "")
			.toLowerCase();
		name = `arg_${typeName}_${paramIndex}`;
	} else {
		// Simple identifier, possibly with & or mut
		name = pattern.replace(/^&\s*(mut\s+)?/, "").replace(/^mut\s+/, "").trim();
	}

	// Validate identifier
	if (!name.match(/^[a-zA-Z_][a-zA-Z0-9_]*$/)) {
		const typeName = type.replace(/[^a-zA-Z0-9]/g, "").toLowerCase();
		name = `arg_${typeName || "unknown"}_${paramIndex}`;
	}

	return { name, type, originalPattern };
}

// Parse function parameters
function parseParams(paramStr: string): FunctionParam[] {
	const params: FunctionParam[] = [];
	let depth = 0;
	let current = "";
	let paramIndex = 0;

	for (const char of paramStr) {
		if (char === "<" || char === "(" || char === "[" || char === "{") {
			depth++;
			current += char;
		} else if (char === ">" || char === ")" || char === "]" || char === "}") {
			depth--;
			current += char;
		} else if (char === "," && depth === 0) {
			const param = parseParam(current, paramIndex);
			if (param) params.push(param);
			current = "";
			paramIndex++;
		} else {
			current += char;
		}
	}

	const param = parseParam(current, paramIndex);
	if (param) params.push(param);

	return params;
}

// Parse struct definition
function parseStruct(content: string, startIdx: number): StructDef | null {
	// Get the struct header
	const headerMatch = content.slice(startIdx).match(/^pub\s+struct\s+(\w+)(?:<[^>]*>)?\s*\{/);
	if (!headerMatch) return null;

	const name = headerMatch[1];
	const bodyStart = startIdx + headerMatch[0].length;
	const bodyEnd = findMatchingBrace(content, bodyStart);
	const body = content.slice(bodyStart - 1, bodyEnd);

	const fields: { name: string; type: string; isPublic: boolean }[] = [];
	const fieldRegex = /(pub\s+)?(\w+)\s*:\s*([^,}]+)/g;
	let fieldMatch;

	while ((fieldMatch = fieldRegex.exec(body)) !== null) {
		fields.push({
			name: fieldMatch[2],
			type: normalizeType(fieldMatch[3]),
			isPublic: !!fieldMatch[1],
		});
	}

	// Check for derive attributes before the struct
	const beforeStruct = content.slice(Math.max(0, startIdx - 500), startIdx);
	const hasDefault = beforeStruct.includes("Default") || beforeStruct.includes("default");
	const hasSerialize = beforeStruct.includes("Serialize");

	return { name, fields, hasDefault, hasSerialize };
}

// Parse enum definition
function parseEnum(content: string, startIdx: number): EnumDef | null {
	const headerMatch = content.slice(startIdx).match(/^pub\s+enum\s+(\w+)(?:<[^>]*>)?\s*\{/);
	if (!headerMatch) return null;

	const name = headerMatch[1];
	const bodyStart = startIdx + headerMatch[0].length;
	const bodyEnd = findMatchingBrace(content, bodyStart);
	const body = content.slice(bodyStart - 1, bodyEnd);

	const variants: EnumVariant[] = [];

	// Parse variants - this is simplified, handles common cases
	const variantRegex = /(\w+)(?:\s*\{([^}]*)\}|\s*\(([^)]*)\))?/g;
	let variantMatch;

	while ((variantMatch = variantRegex.exec(body)) !== null) {
		const variantName = variantMatch[1];
		if (variantName === "pub" || variantName === "enum") continue;

		if (variantMatch[2]) {
			// Struct variant: Variant { field: Type }
			const fields: { name: string; type: string }[] = [];
			const fieldRegex = /(\w+)\s*:\s*([^,}]+)/g;
			let fieldMatch;
			while ((fieldMatch = fieldRegex.exec(variantMatch[2])) !== null) {
				fields.push({ name: fieldMatch[1], type: normalizeType(fieldMatch[2]) });
			}
			variants.push({ name: variantName, kind: "struct", fields });
		} else if (variantMatch[3]) {
			// Tuple variant: Variant(Type1, Type2)
			const types = variantMatch[3].split(",").map((t) => normalizeType(t));
			const fields = types.map((t, i) => ({ name: `${i}`, type: t }));
			variants.push({ name: variantName, kind: "tuple", fields });
		} else {
			// Unit variant: Variant
			variants.push({ name: variantName, kind: "unit" });
		}
	}

	return { name, variants };
}

// Parse impl block
function parseImplBlock(content: string, startIdx: number): ImplBlock | null {
	// Match: impl Type { or impl Trait for Type {
	const headerMatch = content.slice(startIdx).match(/^impl(?:<[^>]*>)?\s+(?:(\w+)\s+for\s+)?(\w+)(?:<[^>]*>)?\s*\{/);
	if (!headerMatch) return null;

	const traitName = headerMatch[1];
	const typeName = headerMatch[2];
	const bodyStart = startIdx + headerMatch[0].length;
	const bodyEnd = findMatchingBrace(content, bodyStart);
	const body = content.slice(bodyStart - 1, bodyEnd);

	const methods: FunctionDef[] = [];

	// Find pub fn declarations in the impl block
	const fnRegex = /pub\s+fn\s+(\w+)\s*\(([^)]*)\)\s*(?:->\s*([^{]+))?\s*\{/g;
	let fnMatch;

	while ((fnMatch = fnRegex.exec(body)) !== null) {
		const name = fnMatch[1];
		const paramStr = fnMatch[2];
		const returnType = fnMatch[3]?.trim() || "()";

		methods.push({
			name,
			params: parseParams(paramStr),
			returnType: normalizeType(returnType),
			isImplMethod: true,
			implType: typeName,
			path: [],
		});
	}

	return { typeName, traitName, methods };
}

// Parse inline submodule
function parseSubmodule(content: string, startIdx: number, parentPath: string[]): SubmoduleDef | null {
	const headerMatch = content.slice(startIdx).match(/^pub\s+mod\s+(\w+)\s*\{/);
	if (!headerMatch) return null;

	const name = headerMatch[1];
	const bodyStart = startIdx + headerMatch[0].length;
	const bodyEnd = findMatchingBrace(content, bodyStart);
	const body = content.slice(bodyStart - 1, bodyEnd);

	const functions: FunctionDef[] = [];
	const structs: StructDef[] = [];
	const enums: EnumDef[] = [];

	// Parse standalone functions in submodule
	const fnRegex = /pub\s+fn\s+(\w+)\s*\(([^)]*)\)\s*(?:->\s*([^{]+))?\s*\{/g;
	let fnMatch;

	while ((fnMatch = fnRegex.exec(body)) !== null) {
		const fnName = fnMatch[1];
		const paramStr = fnMatch[2];
		const returnType = fnMatch[3]?.trim() || "()";

		// Check if this is inside an impl block
		const beforeFn = body.slice(0, fnMatch.index);
		const implCount = (beforeFn.match(/\bimpl\b/g) || []).length;
		const closeBraceCount = (beforeFn.match(/\}/g) || []).length;

		if (implCount <= closeBraceCount) {
			functions.push({
				name: fnName,
				params: parseParams(paramStr),
				returnType: normalizeType(returnType),
				isImplMethod: false,
				path: [...parentPath, name],
			});
		}
	}

	return { name, functions, structs, enums };
}

// Parse a module file
function parseModule(moduleName: string): ModuleInfo {
	const filePath = join(LIB_DIR, `${moduleName}.rs`);
	let content: string;
	try {
		content = readFileSync(filePath, "utf-8");
	} catch (e) {
		console.error(`Failed to read module ${moduleName}:`, e);
		return { name: moduleName, functions: [], structs: [], enums: [], submodules: [], implBlocks: [] };
	}

	const functions: FunctionDef[] = [];
	const structs: StructDef[] = [];
	const enums: EnumDef[] = [];
	const submodules: SubmoduleDef[] = [];
	const implBlocks: ImplBlock[] = [];

	// Track impl block ranges to exclude their functions
	const implRanges: { start: number; end: number }[] = [];

	// First pass: find all impl blocks
	const implRegex = /\bimpl(?:<[^>]*>)?\s+(?:\w+\s+for\s+)?(\w+)(?:<[^>]*>)?\s*\{/g;
	let implMatch;
	while ((implMatch = implRegex.exec(content)) !== null) {
		const implBlock = parseImplBlock(content, implMatch.index);
		if (implBlock) {
			implBlocks.push(implBlock);
			const bodyStart = implMatch.index + implMatch[0].length;
			const bodyEnd = findMatchingBrace(content, bodyStart);
			implRanges.push({ start: implMatch.index, end: bodyEnd });
		}
	}

	// Find inline submodules
	const submodRegex = /pub\s+mod\s+(\w+)\s*\{/g;
	let submodMatch;
	const submodRanges: { start: number; end: number }[] = [];
	while ((submodMatch = submodRegex.exec(content)) !== null) {
		const submod = parseSubmodule(content, submodMatch.index, [moduleName]);
		if (submod) {
			submodules.push(submod);
			const bodyStart = submodMatch.index + submodMatch[0].length;
			const bodyEnd = findMatchingBrace(content, bodyStart);
			submodRanges.push({ start: submodMatch.index, end: bodyEnd });
		}
	}

	// Find structs
	const structRegex = /pub\s+struct\s+(\w+)/g;
	let structMatch;
	while ((structMatch = structRegex.exec(content)) !== null) {
		// Skip if inside impl or submodule
		const idx = structMatch.index;
		const inImpl = implRanges.some((r) => idx >= r.start && idx < r.end);
		const inSubmod = submodRanges.some((r) => idx >= r.start && idx < r.end);
		if (!inImpl && !inSubmod) {
			const struct = parseStruct(content, structMatch.index);
			if (struct) structs.push(struct);
		}
	}

	// Find enums
	const enumRegex = /pub\s+enum\s+(\w+)/g;
	let enumMatch;
	while ((enumMatch = enumRegex.exec(content)) !== null) {
		const idx = enumMatch.index;
		const inImpl = implRanges.some((r) => idx >= r.start && idx < r.end);
		const inSubmod = submodRanges.some((r) => idx >= r.start && idx < r.end);
		if (!inImpl && !inSubmod) {
			const enumDef = parseEnum(content, enumMatch.index);
			if (enumDef) enums.push(enumDef);
		}
	}

	// Find standalone functions (not in impl blocks or submodules)
	const fnRegex = /pub\s+fn\s+(\w+)\s*\(([^)]*)\)\s*(?:->\s*([^{]+))?\s*\{/g;
	let fnMatch;

	while ((fnMatch = fnRegex.exec(content)) !== null) {
		const idx = fnMatch.index;

		// Skip if inside impl block or submodule
		const inImpl = implRanges.some((r) => idx >= r.start && idx < r.end);
		const inSubmod = submodRanges.some((r) => idx >= r.start && idx < r.end);

		if (!inImpl && !inSubmod) {
			const name = fnMatch[1];
			const paramStr = fnMatch[2];
			const returnType = fnMatch[3]?.trim() || "()";

			// Skip functions returning Self
			if (returnType === "Self" || returnType.includes("-> Self")) {
				continue;
			}

			functions.push({
				name,
				params: parseParams(paramStr),
				returnType: normalizeType(returnType),
				isImplMethod: false,
				path: [moduleName],
			});
		}
	}

	return { name: moduleName, functions, structs, enums, submodules, implBlocks };
}

// ============================================================================
// Code Generation
// ============================================================================

function toCamelCase(str: string): string {
	return str.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
}

// Check if a type is "simple" (can be easily serialized)
function isSimpleType(type: string): boolean {
	const simple = [
		"i8", "i16", "i32", "i64", "i128",
		"u8", "u16", "u32", "u64", "u128",
		"f32", "f64",
		"bool", "char",
		"String", "&str", "()",
		"usize", "isize",
	];

	const baseType = type.replace(/&\s*(mut\s+)?/, "").trim();

	if (simple.includes(baseType)) return true;
	if (baseType.startsWith("Option<")) return true;
	if (baseType.startsWith("Result<")) return true;
	if (baseType.startsWith("Vec<")) return true;
	if (baseType.startsWith("&[")) return true;
	if (baseType.startsWith("[") && baseType.includes(";")) return true;
	if (baseType.startsWith("(") && baseType.endsWith(")")) return true;

	return false;
}

// Check if a return type can be serialized with json!()
function isSerializableReturnType(type: string, moduleStructs: StructDef[] = [], moduleEnums: EnumDef[] = []): boolean {
	const serializableTypes = [
		"()", "i8", "i16", "i32", "i64",
		"u8", "u16", "u32", "u64",
		"f32", "f64",
		"bool", "char", "String", "&str",
		"usize", "isize",
	];

	const baseType = type.replace(/&\s*(mut\s+)?/, "").trim();

	// Direct primitive types
	if (serializableTypes.includes(baseType)) return true;

	// Tuples of primitives
	if (baseType.startsWith("(") && baseType.endsWith(")")) {
		// Check if tuple contains only primitives
		const inner = baseType.slice(1, -1);
		const parts = splitByComma(inner);
		return parts.every((p) => isSerializableReturnType(p.trim(), moduleStructs, moduleEnums));
	}

	// Option of primitives or serializable types
	if (baseType.startsWith("Option<")) {
		const inner = baseType.slice(7, -1).trim();
		return isSerializableReturnType(inner, moduleStructs, moduleEnums);
	}

	// Result - check both Ok and Err types
	if (baseType.startsWith("Result<")) {
		const inner = baseType.slice(7, -1);
		const parts = splitByComma(inner);
		// Results serialize to {ok: bool, value/error: ...} so we need Ok type to be serializable
		return parts.length >= 1 && isSerializableReturnType(parts[0].trim(), moduleStructs, moduleEnums);
	}

	// Vec of primitives or serializable types
	if (baseType.startsWith("Vec<")) {
		const inner = baseType.slice(4, -1).trim();
		return isSerializableReturnType(inner, moduleStructs, moduleEnums);
	}

	// Check if it's a module struct with Serialize derive
	const structDef = moduleStructs.find((s) => s.name === baseType);
	if (structDef && structDef.hasSerialize) {
		return true;
	}

	// Check if it's a module enum with Serialize derive (check via module enums with all serializable fields)
	const enumDef = moduleEnums.find((e) => e.name === baseType);
	if (enumDef) {
		// Enums are typically serializable if we handle them specially
		return true;
	}

	return false;
}

// Split string by comma at depth 0
function splitByComma(str: string): string[] {
	const parts: string[] = [];
	let depth = 0;
	let current = "";

	for (const char of str) {
		if (char === "<" || char === "(" || char === "[" || char === "{") {
			depth++;
			current += char;
		} else if (char === ">" || char === ")" || char === "]" || char === "}") {
			depth--;
			current += char;
		} else if (char === "," && depth === 0) {
			parts.push(current);
			current = "";
		} else {
			current += char;
		}
	}
	if (current.trim()) parts.push(current);
	return parts;
}

// Check if a type uses private/complex types that we can't handle
function hasComplexType(type: string, moduleStructs: StructDef[], moduleEnums: EnumDef[]): boolean {
	// First, check for types that are always problematic
	const alwaysComplex = [
		"Rc<", "Arc<", "Box<", "Mutex<", "RwLock<",
		"BTreeMap", "HashMap", "HashSet", "VecDeque",
		"&mut ", "dyn ", "impl ",
		"'static", "'a",
	];

	for (const c of alwaysComplex) {
		if (type.includes(c)) {
			return true;
		}
	}

	const baseType = type.replace(/&\s*(mut\s+)?/, "").trim();

	// Recursively check Option, Result, Vec inner types
	if (baseType.startsWith("Option<")) {
		const inner = baseType.slice(7, -1).trim();
		return hasComplexType(inner, moduleStructs, moduleEnums);
	}
	if (baseType.startsWith("Result<")) {
		const inner = baseType.slice(7, -1);
		const parts = splitByComma(inner);
		return parts.some((p) => hasComplexType(p.trim(), moduleStructs, moduleEnums));
	}
	if (baseType.startsWith("Vec<")) {
		const inner = baseType.slice(4, -1).trim();
		return hasComplexType(inner, moduleStructs, moduleEnums);
	}
	// Tuples
	if (baseType.startsWith("(") && baseType.endsWith(")")) {
		const inner = baseType.slice(1, -1);
		const parts = splitByComma(inner);
		return parts.some((p) => hasComplexType(p.trim(), moduleStructs, moduleEnums));
	}

	// Primitive types are never complex
	const primitives = [
		"i8", "i16", "i32", "i64", "i128",
		"u8", "u16", "u32", "u64", "u128",
		"f32", "f64",
		"bool", "char",
		"String", "&str", "()",
		"usize", "isize",
	];
	if (primitives.includes(baseType)) {
		return false;
	}

	const knownTypes = new Set([
		...moduleStructs.map((s) => s.name),
		...moduleEnums.map((e) => e.name),
	]);

	// Extract type names from the type string for non-recursive cases
	const typeNames = type.match(/\b[A-Z][a-zA-Z0-9]*\b/g) || [];

	for (const typeName of typeNames) {
		// Skip built-in types
		if (["String", "Vec", "Option", "Result", "Box", "Rc", "Arc", "Some", "None", "Ok", "Err"].includes(typeName)) {
			continue;
		}

		// If it's a capitalized name not in our known types, it's complex
		if (!knownTypes.has(typeName)) {
			return true;
		}

		// If it's a struct/enum we know about, we have special handling for it
		// But only if we can actually extract it from JSON
		const structDef = moduleStructs.find((s) => s.name === typeName);
		if (structDef) {
			// Check if all fields are extractable
			for (const field of structDef.fields) {
				if (hasComplexType(field.type, moduleStructs, moduleEnums)) {
					return true;
				}
			}
		}
	}

	return false;
}

// Generate argument extractor for a parameter
function generateArgExtractor(
	param: FunctionParam,
	index: number,
	moduleName: string,
	moduleStructs: StructDef[],
	moduleEnums: EnumDef[]
): string {
	const { name, type, originalPattern } = param;
	const baseType = type.replace(/&\s*(mut\s+)?/, "").trim();

	// Primitive types
	if (baseType === "i32") {
		return `let ${name} = args.get(${index}).and_then(|v| v.as_i64()).unwrap_or(0) as i32;`;
	}
	if (baseType === "i64") {
		return `let ${name} = args.get(${index}).and_then(|v| v.as_i64()).unwrap_or(0);`;
	}
	if (baseType === "u32") {
		return `let ${name} = args.get(${index}).and_then(|v| v.as_u64()).unwrap_or(0) as u32;`;
	}
	if (baseType === "u64") {
		return `let ${name} = args.get(${index}).and_then(|v| v.as_u64()).unwrap_or(0);`;
	}
	if (baseType === "u8") {
		return `let ${name} = args.get(${index}).and_then(|v| v.as_u64()).unwrap_or(0) as u8;`;
	}
	if (baseType === "i8" || baseType === "i16") {
		return `let ${name} = args.get(${index}).and_then(|v| v.as_i64()).unwrap_or(0) as ${baseType};`;
	}
	if (baseType === "u16") {
		return `let ${name} = args.get(${index}).and_then(|v| v.as_u64()).unwrap_or(0) as u16;`;
	}
	if (baseType === "f32") {
		return `let ${name} = args.get(${index}).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;`;
	}
	if (baseType === "f64") {
		return `let ${name} = args.get(${index}).and_then(|v| v.as_f64()).unwrap_or(0.0);`;
	}
	if (baseType === "bool") {
		return `let ${name} = args.get(${index}).and_then(|v| v.as_bool()).unwrap_or(false);`;
	}
	if (baseType === "char") {
		return `let ${name} = args.get(${index}).and_then(|v| v.as_str()).and_then(|s| s.chars().next()).unwrap_or(' ');`;
	}
	if (baseType === "String" || baseType === "&str" || type.includes("&str")) {
		return `let ${name} = args.get(${index}).and_then(|v| v.as_str()).unwrap_or("").to_string();`;
	}
	if (baseType === "usize") {
		return `let ${name} = args.get(${index}).and_then(|v| v.as_u64()).unwrap_or(0) as usize;`;
	}
	if (baseType === "isize") {
		return `let ${name} = args.get(${index}).and_then(|v| v.as_i64()).unwrap_or(0) as isize;`;
	}

	// Option types
	if (baseType.startsWith("Option<")) {
		const inner = baseType.slice(7, -1).trim();
		if (inner === "i32") {
			return `let ${name} = parse_option_i32(args.get(${index}));`;
		}
		if (inner === "String") {
			return `let ${name} = parse_option_string(args.get(${index}));`;
		}
		if (inner === "(i32, i32)") {
			return `let ${name} = parse_option_tuple_i32(args.get(${index}));`;
		}
		if (inner === "(i32, String)") {
			return `let ${name} = parse_option_tuple(args.get(${index}));`;
		}
		if (inner === "Option<i32>") {
			return `let ${name} = parse_nested_option_i32(args.get(${index}));`;
		}
		// Option<Vec<primitive>>
		if (inner.startsWith("Vec<")) {
			const vecInner = inner.slice(4, -1).trim();
			if (vecInner === "i32") {
				return `let ${name} = parse_option_vec_i32(args.get(${index}));`;
			}
			if (vecInner === "String") {
				return `let ${name} = parse_option_vec_string(args.get(${index}));`;
			}
		}
		// For struct types in Option - use module-namespaced parser
		const structDef = moduleStructs.find((s) => s.name === inner);
		if (structDef) {
			return `let ${name} = parse_${moduleName}_option_${inner.toLowerCase()}(args.get(${index}));`;
		}
		return `let ${name} = parse_option_i32(args.get(${index})); // TODO: Option<${inner}>`;
	}

	// Result types
	if (baseType.startsWith("Result<")) {
		const inner = baseType.slice(7, -1);
		const parts = splitByComma(inner);
		const okType = parts[0]?.trim() || "";
		if (okType === "i32") {
			return `let ${name} = parse_result_i32_string(args.get(${index}));`;
		}
		if (okType === "String") {
			return `let ${name} = parse_result_string_string(args.get(${index}));`;
		}
		if (okType === "bool") {
			return `let ${name} = parse_result_bool_string(args.get(${index}));`;
		}
		if (okType === "()") {
			return `let ${name} = parse_result_unit_string(args.get(${index}));`;
		}
		return `let ${name} = parse_result_i32_string(args.get(${index})); // TODO: Result<${inner}>`;
	}

	// Tuple types
	if (baseType.startsWith("(") && baseType.endsWith(")")) {
		const inner = baseType.slice(1, -1);
		if (inner === "i32, i32") {
			return `let ${name} = {
                let arr = args.get(${index}).and_then(|v| v.as_array());
                let x = arr.and_then(|a| a.get(0)).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                let y = arr.and_then(|a| a.get(1)).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                (x, y)
            };`;
		}
		if (inner === "f64, f64") {
			return `let ${name} = {
                let arr = args.get(${index}).and_then(|v| v.as_array());
                let x = arr.and_then(|a| a.get(0)).and_then(|v| v.as_f64()).unwrap_or(0.0);
                let y = arr.and_then(|a| a.get(1)).and_then(|v| v.as_f64()).unwrap_or(0.0);
                (x, y)
            };`;
		}
		// Handle nested tuples like ((i32, i32), (i32, i32))
		if (inner === "(i32, i32), (i32, i32)") {
			return `let ${name} = {
                let arr = args.get(${index}).and_then(|v| v.as_array());
                let t1 = arr.and_then(|a| a.get(0)).and_then(|v| v.as_array());
                let t2 = arr.and_then(|a| a.get(1)).and_then(|v| v.as_array());
                let a = t1.and_then(|a| a.get(0)).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                let b = t1.and_then(|a| a.get(1)).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                let c = t2.and_then(|a| a.get(0)).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                let d = t2.and_then(|a| a.get(1)).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                ((a, b), (c, d))
            };`;
		}
		return `let ${name}: ${baseType} = Default::default(); // TODO: tuple ${inner}`;
	}

	// Array types [T; N]
	if (baseType.startsWith("[") && baseType.includes(";")) {
		const match = baseType.match(/\[(\w+);\s*(\d+)\]/);
		if (match) {
			const elemType = match[1];
			const size = parseInt(match[2]);
			if (elemType === "i32") {
				return `let ${name} = {
                let arr = args.get(${index}).and_then(|v| v.as_array());
                let mut result = [0i32; ${size}];
                if let Some(a) = arr {
                    for (i, v) in a.iter().enumerate().take(${size}) {
                        result[i] = v.as_i64().unwrap_or(0) as i32;
                    }
                }
                result
            };`;
			}
		}
		return `let ${name}: ${baseType} = Default::default(); // TODO: array`;
	}

	// Vec types
	if (baseType.startsWith("Vec<")) {
		const inner = baseType.slice(4, -1).trim();
		if (inner === "i32") {
			return `let ${name}: Vec<i32> = args.get(${index}).and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|v| v.as_i64().map(|n| n as i32)).collect()).unwrap_or_default();`;
		}
		if (inner === "String") {
			return `let ${name}: Vec<String> = args.get(${index}).and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect()).unwrap_or_default();`;
		}
		if (inner === "f64") {
			return `let ${name}: Vec<f64> = args.get(${index}).and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|v| v.as_f64()).collect()).unwrap_or_default();`;
		}
		return `let ${name}: Vec<_> = vec![]; // TODO: Vec<${inner}>`;
	}

	// Slice types &[T]
	if (baseType.startsWith("&[")) {
		const inner = baseType.slice(2, -1).trim();
		if (inner === "i32") {
			return `let ${name}_vec: Vec<i32> = args.get(${index}).and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|v| v.as_i64().map(|n| n as i32)).collect()).unwrap_or_default();
            let ${name} = &${name}_vec[..];`;
		}
		if (inner === "String") {
			return `let ${name}_vec: Vec<String> = args.get(${index}).and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect()).unwrap_or_default();
            let ${name} = &${name}_vec[..];`;
		}
		return `let ${name}_vec: Vec<i32> = vec![];
            let ${name} = &${name}_vec[..]; // TODO: &[${inner}]`;
	}

	// Check if it's a known struct from this module
	const structDef = moduleStructs.find((s) => s.name === baseType);
	if (structDef) {
		return generateStructExtractor(name, index, moduleName, structDef, moduleStructs, moduleEnums);
	}

	// Check if it's a known enum from this module
	const enumDef = moduleEnums.find((e) => e.name === baseType);
	if (enumDef) {
		return generateEnumExtractor(name, index, moduleName, enumDef, moduleStructs, moduleEnums);
	}

	// Fallback
	return `// TODO: parse ${name}: ${type}
            let ${name} = Default::default();`;
}

// Get explicit default value for a type (avoids relying on Default trait)
function getExplicitDefault(type: string, moduleName: string, moduleStructs: StructDef[] = [], moduleEnums: EnumDef[] = []): string {
	const baseType = type.replace(/&\s*(mut\s+)?/, "").trim();

	if (baseType === "i8" || baseType === "i16" || baseType === "i32" || baseType === "i64") return "0";
	if (baseType === "u8" || baseType === "u16" || baseType === "u32" || baseType === "u64") return "0";
	if (baseType === "isize" || baseType === "usize") return "0";
	if (baseType === "f32") return "0.0";
	if (baseType === "f64") return "0.0";
	if (baseType === "bool") return "false";
	if (baseType === "char") return "' '";
	if (baseType === "String" || baseType === "&str") return `String::new()`;
	if (baseType === "()") return "()";

	if (baseType.startsWith("Option<")) return "None";
	if (baseType.startsWith("Vec<")) return "vec![]";
	if (baseType.startsWith("Result<")) return `Err(String::new())`;

	// Check if nested struct
	const structDef = moduleStructs.find((s) => s.name === baseType);
	if (structDef) {
		const fields = structDef.fields.map((f) =>
			`${f.name}: ${getExplicitDefault(f.type, moduleName, moduleStructs, moduleEnums)}`
		).join(", ");
		return `${moduleName}::${baseType} { ${fields} }`;
	}

	// Check if enum - use first variant as default
	const enumDef = moduleEnums.find((e) => e.name === baseType);
	if (enumDef && enumDef.variants.length > 0) {
		const firstVariant = enumDef.variants[0];
		if (firstVariant.kind === "unit") {
			return `${moduleName}::${baseType}::${firstVariant.name}`;
		}
		if (firstVariant.kind === "tuple" && firstVariant.fields) {
			const fieldDefaults = firstVariant.fields.map((f) =>
				getExplicitDefault(f.type, moduleName, moduleStructs, moduleEnums)
			).join(", ");
			return `${moduleName}::${baseType}::${firstVariant.name}(${fieldDefaults})`;
		}
		if (firstVariant.kind === "struct" && firstVariant.fields) {
			const fieldDefaults = firstVariant.fields.map((f) =>
				`${f.name}: ${getExplicitDefault(f.type, moduleName, moduleStructs, moduleEnums)}`
			).join(", ");
			return `${moduleName}::${baseType}::${firstVariant.name} { ${fieldDefaults} }`;
		}
	}

	return "Default::default()";
}

// Generate struct field extractor
function generateStructExtractor(
	name: string,
	index: number,
	moduleName: string,
	struct: StructDef,
	moduleStructs?: StructDef[],
	moduleEnums?: EnumDef[]
): string {
	const allModuleStructs = moduleStructs || [];
	const allModuleEnums = moduleEnums || [];

	const fieldExtractors = struct.fields.map((f) => {
		if (f.type === "i32") {
			return `${f.name}: obj.get("${f.name}").and_then(|v| v.as_i64()).unwrap_or(0) as i32`;
		}
		if (f.type === "i64") {
			return `${f.name}: obj.get("${f.name}").and_then(|v| v.as_i64()).unwrap_or(0)`;
		}
		if (f.type === "f64") {
			return `${f.name}: obj.get("${f.name}").and_then(|v| v.as_f64()).unwrap_or(0.0)`;
		}
		if (f.type === "f32") {
			return `${f.name}: obj.get("${f.name}").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32`;
		}
		if (f.type === "String") {
			return `${f.name}: obj.get("${f.name}").and_then(|v| v.as_str()).unwrap_or("").to_string()`;
		}
		if (f.type === "bool") {
			return `${f.name}: obj.get("${f.name}").and_then(|v| v.as_bool()).unwrap_or(false)`;
		}
		if (f.type === "u8") {
			return `${f.name}: obj.get("${f.name}").and_then(|v| v.as_u64()).unwrap_or(0) as u8`;
		}
		if (f.type === "u32") {
			return `${f.name}: obj.get("${f.name}").and_then(|v| v.as_u64()).unwrap_or(0) as u32`;
		}
		if (f.type === "u64") {
			return `${f.name}: obj.get("${f.name}").and_then(|v| v.as_u64()).unwrap_or(0)`;
		}
		if (f.type.startsWith("Option<")) {
			const inner = f.type.slice(7, -1).trim();
			if (inner === "String") {
				return `${f.name}: obj.get("${f.name}").and_then(|v| if v.is_null() { None } else { v.as_str().map(|s| s.to_string()) })`;
			}
			if (inner === "i32") {
				return `${f.name}: obj.get("${f.name}").and_then(|v| if v.is_null() { None } else { v.as_i64().map(|n| n as i32) })`;
			}
			return `${f.name}: None`;
		}
		// Check if it's a nested struct we know about
		if (allModuleStructs.length > 0) {
			const nestedStruct = allModuleStructs.find((s) => s.name === f.type);
			if (nestedStruct) {
				// Generate nested struct extraction
				const nestedFields = nestedStruct.fields.map((nf) => {
					if (nf.type === "i32") {
						return `${nf.name}: nested.and_then(|o| o.get("${nf.name}")).and_then(|v| v.as_i64()).unwrap_or(0) as i32`;
					}
					if (nf.type === "f64") {
						return `${nf.name}: nested.and_then(|o| o.get("${nf.name}")).and_then(|v| v.as_f64()).unwrap_or(0.0)`;
					}
					if (nf.type === "String") {
						return `${nf.name}: nested.and_then(|o| o.get("${nf.name}")).and_then(|v| v.as_str()).unwrap_or("").to_string()`;
					}
					if (nf.type === "bool") {
						return `${nf.name}: nested.and_then(|o| o.get("${nf.name}")).and_then(|v| v.as_bool()).unwrap_or(false)`;
					}
					return `${nf.name}: ${getExplicitDefault(nf.type, moduleName, allModuleStructs, allModuleEnums)}`;
				}).join(", ");
				return `${f.name}: { let nested = obj.get("${f.name}").and_then(|v| v.as_object()); ${moduleName}::${f.type} { ${nestedFields} } }`;
			}
		}
		// Fallback - use explicit default
		return `${f.name}: ${getExplicitDefault(f.type, moduleName, allModuleStructs, allModuleEnums)}`;
	}).join(",\n                    ");

	const defaultFields = struct.fields.map((f) =>
		`${f.name}: ${getExplicitDefault(f.type, moduleName, allModuleStructs, allModuleEnums)}`
	).join(", ");

	return `let ${name} = if let Some(obj) = args.get(${index}).and_then(|v| v.as_object()) {
                ${moduleName}::${struct.name} {
                    ${fieldExtractors}
                }
            } else {
                ${moduleName}::${struct.name} { ${defaultFields} }
            };`;
}

// Generate enum variant extractor
function generateEnumExtractor(name: string, index: number, moduleName: string, enumDef: EnumDef, moduleStructs: StructDef[] = [], moduleEnums: EnumDef[] = []): string {
	const variantCases = enumDef.variants.map((v) => {
		if (v.kind === "unit") {
			return `"${v.name}" => ${moduleName}::${enumDef.name}::${v.name}`;
		}
		if (v.kind === "tuple" && v.fields) {
			const fieldExtractors = v.fields.map((f, i) => {
				if (f.type === "u8" || f.type === "i32") {
					return `obj.get("${i}").and_then(|v| v.as_i64()).unwrap_or(0) as ${f.type}`;
				}
				if (f.type === "String") {
					return `obj.get("${i}").and_then(|v| v.as_str()).unwrap_or("").to_string()`;
				}
				return getExplicitDefault(f.type, moduleName, moduleStructs, moduleEnums);
			}).join(", ");
			return `"${v.name}" => ${moduleName}::${enumDef.name}::${v.name}(${fieldExtractors})`;
		}
		if (v.kind === "struct" && v.fields) {
			const fieldExtractors = v.fields.map((f) => {
				if (f.type === "i32") {
					return `${f.name}: obj.get("${f.name}").and_then(|v| v.as_i64()).unwrap_or(0) as i32`;
				}
				if (f.type === "String") {
					return `${f.name}: obj.get("${f.name}").and_then(|v| v.as_str()).unwrap_or("").to_string()`;
				}
				if (f.type === "u8") {
					return `${f.name}: obj.get("${f.name}").and_then(|v| v.as_u64()).unwrap_or(0) as u8`;
				}
				return `${f.name}: ${getExplicitDefault(f.type, moduleName, moduleStructs, moduleEnums)}`;
			}).join(", ");
			return `"${v.name}" => ${moduleName}::${enumDef.name}::${v.name} { ${fieldExtractors} }`;
		}
		return `"${v.name}" => ${moduleName}::${enumDef.name}::${v.name}`;
	}).join(",\n                    ");

	// Default to first variant
	const defaultVariant = enumDef.variants[0];
	let defaultValue = `${moduleName}::${enumDef.name}::${defaultVariant.name}`;
	if (defaultVariant.kind === "tuple" && defaultVariant.fields) {
		defaultValue += `(${defaultVariant.fields.map((f) => getExplicitDefault(f.type, moduleName, moduleStructs, moduleEnums)).join(", ")})`;
	} else if (defaultVariant.kind === "struct" && defaultVariant.fields) {
		defaultValue += ` { ${defaultVariant.fields.map((f) => `${f.name}: ${getExplicitDefault(f.type, moduleName, moduleStructs, moduleEnums)}`).join(", ")} }`;
	}

	return `let ${name} = if let Some(obj) = args.get(${index}).and_then(|v| v.as_object()) {
                let tag = obj.get("tag").and_then(|v| v.as_str()).unwrap_or("");
                match tag {
                    ${variantCases},
                    _ => ${defaultValue}
                }
            } else {
                ${defaultValue}
            };`;
}

// Generate result serialization for return type
function generateResultSerializer(returnType: string, moduleName: string, moduleEnums: EnumDef[]): string {
	// For enums, we need special serialization
	const enumDef = moduleEnums.find((e) => e.name === returnType);
	if (enumDef) {
		return `{
                let result = ${moduleName}::$FN$($ARGS$);
                let serialized = match &result {
                    ${enumDef.variants.map((v) => {
			if (v.kind === "unit") {
				return `${moduleName}::${enumDef.name}::${v.name} => json!({"tag": "${v.name}"})`;
			}
			if (v.kind === "tuple" && v.fields) {
				const fieldAccess = v.fields.map((_, i) => `v${i}`).join(", ");
				const fieldJson = v.fields.map((f, i) => `"${i}": v${i}`).join(", ");
				return `${moduleName}::${enumDef.name}::${v.name}(${fieldAccess}) => json!({"tag": "${v.name}", ${fieldJson}})`;
			}
			if (v.kind === "struct" && v.fields) {
				const fieldAccess = v.fields.map((f) => f.name).join(", ");
				const fieldJson = v.fields.map((f) => `"${f.name}": ${f.name}`).join(", ");
				return `${moduleName}::${enumDef.name}::${v.name} { ${fieldAccess} } => json!({"tag": "${v.name}", ${fieldJson}})`;
			}
			return `${moduleName}::${enumDef.name}::${v.name} => json!({"tag": "${v.name}"})`;
		}).join(",\n                    ")}
                };
                ExecutionResult::ok(serialized)
            }`;
	}

	// For Result types
	if (returnType.startsWith("Result<")) {
		return `{
                match ${moduleName}::$FN$($ARGS$) {
                    Ok(v) => ExecutionResult::ok(json!({"ok": true, "value": v})),
                    Err(e) => ExecutionResult::ok(json!({"ok": false, "error": format!("{:?}", e)})),
                }
            }`;
	}

	// Default: use json! macro
	return `ExecutionResult::ok(json!(${moduleName}::$FN$($ARGS$)))`;
}

// Check if a parameter type can be properly extracted from JSON
function canExtractParamType(type: string, moduleStructs: StructDef[], moduleEnums: EnumDef[]): boolean {
	// Cannot extract mutable references - we'd need to mutate and return
	if (type.includes("&mut ") || type.startsWith("mut ")) {
		return false;
	}

	// References to structs/complex types are problematic (except &str)
	// We'd need to create owned values and borrow them
	if (type.startsWith("&") && !type.startsWith("&str") && !type.startsWith("&[")) {
		const refType = type.slice(1).trim();
		// If it's a reference to a struct or complex type, filter it out
		const isStructRef = moduleStructs.some((s) => refType === s.name || refType.startsWith(`${s.name} `));
		if (isStructRef) {
			return false;
		}
	}

	const baseType = type.replace(/&\s*(mut\s+)?/, "").trim();

	// Primitive types we can extract
	const primitives = [
		"i8", "i16", "i32", "i64", "u8", "u16", "u32", "u64",
		"f32", "f64", "bool", "char", "String", "&str", "usize", "isize",
	];
	if (primitives.includes(baseType)) return true;

	// Unit type
	if (baseType === "()") return true;

	// Simple Option types
	if (baseType.startsWith("Option<")) {
		const inner = baseType.slice(7, -1).trim();
		// Option of primitives
		if (primitives.includes(inner)) return true;
		// Option of simple tuples
		if (inner === "(i32, i32)" || inner === "(i32, String)" || inner === "(f64, f64)") return true;
		// Nested Option<i32>
		if (inner === "Option<i32>") return true;
		// Option<Vec<primitive>>
		if (inner.startsWith("Vec<")) {
			const vecInner = inner.slice(4, -1).trim();
			if (primitives.includes(vecInner)) return true;
		}
		// Option of known simple struct
		const structDef = moduleStructs.find((s) => s.name === inner);
		if (structDef && structDef.fields.every((f) => primitives.includes(f.type) || f.type === "Option<String>")) {
			return true;
		}
		return false;
	}

	// Simple Result types
	if (baseType.startsWith("Result<")) {
		const inner = baseType.slice(7, -1);
		const parts = splitByComma(inner);
		if (parts.length < 2) return false;
		const okType = parts[0].trim();
		const errType = parts[1].trim();
		// Result<primitive, String>
		if (primitives.includes(okType) && errType === "String") return true;
		// Result<(), String>
		if (okType === "()" && errType === "String") return true;
		return false;
	}

	// Simple tuples
	if (baseType.startsWith("(") && baseType.endsWith(")")) {
		const inner = baseType.slice(1, -1);
		const parts = splitByComma(inner);
		// Tuples of primitives
		if (parts.every((p) => primitives.includes(p.trim()))) return true;
		// Nested tuple ((i32, i32), (i32, i32))
		if (inner === "(i32, i32), (i32, i32)") return true;
		return false;
	}

	// Arrays [T; N]
	if (baseType.startsWith("[") && baseType.includes(";")) {
		const match = baseType.match(/\[(\w+);\s*\d+\]/);
		if (match && primitives.includes(match[1])) return true;
		return false;
	}

	// Vec types
	if (baseType.startsWith("Vec<")) {
		const inner = baseType.slice(4, -1).trim();
		if (primitives.includes(inner)) return true;
		return false;
	}

	// Slice types
	if (baseType.startsWith("&[")) {
		const inner = baseType.slice(2, -1).trim();
		if (primitives.includes(inner)) return true;
		return false;
	}

	// Known structs with simple fields
	const structDef = moduleStructs.find((s) => s.name === baseType);
	if (structDef) {
		return structDef.fields.every((f) => canExtractParamType(f.type, moduleStructs, moduleEnums));
	}

	// Known enums
	const enumDef = moduleEnums.find((e) => e.name === baseType);
	if (enumDef) {
		// Check if all enum variant fields are extractable
		return enumDef.variants.every((v) => {
			if (!v.fields) return true;
			return v.fields.every((f) => primitives.includes(f.type) || f.type === "String");
		});
	}

	return false;
}

// Check if a function is dispatchable
function isFunctionDispatchable(fn: FunctionDef, moduleStructs: StructDef[], moduleEnums: EnumDef[]): boolean {
	// Check parameter types can be extracted
	for (const param of fn.params) {
		if (!canExtractParamType(param.type, moduleStructs, moduleEnums)) {
			return false;
		}
	}

	// Check return type for serializability
	if (!isSerializableReturnType(fn.returnType, moduleStructs, moduleEnums)) {
		return false;
	}

	return true;
}

// Generate dispatch function for a module
function generateDispatchFunction(module: ModuleInfo): string {
	// Collect all dispatchable functions (standalone + submodule)
	const allFunctions: { fn: FunctionDef; path: string }[] = [];

	// Standalone functions
	for (const fn of module.functions) {
		if (isFunctionDispatchable(fn, module.structs, module.enums)) {
			allFunctions.push({ fn, path: module.name });
		}
	}

	// Submodule functions
	for (const submod of module.submodules) {
		for (const fn of submod.functions) {
			if (isFunctionDispatchable(fn, module.structs, module.enums)) {
				allFunctions.push({ fn, path: `${module.name}::${submod.name}` });
			}
		}
	}

	if (allFunctions.length === 0) {
		return "";
	}

	const fnName = `dispatch_${module.name}`;

	let code = `
// =============================================================================
// ${module.name.replace(/_/g, " ").replace(/\b\w/g, (c) => c.toUpperCase())} Dispatch
// =============================================================================

fn ${fnName}(function: &str, args: &[Value]) -> ExecutionResult {
    match function {`;

	for (const { fn, path } of allFunctions) {
		const camelName = toCamelCase(fn.name);
		const snakeName = fn.name;

		// Generate argument extractors
		const extractors = fn.params
			.map((p, i) => generateArgExtractor(p, i, module.name, module.structs, module.enums))
			.join("\n            ");
		const argNames = fn.params.map((p) => p.name).join(", ");

		// Check if return type needs special handling
		let resultCode = generateResultSerializer(fn.returnType, path, module.enums);
		resultCode = resultCode.replace(/\$FN\$/g, snakeName).replace(/\$ARGS\$/g, argNames);

		// Generate the match arm
		if (path.includes("::")) {
			// Submodule function
			const submodName = path.split("::")[1];
			code += `
        "${submodName}.${snakeName}" | "${toCamelCase(submodName)}.${camelName}" | "${submodName}_${snakeName}" => {
            ${extractors}
            ${resultCode}
        }`;
		} else {
			code += `
        "${snakeName}" | "${camelName}" => {
            ${extractors}
            ${resultCode}
        }`;
		}
	}

	code += `
        _ => ExecutionResult::err(format!("Unknown function in ${module.name}: {}", function)),
    }
}
`;

	return code;
}

// Generate list entry for a module
function generateListEntry(module: ModuleInfo): string {
	const fnNames: string[] = [];

	for (const fn of module.functions) {
		if (isFunctionDispatchable(fn, module.structs, module.enums)) {
			fnNames.push(`"${fn.name}"`);
		}
	}

	for (const submod of module.submodules) {
		for (const fn of submod.functions) {
			if (isFunctionDispatchable(fn, module.structs, module.enums)) {
				fnNames.push(`"${submod.name}.${fn.name}"`);
			}
		}
	}

	if (fnNames.length === 0) return "";

	return `        ("${module.name}", vec![${fnNames.join(", ")}]),`;
}

// Generate helper function for struct Option parsing
function generateStructOptionParser(struct: StructDef, moduleName: string): string {
	const fieldExtractors = struct.fields.map((f) => {
		if (f.type === "i32") {
			return `${f.name}: obj.get("${f.name}").and_then(|v| v.as_i64()).unwrap_or(0) as i32`;
		}
		if (f.type === "f64") {
			return `${f.name}: obj.get("${f.name}").and_then(|v| v.as_f64()).unwrap_or(0.0)`;
		}
		if (f.type === "String") {
			return `${f.name}: obj.get("${f.name}").and_then(|v| v.as_str()).unwrap_or("").to_string()`;
		}
		if (f.type === "bool") {
			return `${f.name}: obj.get("${f.name}").and_then(|v| v.as_bool()).unwrap_or(false)`;
		}
		return `${f.name}: Default::default()`;
	}).join(",\n            ");

	// Include module name in function name to avoid duplicates (e.g., parse_option_types_user)
	const fnName = `parse_${moduleName}_option_${struct.name.toLowerCase()}`;

	return `
fn ${fnName}(value: Option<&Value>) -> Option<${moduleName}::${struct.name}> {
    value.and_then(|v| {
        if v.is_null() {
            None
        } else if let Some(obj) = v.as_object() {
            Some(${moduleName}::${struct.name} {
                ${fieldExtractors}
            })
        } else {
            None
        }
    })
}`;
}

// Generate the full dispatch.rs file
function generateDispatchRs(modules: ModuleInfo[]): string {
	const modulesWithFunctions = modules.filter((m) => {
		const hasFns = m.functions.some((fn) => isFunctionDispatchable(fn, m.structs, m.enums));
		const hasSubmodFns = m.submodules.some((sm) =>
			sm.functions.some((fn) => isFunctionDispatchable(fn, m.structs, m.enums))
		);
		return hasFns || hasSubmodFns;
	});

	const imports = modulesWithFunctions.map((m) => m.name).join(", ");

	const dispatchArms = modulesWithFunctions
		.map((m) => `        "${m.name}" => dispatch_${m.name}(function, args),`)
		.join("\n");

	const listEntries = modulesWithFunctions
		.map((m) => generateListEntry(m))
		.filter((e) => e)
		.join("\n");

	const dispatchFunctions = modulesWithFunctions.map((m) => generateDispatchFunction(m)).join("");

	// Generate additional struct parsers for Option types
	const structParsers: string[] = [];
	for (const m of modulesWithFunctions) {
		for (const s of m.structs) {
			// Check if any function uses Option<StructName>
			const usedInOption = m.functions.some((fn) =>
				fn.params.some((p) => p.type.includes(`Option<${s.name}>`))
			);
			if (usedInOption) {
				structParsers.push(generateStructOptionParser(s, m.name));
			}
		}
	}

	return `//! Dynamic function dispatch for parity testing
//!
//! This module provides a way to call any test function by module and function name,
//! enabling the TypeScript runner to execute Rust functions dynamically.
//!
//! AUTO-GENERATED by scripts/sync-dispatch.ts - DO NOT EDIT MANUALLY

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::panic::{self, AssertUnwindSafe};
use wasm_bindgen::prelude::*;

// Import all test modules
use tests::{
    ${imports}
};

/// Result of executing a test function
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionResult {
    pub success: bool,
    pub value: Value,
    pub error: Option<String>,
    pub stdout: Vec<String>,
    pub stderr: Vec<String>,
}

impl ExecutionResult {
    fn ok(value: Value) -> Self {
        Self {
            success: true,
            value,
            error: None,
            stdout: vec![],
            stderr: vec![],
        }
    }

    fn err(error: String) -> Self {
        Self {
            success: false,
            value: Value::Null,
            error: Some(error),
            stdout: vec![],
            stderr: vec![],
        }
    }

    fn panic(message: String) -> Self {
        Self {
            success: false,
            value: json!("panic"),
            error: Some(format!("panic: {}", message)),
            stdout: vec![],
            stderr: vec![],
        }
    }
}

/// Execute a function by module and function name with JSON arguments
#[wasm_bindgen(js_name = runTestFunction)]
pub fn run_test_function(module: &str, function: &str, args_json: &str) -> String {
    let args: Vec<Value> = serde_json::from_str(args_json).unwrap_or_default();

    let result = panic::catch_unwind(AssertUnwindSafe(|| {
        dispatch_function(module, function, &args)
    }));

    let execution_result = match result {
        Ok(exec_result) => exec_result,
        Err(panic_info) => {
            let msg = if let Some(s) = panic_info.downcast_ref::<&str>() {
                s.to_string()
            } else if let Some(s) = panic_info.downcast_ref::<String>() {
                s.clone()
            } else {
                "Unknown panic".to_string()
            };
            ExecutionResult::panic(msg)
        }
    };

    serde_json::to_string(&execution_result).unwrap_or_else(|e| {
        json!({
            "success": false,
            "value": null,
            "error": format!("Serialization error: {}", e),
            "stdout": [],
            "stderr": []
        })
        .to_string()
    })
}

/// List all available test functions
#[wasm_bindgen(js_name = listTestFunctions)]
pub fn list_test_functions() -> String {
    let functions = vec![
${listEntries}
    ];

    serde_json::to_string_pretty(&functions).unwrap_or_default()
}

/// Main dispatch function
fn dispatch_function(module: &str, function: &str, args: &[Value]) -> ExecutionResult {
    match module {
${dispatchArms}
        _ => ExecutionResult::err(format!("Unknown module: {}", module)),
    }
}
${dispatchFunctions}
// =============================================================================
// Helper Functions for Parsing Complex Types
// =============================================================================

fn parse_option_i32(value: Option<&Value>) -> Option<i32> {
    value.and_then(|v| {
        if v.is_null() {
            None
        } else {
            v.as_i64().map(|n| n as i32)
        }
    })
}

fn parse_option_string(value: Option<&Value>) -> Option<String> {
    value.and_then(|v| {
        if v.is_null() {
            None
        } else {
            v.as_str().map(|s| s.to_string())
        }
    })
}

fn parse_nested_option_i32(value: Option<&Value>) -> Option<Option<i32>> {
    match value {
        None => None,
        Some(v) if v.is_null() => Some(None),
        Some(v) => {
            if let Some(obj) = v.as_object() {
                if obj.get("inner").map_or(false, |i| i.is_null()) {
                    Some(None)
                } else {
                    obj.get("value")
                        .and_then(|n| n.as_i64())
                        .map(|n| Some(n as i32))
                }
            } else {
                v.as_i64().map(|n| Some(n as i32))
            }
        }
    }
}

fn parse_option_tuple(value: Option<&Value>) -> Option<(i32, String)> {
    value.and_then(|v| {
        if v.is_null() {
            None
        } else if let Some(arr) = v.as_array() {
            let num = arr.get(0).and_then(|n| n.as_i64()).unwrap_or(0) as i32;
            let text = arr
                .get(1)
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_string();
            Some((num, text))
        } else if let Some(obj) = v.as_object() {
            let num = obj
                .get("0")
                .or(obj.get("num"))
                .and_then(|n| n.as_i64())
                .unwrap_or(0) as i32;
            let text = obj
                .get("1")
                .or(obj.get("text"))
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_string();
            Some((num, text))
        } else {
            None
        }
    })
}

fn parse_option_tuple_i32(value: Option<&Value>) -> Option<(i32, i32)> {
    value.and_then(|v| {
        if v.is_null() {
            None
        } else if let Some(arr) = v.as_array() {
            let x = arr.get(0).and_then(|n| n.as_i64()).unwrap_or(0) as i32;
            let y = arr.get(1).and_then(|n| n.as_i64()).unwrap_or(0) as i32;
            Some((x, y))
        } else {
            None
        }
    })
}

fn parse_result_i32_string(value: Option<&Value>) -> Result<i32, String> {
    value.map_or(Err("No value".to_string()), |v| {
        if let Some(obj) = v.as_object() {
            if obj.get("ok").and_then(|b| b.as_bool()).unwrap_or(false) {
                obj.get("value")
                    .and_then(|n| n.as_i64())
                    .map(|n| Ok(n as i32))
                    .unwrap_or(Err("Invalid ok value".to_string()))
            } else {
                Err(obj
                    .get("error")
                    .and_then(|e| e.as_str())
                    .unwrap_or("Unknown error")
                    .to_string())
            }
        } else {
            Err("Invalid result format".to_string())
        }
    })
}

fn parse_result_string_string(value: Option<&Value>) -> Result<String, String> {
    value.map_or(Err("No value".to_string()), |v| {
        if let Some(obj) = v.as_object() {
            if obj.get("ok").and_then(|b| b.as_bool()).unwrap_or(false) {
                obj.get("value")
                    .and_then(|s| s.as_str())
                    .map(|s| Ok(s.to_string()))
                    .unwrap_or(Err("Invalid ok value".to_string()))
            } else {
                Err(obj
                    .get("error")
                    .and_then(|e| e.as_str())
                    .unwrap_or("Unknown error")
                    .to_string())
            }
        } else {
            Err("Invalid result format".to_string())
        }
    })
}

fn parse_result_bool_string(value: Option<&Value>) -> Result<bool, String> {
    value.map_or(Err("No value".to_string()), |v| {
        if let Some(obj) = v.as_object() {
            if obj.get("ok").and_then(|b| b.as_bool()).unwrap_or(false) {
                obj.get("value")
                    .and_then(|b| b.as_bool())
                    .map(Ok)
                    .unwrap_or(Err("Invalid ok value".to_string()))
            } else {
                Err(obj
                    .get("error")
                    .and_then(|e| e.as_str())
                    .unwrap_or("Unknown error")
                    .to_string())
            }
        } else {
            Err("Invalid result format".to_string())
        }
    })
}

fn parse_result_unit_string(value: Option<&Value>) -> Result<(), String> {
    value.map_or(Err("No value".to_string()), |v| {
        if let Some(obj) = v.as_object() {
            if obj.get("ok").and_then(|b| b.as_bool()).unwrap_or(false) {
                Ok(())
            } else {
                Err(obj
                    .get("error")
                    .and_then(|e| e.as_str())
                    .unwrap_or("Unknown error")
                    .to_string())
            }
        } else {
            Err("Invalid result format".to_string())
        }
    })
}

fn parse_option_vec_i32(value: Option<&Value>) -> Option<Vec<i32>> {
    value.and_then(|v| {
        if v.is_null() {
            None
        } else if let Some(arr) = v.as_array() {
            Some(arr.iter().filter_map(|x| x.as_i64().map(|n| n as i32)).collect())
        } else {
            None
        }
    })
}

fn parse_option_vec_string(value: Option<&Value>) -> Option<Vec<String>> {
    value.and_then(|v| {
        if v.is_null() {
            None
        } else if let Some(arr) = v.as_array() {
            Some(arr.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
        } else {
            None
        }
    })
}
${structParsers.join("\n")}
`;
}

// Generate lib.rs content
function generateLibRs(modules: ModuleInfo[]): string {
	const modulesWithFunctions = modules.filter((m) => {
		const hasFns = m.functions.some((fn) => isFunctionDispatchable(fn, m.structs, m.enums));
		const hasSubmodFns = m.submodules.some((sm) =>
			sm.functions.some((fn) => isFunctionDispatchable(fn, m.structs, m.enums))
		);
		return hasFns || hasSubmodFns;
	});

	const reexports = modulesWithFunctions.map((m) => `pub use tests::${m.name};`).join("\n");

	return `//! Test Harness for Rust-to-TypeScript Transpilation Verification
//!
//! This module provides a WASM-compatible test harness that can run the same
//! test cases against both the original Rust code and the transpiled TypeScript.
//!
//! AUTO-GENERATED by scripts/sync-dispatch.ts - DO NOT EDIT MANUALLY

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

// Re-export the rust2ts test lib functions for testing
${reexports}

// Dynamic dispatch module for parity testing
pub mod dispatch;

#[cfg(feature = "console_error_panic_hook")]
pub use console_error_panic_hook::set_once as set_panic_hook;

/// Test result structure
#[derive(Debug, Clone, Serialize, Deserialize)]
#[wasm_bindgen]
pub struct TestResult {
    name: String,
    passed: bool,
    expected: String,
    actual: String,
    error: Option<String>,
}

#[wasm_bindgen]
impl TestResult {
    #[wasm_bindgen(getter)]
    pub fn name(&self) -> String {
        self.name.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn passed(&self) -> bool {
        self.passed
    }

    #[wasm_bindgen(getter)]
    pub fn expected(&self) -> String {
        self.expected.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn actual(&self) -> String {
        self.actual.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn error(&self) -> Option<String> {
        self.error.clone()
    }
}

/// Test suite results
#[derive(Debug, Clone, Serialize, Deserialize)]
#[wasm_bindgen]
pub struct TestSuiteResult {
    total: u32,
    passed: u32,
    failed: u32,
    results: Vec<TestResult>,
}

#[wasm_bindgen]
impl TestSuiteResult {
    #[wasm_bindgen(getter)]
    pub fn total(&self) -> u32 {
        self.total
    }

    #[wasm_bindgen(getter)]
    pub fn passed(&self) -> u32 {
        self.passed
    }

    #[wasm_bindgen(getter)]
    pub fn failed(&self) -> u32 {
        self.failed
    }

    /// Get results as JSON string
    #[wasm_bindgen(js_name = toJson)]
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// Get a specific result by index
    pub fn get_result(&self, index: usize) -> Option<TestResult> {
        self.results.get(index).cloned()
    }

    /// Get the number of results
    #[wasm_bindgen(js_name = resultCount)]
    pub fn result_count(&self) -> usize {
        self.results.len()
    }
}

/// Initialize the WASM module
#[wasm_bindgen(start)]
pub fn init() {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}

/// Get version info
#[wasm_bindgen(js_name = getVersion)]
pub fn get_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
`;
}

// ============================================================================
// Main
// ============================================================================

async function main() {
	console.log("🔍 Parsing modules from rydshift lib...\n");

	const moduleNames = parseModules();
	console.log(`Found ${moduleNames.length} modules\n`);

	const modules: ModuleInfo[] = [];
	let totalFunctions = 0;
	let skippedFunctions = 0;

	for (const name of moduleNames) {
		const module = parseModule(name);
		modules.push(module);

		// Count dispatchable vs skipped functions
		for (const fn of module.functions) {
			if (isFunctionDispatchable(fn, module.structs, module.enums)) {
				totalFunctions++;
			} else {
				skippedFunctions++;
			}
		}

		for (const submod of module.submodules) {
			for (const fn of submod.functions) {
				if (isFunctionDispatchable(fn, module.structs, module.enums)) {
					totalFunctions++;
				} else {
					skippedFunctions++;
				}
			}
		}

		// Log module details
		const dispatchableFns = module.functions.filter((fn) =>
			isFunctionDispatchable(fn, module.structs, module.enums)
		);

		if (dispatchableFns.length > 0 || module.submodules.some((sm) => sm.functions.length > 0)) {
			console.log(`  📦 ${name}:`);
			console.log(`     Structs: ${module.structs.map((s) => s.name).join(", ") || "none"}`);
			console.log(`     Enums: ${module.enums.map((e) => e.name).join(", ") || "none"}`);
			console.log(`     Functions: ${dispatchableFns.length} dispatchable, ${module.functions.length - dispatchableFns.length} skipped`);
			if (module.submodules.length > 0) {
				console.log(`     Submodules: ${module.submodules.map((sm) => `${sm.name} (${sm.functions.length} fns)`).join(", ")}`);
			}
			console.log();
		}
	}

	console.log("📝 Generating dispatch.rs...");
	const dispatchContent = generateDispatchRs(modules);
	writeFileSync(DISPATCH_PATH, dispatchContent);
	console.log(`   Written to ${DISPATCH_PATH}`);

	console.log("\n📝 Generating lib.rs...");
	const libContent = generateLibRs(modules);
	writeFileSync(LIB_RS_PATH, libContent);
	console.log(`   Written to ${LIB_RS_PATH}`);

	console.log("\n✅ Sync complete!");
	console.log(`\n📊 Summary:`);
	console.log(`   - ${totalFunctions} dispatchable functions`);
	console.log(`   - ${skippedFunctions} functions skipped (complex types)`);
}

main().catch(console.error);
