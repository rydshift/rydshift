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
	commandArg0,
	commandArgs,
	commandCurrentDir,
	commandEnv,
	commandEnvClear,
	commandEnvRemove,
	commandEnvs,
	commandGetCurrentDir,
	commandGetEnvClear,
	commandGetProgram,
	commandGid,
	commandNew,
	commandSetsid,
	commandStderr,
	commandStdin,
	commandStdout,
	commandUid,
	dropCommand,
} from "../command.ts";
export { commandGetArgs, commandGetEnvs } from "../command-iterators.ts";
export { commandExec, commandOutput, commandStatus } from "../spawn.ts";
export {
	dropStdio, stdioFromFile, stdioFromStderr, stdioFromStdout, stdioInherit, stdioNull, stdioPiped,
} from "../stdio.ts";
export {
	childId, childKill, childKillProcessGroup, childSendProcessGroupSignal, childSendSignal, childTryWait, childWait, childWaitWithOutput, commandSpawn, dropChild,
} from "../child.ts";
export {
	descriptorBorrowRaw, descriptorFromNumber, descriptorTryClone, dropDescriptor, pipe,
} from "../../fs/descriptors.ts";
export { fchown } from "../../fs/functions.ts";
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
