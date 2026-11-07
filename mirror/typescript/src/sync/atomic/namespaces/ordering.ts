export {
	Relaxed, Release, Acquire, AcqRel, SeqCst,
	DebugOrdering as Debug, CloneOrdering as Clone, CloneOrdering as Copy,
	PartialEqOrdering as PartialEq, HashOrdering as Hash,
} from "../ordering.ts";
export { fence, compilerFence } from "../atomic.ts";
