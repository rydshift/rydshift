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
} from "../command.ts";
export { commandOutput, commandStatus } from "../spawn.ts";
export { stdioInherit, stdioNull, stdioPiped } from "../stdio.ts";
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
