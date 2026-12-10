// How fast a pure-Rust program runs when compiled to Swift and built with `swift build -c release`.
// Every `pub fn` of the program that takes no arguments is timed; its return value is checked as
// a checksum across modes (unwinding vs aborting).
// usage: deno run -A tooling/measure/speed-swift.ts [--rounds 5] [--slice 200] [--aborting] <program.rs> ...
import { execFileSync } from "node:child_process";
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { basename, resolve } from "node:path";
import { parseArgs } from "node:util";
import { ROOT } from "./bundle.ts";

const { values, positionals } = parseArgs({
	allowPositionals: true,
	options: {
		rounds: { type: "string", default: "5" },
		slice: { type: "string", default: "200" },
		aborting: { type: "boolean", default: false },
	},
});
if (positionals.length === 0) {
	throw new Error(
		"usage: deno run -A tooling/measure/speed-swift.ts [--rounds 5] [--slice 200] [--aborting] <program.rs> ...",
	);
}

const WORK = resolve(ROOT, "target/measure-swift");
const ROUNDS = Number(values.rounds);
const SLICE_MS = Number(values.slice);

interface CaseSpec {
	name: string;
	throwing: boolean;
}

interface Timing {
	milliseconds: number;
	result: string;
}

function isTiming(value: unknown): value is Timing {
	return (
		typeof value === "object" &&
		value !== null &&
		"milliseconds" in value &&
		typeof value.milliseconds === "number" &&
		"result" in value &&
		typeof value.result === "string"
	);
}

function compileSwift(program: string, name: string, outDir: string, aborting: boolean): void {
	rmSync(outDir, { recursive: true, force: true });
	mkdirSync(outDir, { recursive: true });
	if (!aborting) {
		const args = [
			"run",
			"rydshift",
			"compile",
			"--backend",
			"swift",
			resolve(program),
			"--out",
			outDir,
		];
		execFileSync("pixi", args, { cwd: ROOT, stdio: "inherit" });
		return;
	}
	const crateDir = resolve(WORK, name, "crate-aborting");
	const srcDir = resolve(crateDir, "src");
	rmSync(crateDir, { recursive: true, force: true });
	mkdirSync(srcDir, { recursive: true });
	writeFileSync(
		resolve(crateDir, "Cargo.toml"),
		`[package]\nname = "measure_${name}"\nversion = "0.1.0"\nedition = "2024"\n\n[workspace]\n`,
	);
	writeFileSync(resolve(crateDir, "rydshift.toml"), `[translation]\npanics = "abort"\n`);
	cpSync(resolve(program), resolve(srcDir, "lib.rs"));
	const args = [
		"run",
		"rydshift",
		"build",
		"--manifest-path",
		resolve(crateDir, "Cargo.toml"),
		"--target-dir",
		resolve(WORK, "cargo-target"),
		"--backend",
		"swift",
		"--out",
		outDir,
	];
	execFileSync("pixi", args, { cwd: ROOT, stdio: "inherit" });
}

function packageSwift(mirrorPath: string, mirrorProduct: string): string {
	return `// swift-tools-version: 6.2
import PackageDescription

let package = Package(
    name: "MeasureSwift",
    platforms: [.macOS(.v15)],
    dependencies: [
        .package(path: ${JSON.stringify(mirrorPath)}),
    ],
    targets: [
        .executableTarget(
            name: "MeasureSwift",
            dependencies: [
                .product(name: ${JSON.stringify(mirrorProduct)}, package: ${JSON.stringify(basename(mirrorPath))}),
            ],
            path: "Sources/MeasureSwift"
        ),
    ]
)
`;
}

function harnessSwift(namespace: string, cases: CaseSpec[], hasStdLocations: boolean): string {
	const setLocations = hasStdLocations
		? `        RydshiftMirror.StdLocations.set(${namespace}._stdLocations)\n`
		: "";
	const entries = cases
		.map((item) => {
			const tryPrefix = item.throwing ? "try " : "";
			const signature = item.throwing ? "() throws -> String" : "() -> String";
			return `        (${JSON.stringify(item.name)}, { ${signature} in
            let value = ${tryPrefix}${namespace}.${item.name}()
            return String(describing: value)
        })`;
		})
		.join(",\n");
	return `import Foundation
import RydshiftMirror

@main
enum MeasureRunner {
    static func main() throws {
${setLocations}        let clock = ContinuousClock()
        let slice = Duration.milliseconds(${SLICE_MS})
        let cases: [(String, () throws -> String)] = [
${entries}
        ]
        var results: [String: [String: Any]] = [:]
        for (name, run) in cases {
            var last = try run()
            let warmEnd = clock.now + slice
            while clock.now < warmEnd { last = try run() }
            var samples: [Double] = []
            for _ in 0..<${ROUNDS} {
                let start = clock.now
                var calls = 0
                while clock.now - start < slice {
                    last = try run()
                    calls += 1
                }
                let elapsed = clock.now - start
                let ms = (Double(elapsed.components.seconds) * 1000.0) + (Double(elapsed.components.attoseconds) / 1e15)
                samples.append(ms / Double(max(calls, 1)))
            }
            samples.sort()
            results[name] = ["milliseconds": samples[samples.count / 2], "result": last]
        }
        let data = try JSONSerialization.data(withJSONObject: results, options: [.sortedKeys])
        print(String(data: data, encoding: .utf8)!)
    }
}
`;
}

for (const program of positionals) {
	const name = basename(program, ".rs");
	const mode = values.aborting ? "aborting" : "unwinding";
	const generated = resolve(WORK, name, `generated-${mode}`);
	compileSwift(program, name, generated, values.aborting);
	const files = execFileSync("ls", [generated], { encoding: "utf8" })
		.trim()
		.split("\n")
		.filter((file) => file.endsWith(".swift"));
	const rootFile = files.find((file) => file === "lib.swift") ?? files[0];
	if (!rootFile) throw new Error(`${program}: no Swift output generated`);
	const source = readFileSync(resolve(generated, rootFile), "utf8");
	const nsMatch = source.match(/public enum (\w+)\s*\{/);
	const namespace = nsMatch?.[1] ?? "crate";
	const cases: CaseSpec[] = [];
	for (const match of source.matchAll(
		/public static func (\w+)\(\)\s*(throws\([^)]*\)\s*)?->/g,
	)) {
		const fnName = match[1];
		if (fnName === undefined || fnName.startsWith("_")) continue;
		cases.push({ name: fnName, throwing: match[2] !== undefined });
	}
	if (cases.length === 0) throw new Error(`${program}: no public zero-arg functions found`);

	const pkgDir = resolve(WORK, name, `pkg-${mode}`);
	const srcDir = resolve(pkgDir, "Sources/MeasureSwift");
	rmSync(pkgDir, { recursive: true, force: true });
	mkdirSync(srcDir, { recursive: true });
	for (const file of files) {
		cpSync(resolve(generated, file), resolve(srcDir, file));
	}
	const hasStdLocations = source.includes("_stdLocations");
	const scratchPath = resolve(WORK, `build-${mode}`);
	const mirrorPath = resolve(ROOT, values.aborting ? "mirror/swift-aborting" : "mirror/swift");
	writeFileSync(resolve(pkgDir, "Package.swift"), packageSwift(mirrorPath, "RydshiftMirror"));
	writeFileSync(
		resolve(srcDir, "MeasureRunner.swift"),
		harnessSwift(namespace, cases, hasStdLocations),
	);
	execFileSync(
		"swift",
		["build", "-c", "release", "--package-path", pkgDir, "--scratch-path", scratchPath],
		{
			cwd: ROOT,
			stdio: "inherit",
		},
	);
	const binPath = resolve(scratchPath, "release/MeasureSwift");
	const output = execFileSync(binPath, { cwd: ROOT, encoding: "utf8" });
	const parsed: unknown = JSON.parse(output);
	if (typeof parsed !== "object" || parsed === null) {
		throw new Error(`${name}: malformed JSON output`);
	}
	console.log(`\n${name} (swift ${mode}, release)`);
	for (const item of cases) {
		const entry = Reflect.get(parsed, item.name);
		if (!isTiming(entry)) continue;
		console.log(
			`  ${item.name.padEnd(24)} ${entry.milliseconds.toFixed(4).padStart(10)} ms  (result=${entry.result})`,
		);
	}
}
