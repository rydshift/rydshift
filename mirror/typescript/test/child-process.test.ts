import { describe, expect, it } from "vitest";
import { render } from "../src/fmt/text.ts";
import { HOST_OS } from "../src/fs/host.ts";
import { kind, rawOsError } from "../src/io/error.ts";
import { capacity, ofText } from "../src/path/os-str.ts";
import { DebugCommand } from "../src/process/command-debug.ts";
import {
	commandArg,
	commandCurrentDir,
	commandEnv,
	commandEnvClear,
	commandEnvRemove,
	commandGetProgram,
	commandNew,
	commandStdin,
	commandStdout,
} from "../src/process/command.ts";
import {
	DebugExitStatus,
	DisplayExitStatus,
	exitStatusCode,
	exitStatusFromRaw,
	exitStatusSignal,
	exitStatusStoppedSignal,
} from "../src/process/exit-status.ts";
import { DebugOutput } from "../src/process/output.ts";
import { commandOutput, commandStatus } from "../src/process/spawn.ts";
import { stdioNull, stdioPiped } from "../src/process/stdio.ts";

const text = (value: string) => ofText(value);
const decoded = (bytes: readonly number[]) => new TextDecoder().decode(Uint8Array.from(bytes));

function shell(script: string) {
	return commandArg(commandArg(commandNew(text("sh")), text("-c")), text(script));
}

describe("a wait status", () => {
	it("is shown as Rust's Unix library shows it", () => {
		if (HOST_OS === "darwin") {
			const shown = [0, 256, 0x8b, 0x117f, 0x137f].map((raw) =>
				render(exitStatusFromRaw(raw), DisplayExitStatus.fmt),
			);
			expect(shown).toEqual([
				"exit status: 0",
				"exit status: 1",
				"signal: 11 (SIGSEGV) (core dumped)",
				"stopped (not terminated) by signal: 17 (SIGSTOP)",
				"continued (WIFCONTINUED)",
			]);
		} else {
			const shown = [0, 256, 0x8b, 0x137f, 0xffff, -1].map((raw) =>
				render(exitStatusFromRaw(raw), DisplayExitStatus.fmt),
			);
			expect(shown).toEqual([
				"exit status: 0",
				"exit status: 1",
				"signal: 11 (SIGSEGV) (core dumped)",
				"stopped (not terminated) by signal: 19 (SIGSTOP)",
				"continued (WIFCONTINUED)",
				"unrecognised wait status: -1 0xffffffff",
			]);
		}
		expect(render(256, DebugExitStatus.fmt)).toBe("ExitStatus(unix_wait_status(256))");
	});

	it("is read by the macros of the system", () => {
		expect(exitStatusCode(768)).toBe(3);
		expect(exitStatusSignal(15)).toBe(15);
		expect(exitStatusStoppedSignal(HOST_OS === "darwin" ? 0x117f : 0x137f)).toBe(HOST_OS === "darwin" ? 17 : 19);
		expect(exitStatusCode(15)).toBeNull();
		expect(exitStatusSignal(768)).toBeNull();
	});
});

describe("a command run to its end", () => {
	it("gives its status and what it wrote to each pipe", () => {
		const output = commandOutput(shell("echo out; echo err >&2; exit 3"));
		if (!output.ok) throw new Error("the child did not run");
		expect(output.value.status).toBe(768);
		expect(decoded(output.value.stdout)).toBe("out\n");
		expect(decoded(output.value.stderr)).toBe("err\n");
		expect(output.value.stdout.length).toBe(4);
		expect(capacity(output.value.stdout)).toBe(36);
	});

	it("gives the status of one a signal ends", () => {
		const status = commandStatus(shell("kill -TERM $$"));
		expect(status).toEqual({ ok: true, value: 15 });
	});

	it("shows what is not UTF-8 as its bytes", () => {
		const output = commandOutput(shell("printf 'a\\377'"));
		if (!output.ok) throw new Error("the child did not run");
		expect(render(output.value, DebugOutput.fmt)).toBe(
			'Output { status: ExitStatus(unix_wait_status(0)), stdout: [97, 255], stderr: "" }',
		);
	});

	it("gives a stream it was told is null nothing", () => {
		const output = commandOutput(commandStdout(shell("echo hidden"), stdioNull()));
		expect(output.ok && output.value.stdout.length).toBe(0);
	});

	it("gives the child only the environment it was told of", () => {
		const script = 'printf "%s|%s" "${ONLY-unset}" "${HOME-unset}"';
		const cleared = commandOutput(commandEnv(commandEnvClear(shell(script)), text("ONLY"), text("1")));
		expect(cleared.ok && decoded(cleared.value.stdout)).toBe("1|unset");
		const removed = commandOutput(commandEnvRemove(shell(script), text("HOME")));
		expect(removed.ok && decoded(removed.value.stdout)).toBe("unset|unset");
	});

	it("searches the child's PATH once the command sets it", () => {
		const searched = commandStatus(commandEnv(shell("true"), text("PATH"), text("/nonexistent")));
		expect(!searched.ok && kind(searched.error)).toBe("NotFound");
		const defaulted = commandOutput(commandEnvRemove(shell("echo found"), text("PATH")));
		expect(defaulted.ok && decoded(defaulted.value.stdout)).toBe("found\n");
	});

	it("gives a piped standard input that is closed before it waits", () => {
		// Node's pipes are socket pairs, the only kind its `spawnSync` makes; Deno's are pipes.
		const script = 'cat; test ! -c /dev/stdin && echo pipe';
		const output = commandOutput(commandStdin(shell(script), stdioPiped()));
		expect(output.ok && decoded(output.value.stdout)).toBe("pipe\n");
		const status = commandStatus(commandStdin(shell("cat"), stdioPiped()));
		expect(status).toEqual({ ok: true, value: 0 });
	});

	it("starts in the directory it was told of", () => {
		const output = commandOutput(commandCurrentDir(shell("pwd"), text("/")));
		expect(output.ok && decoded(output.value.stdout)).toBe("/\n");
	});
});

describe("a command that cannot run", () => {
	it("fails with the error number of a program that is not there", () => {
		const missing = commandStatus(commandNew(text("/rydshift/no/such/program")));
		expect(!missing.ok && kind(missing.error)).toBe("NotFound");
		expect(!missing.ok && rawOsError(missing.error)).toBe(2);
	});

	it("searches past an entry that is no directory, and names a file it may not run", () => {
		const past = commandOutput(commandEnv(shell("echo searched"), text("PATH"), text("/etc/passwd:/bin:/usr/bin")));
		expect(past.ok && decoded(past.value.stdout)).toBe("searched\n");
		const refused = commandStatus(commandEnv(commandNew(text("passwd")), text("PATH"), text("/etc")));
		expect(!refused.ok && rawOsError(refused.error)).toBe(13);
	});

	it("refuses text that holds a NUL byte, and keeps a stand-in for it", () => {
		const command = commandNew([101, 0, 99]);
		expect(decoded(commandGetProgram(command))).toBe("<string-with-nul>");
		const refused = commandOutput(command);
		expect(!refused.ok && kind(refused.error)).toBe("InvalidInput");
	});
});

describe("a command's Debug", () => {
	it("is the line a shell would run", () => {
		const command = commandStdout(
			commandCurrentDir(
				commandEnvRemove(commandEnv(commandArg(commandNew(text("echo")), text("a b")), text("K"), text("v")), text("GONE")),
				text("/tmp"),
			),
			stdioPiped(),
		);
		expect(render(command, DebugCommand.fmt)).toBe('cd "/tmp" && env -u GONE K="v" "echo" "a b"');
	});
});
