// The `Descriptor` namespace: the records of what holds a descriptor, of its number and of the
// process's standard streams.
export {
	HeldAsFd, HeldAsRawFd, HeldFromRawFd, HeldIntoRawFd, HeldIsTerminal, NumberAsRawFd, NumberFromRawFd, NumberIntoRawFd,
	StderrAsFd, StderrAsRawFd, StderrIsTerminal, StdinAsFd, StdinAsRawFd, StdinIsTerminal, StdoutAsFd, StdoutAsRawFd, StdoutIsTerminal,
} from "../descriptors.ts";
