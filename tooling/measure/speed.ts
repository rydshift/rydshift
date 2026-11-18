// How fast a Rust program runs once compiled and bundled against each build of the runtime.
// Every `pub fn` of the program that takes no arguments is a case; its return value is the
// checksum the builds must agree on.
// usage: node speed.ts --mirror <label>=<index.ts> [--mirror <label>=<index.ts> ...]
//            [--compiler <label>=<executable>] [--islands] [--engine <node|deno>] [--wrap] <program.rs> ...
// `--compiler` compiles the program for the build `label` with `executable compile <program> --out
// <dir>`, another revision's compiler, as its runtime takes what that compiler writes; every other
// build takes what this tree's compiler writes.
// `--islands` compiles with this tree's compiler opting in to islands, and writes each island
// beside the bundle that loads it.
// `--engine` runs the bundles under Node, the default, or Deno, whose Web Workers an island's
// threads run in.
// `--wrap` runs each bundle inside one function instead of at the top level of a module.
// The builds are run in turn `--repeats` times and the fastest run of each case is kept, so a
// busy moment on the machine does not count against whichever build was running.
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, dirname, resolve } from "node:path";
import { parseArgs } from "node:util";
import { bundle, ROOT } from "./bundle.ts";

const { values, positionals } = parseArgs({
	allowPositionals: true,
	options: {
		mirror: { type: "string", multiple: true, default: [] },
		compiler: { type: "string", multiple: true, default: [] },
		rounds: { type: "string", default: "7" },
		slice: { type: "string", default: "300" },
		wrap: { type: "boolean", default: false },
		islands: { type: "boolean", default: false },
		engine: { type: "string", default: "node" },
		repeats: { type: "string", default: "3" },
	},
});
if (positionals.length === 0 || values.mirror.length === 0) {
	throw new Error("usage: node speed.ts --mirror <label>=<index.ts> [--mirror ...] <program.rs> ...");
}
const WORK = resolve(ROOT, "target/measure");

/** The command that runs a bundle, before the bundle's path. */
const ENGINES: Record<string, [string, ...string[]]> = {
	node: [process.execPath],
	deno: ["deno", "run", "--allow-read"],
};
const engine = ENGINES[values.engine];
if (engine === undefined) throw new Error(`--engine is node or deno, not \`${values.engine}\``);

interface Runtime { label: string; index: string }
const runtimes: Runtime[] = values.mirror.map((entry) => {
	const separator = entry.indexOf("=");
	if (separator < 1) throw new Error(`--mirror takes <label>=<index.ts>, not \`${entry}\``);
	return { label: entry.slice(0, separator), index: resolve(entry.slice(separator + 1)) };
});

/** The compiler each build's program is compiled with, by label, where it is not this tree's. */
const compilers = new Map<string, string>(values.compiler.map((entry) => {
	const separator = entry.indexOf("=");
	if (separator < 1) throw new Error(`--compiler takes <label>=<executable>, not \`${entry}\``);
	return [entry.slice(0, separator), resolve(entry.slice(separator + 1))];
}));

/** Compiles `program` into `out` with `executable`, or this tree's compiler. */
function compile(program: string, out: string, executable: string | undefined): void {
	mkdirSync(out, { recursive: true });
	if (executable === undefined) {
		const islands = values.islands ? ["--islands"] : [];
		const arguments_ = ["run", "rydshift", "compile", "--backend", "typescript", ...islands, resolve(program), "--out", out];
		execFileSync("pixi", arguments_, { cwd: ROOT, stdio: "inherit" });
		return;
	}
	execFileSync(executable, ["compile", resolve(program), "--out", out], { cwd: ROOT, stdio: "inherit" });
}

interface Timing { milliseconds: number; result: string }

function isTiming(value: unknown): value is Timing {
	return typeof value === "object" && value !== null && "milliseconds" in value && typeof value.milliseconds === "number" &&
		"result" in value && typeof value.result === "string";
}

/** The module that times every case and prints the timings as JSON. */
function entryOf(generated: string, cases: string[]): string {
	return [
		`import { ${cases.join(", ")} } from ${JSON.stringify(generated)};`,
		`const cases = { ${cases.join(", ")} };`,
		`const timings = {};`,
		`for (const [name, run] of Object.entries(cases)) {`,
		`	let last = run();`,
		`	const warm = performance.now() + ${Number(values.slice)};`,
		`	while (performance.now() < warm) last = run();`,
		`	const samples = [];`,
		`	for (let round = 0; round < ${Number(values.rounds)}; round += 1) {`,
		`		const start = performance.now();`,
		`		let calls = 0;`,
		`		while (performance.now() - start < ${Number(values.slice)}) { last = run(); calls += 1; }`,
		`		samples.push((performance.now() - start) / calls);`,
		`	}`,
		`	samples.sort((left, right) => left - right);`,
		`	timings[name] = { milliseconds: samples[Math.floor(samples.length / 2)], result: String(last) };`,
		`}`,
		`console.log(JSON.stringify(timings));`,
		``,
	].join("\n");
}

for (const program of positionals) {
	const name = basename(program, ".rs");
	const generated = resolve(WORK, name, "generated");
	compile(program, generated, undefined);
	const index = resolve(generated, "index.ts");
	const cases = [...readFileSync(index, "utf8").matchAll(/^export function (\w+)\(\)/gm)].flatMap((match) => (match[1] === undefined ? [] : [match[1]]));
	if (cases.length === 0) throw new Error(`${program}: no \`pub fn\` without arguments`);

	const files = new Map<string, string>();
	for (const runtime of runtimes) {
		// A build with a compiler of its own takes what that compiler writes.
		const executable = compilers.get(runtime.label);
		const own = executable === undefined ? index : resolve(WORK, name, `generated-${runtime.label}`, "index.ts");
		if (executable !== undefined) compile(program, resolve(WORK, name, `generated-${runtime.label}`), executable);
		const { code, assets } = await bundle(entryOf(own, cases), runtime.index, true);
		const directory = resolve(WORK, name, runtime.label);
		mkdirSync(directory, { recursive: true });
		for (const [fileName, source] of assets) {
			mkdirSync(dirname(resolve(directory, fileName)), { recursive: true });
			writeFileSync(resolve(directory, fileName), source);
		}
		const file = resolve(directory, "bundle.mjs");
		writeFileSync(file, values.wrap ? `(() => {\n${code}\n})();\n` : code);
		files.set(runtime.label, file);
	}
	const timings = new Map<string, Map<string, Timing>>(runtimes.map((runtime) => [runtime.label, new Map<string, Timing>()]));
	for (let repeat = 0; repeat < Number(values.repeats); repeat += 1) {
		for (const runtime of runtimes) {
			const file = files.get(runtime.label);
			const fastest = timings.get(runtime.label);
			if (file === undefined || fastest === undefined) continue;
			const parsed: unknown = JSON.parse(execFileSync(engine[0], [...engine.slice(1), file], { encoding: "utf8" }));
			if (typeof parsed !== "object" || parsed === null) throw new Error(`${runtime.label}: the bundle printed no timings`);
			for (const [key, timing] of Object.entries(parsed)) {
				if (!isTiming(timing)) throw new Error(`${runtime.label}: malformed timing for ${key}`);
				const known = fastest.get(key);
				if (known === undefined || timing.milliseconds < known.milliseconds) fastest.set(key, timing);
			}
		}
	}

	const [first, ...others] = runtimes;
	if (first === undefined) continue;
	const header = [`${name}`.padEnd(26), ...runtimes.map((runtime) => `${runtime.label} ms`.padStart(14)), ...others.map((runtime) => `${runtime.label}/${first.label}`.padStart(18))];
	console.log(header.join(""));
	for (const key of cases) {
		const base = timings.get(first.label)?.get(key);
		if (base === undefined) continue;
		const row = [key.padEnd(26)];
		for (const runtime of runtimes) row.push((timings.get(runtime.label)?.get(key)?.milliseconds ?? Number.NaN).toFixed(4).padStart(14));
		for (const runtime of others) {
			const timing = timings.get(runtime.label)?.get(key);
			row.push(timing === undefined ? "".padStart(18) : `${(timing.milliseconds / base.milliseconds).toFixed(2)}x`.padStart(18));
			if (timing !== undefined && timing.result !== base.result) {
				throw new Error(`${key}: ${first.label} returns ${base.result}, ${runtime.label} returns ${timing.result}`);
			}
		}
		console.log(row.join(""));
	}
}
