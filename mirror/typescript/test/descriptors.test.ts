import { describe, expect, it } from "vitest";
import { render } from "../src/fmt/text.ts";
import {
	DebugBorrowedFd,
	DebugOwnedFd,
	DebugPipeWriter,
	descriptorBorrowRaw,
	descriptorFromNumber,
	descriptorNumber,
	descriptorTryClone,
	dropDescriptor,
	NumberFromRawFd,
	StdoutAsRawFd,
} from "../src/fs/descriptors.ts";
import { fileOpen } from "../src/fs/file.ts";
import { at } from "../src/lang/location.ts";
import { RustPanic } from "../src/lang/panic.ts";
import { ofText } from "../src/path/os-str.ts";
import { DebugCommand } from "../src/process/command-debug.ts";
import { commandGetArgs, commandGetEnvs, DebugCommandArgs, DebugCommandEnvs } from "../src/process/command-iterators.ts";
import { commandArg, commandArg0, commandEnv, commandEnvRemove, commandNew, commandSetsid } from "../src/process/command.ts";
import { commandOutput } from "../src/process/spawn.ts";

const text = (value: string) => ofText(value);
const decoded = (bytes: readonly number[]) => new TextDecoder().decode(Uint8Array.from(bytes));
const site = at("runtime-test.rs", 3, 9);

function shell(script: string) {
	return commandArg(commandArg(commandNew(text("sh")), text("-c")), text(script));
}

function panicMessage(run: () => unknown): string {
	try {
		run();
	} catch (error) {
		if (error instanceof RustPanic) return error.message;
		throw error;
	}
	return "no panic";
}

describe("a descriptor", () => {
	it("is known by a number of its own, which makes the same descriptor again", () => {
		const opened = fileOpen(text("/dev/null"));
		if (!opened.ok) throw new Error("/dev/null did not open");
		const number = descriptorNumber(opened.value);
		expect(number).toBeGreaterThan(2);
		expect(descriptorNumber(descriptorFromNumber(number, site))).toBe(number);
		expect(descriptorNumber(descriptorBorrowRaw(number, site))).toBe(number);
		const cloned = descriptorTryClone(opened.value);
		if (!cloned.ok) throw new Error("the clone failed");
		expect(descriptorNumber(cloned.value)).not.toBe(number);
		expect(render(opened.value, DebugOwnedFd.fmt)).toBe(`OwnedFd { fd: ${number} }`);
		expect(render(opened.value, DebugBorrowedFd.fmt)).toBe(`BorrowedFd { fd: ${number} }`);
		expect(render(opened.value, DebugPipeWriter.fmt)).toBe(`PipeWriter(FileDesc(OwnedFd { fd: ${number} }))`);
		dropDescriptor(cloned.value);
		dropDescriptor(opened.value);
	});

	it("refuses -1 where it is made of a number", () => {
		expect(panicMessage(() => descriptorFromNumber(-1, site))).toBe("fd != -1");
		expect(panicMessage(() => descriptorBorrowRaw(-1, site))).toBe("fd != -1");
		expect(NumberFromRawFd.fromRawFd(-1, site)).toBe(-1);
		expect(StdoutAsRawFd.asRawFd(undefined)).toBe(1);
	});
});

describe("a command's extensions", () => {
	it("reads back its arguments and environment as Rust shows them", () => {
		const command = commandEnvRemove(commandEnv(commandArg0(shell("true"), text("renamed")), text("B"), text("2")), text("A"));
		expect(render(commandGetArgs(command), DebugCommandArgs.fmt)).toBe('CommandArgs { inner: ["-c", "true"] }');
		expect(render(commandGetEnvs(command), DebugCommandEnvs.fmt)).toBe('CommandEnvs { iter: [("A", None), ("B", Some("2"))] }');
		expect(render(command, DebugCommand.fmt)).toBe('env -u A B="2" ["sh"] "renamed" "-c" "true"');
	});

	it("names the program by `arg0` and starts it in a session of its own", () => {
		const named = commandOutput(commandArg0(shell("echo $0"), text("renamed")));
		expect(named.ok && decoded(named.value.stdout)).toBe("renamed\n");
		const script = "kill -0 -$$ 2>/dev/null && echo leader || echo member";
		const session = commandOutput(commandSetsid(shell(script), true));
		expect(session.ok && decoded(session.value.stdout)).toBe("leader\n");
		const member = commandOutput(shell(script));
		expect(member.ok && decoded(member.value.stdout)).toBe("member\n");
	});
});
