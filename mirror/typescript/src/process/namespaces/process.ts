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
