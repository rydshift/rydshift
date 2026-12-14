// The `Process` namespace: exactly the functions and records generated code reaches through it.
export {
	run,
	runReporting,
	id,
	reportUnit,
	reportExitCode,
	reportResult,
	TerminationExitCode,
	TerminationNever,
	terminationResult,
	TerminationUnit,
} from "../process.ts";
export { endMainThread, endPanickedMainThread } from "../main-thread-end.ts";
export {
	commandArg,
	commandArgs,
	commandCurrentDir,
	commandEnv,
	commandEnvClear,
	commandEnvRemove,
	commandEnvs,
	commandGetCurrentDir,
	commandGetEnvClear,
	commandGetProgram,
	commandNew,
	commandStderr,
	commandStdin,
	commandStdout,
	dropCommand,
} from "../command.ts";
export { commandOutput, commandStatus } from "../spawn.ts";
export {
	dropStdio, stdioFromChildStream, stdioFromFile, stdioFromStderr, stdioFromStdout, stdioInherit, stdioNull, stdioPiped,
} from "../stdio.ts";
export { childId, childKill, childTryWait, childWait, childWaitWithOutput, commandSpawn, dropChild } from "../child.ts";
export { dropChildStream } from "../child-pipe.ts";
export {
	exitStatusCode,
	exitStatusContinued,
	exitStatusCoreDumped,
	exitStatusFromRaw,
	exitStatusIntoRaw,
	exitStatusSignal,
	exitStatusStoppedSignal,
	exitStatusSuccess,
} from "../exit-status.ts";
