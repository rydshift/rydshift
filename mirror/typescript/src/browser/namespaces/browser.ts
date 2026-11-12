// The `Browser` namespace: what generated code calls to stand between Rust and the platform.
export { describe } from "../boundary.ts";
export { callback, revoke } from "../callback.ts";
export { fromBigint, fromBytes, fromChar, fromEnumeration, fromRecord, fromSequence, isBuffer, isSequence, mapped, optional, toBigint, toBytes, toEnumeration, toNumber, toRecord, toSequence } from "../convert.ts";
export { detectGlobal, detectMember, detectStatic, gated } from "../detect.ts";
export { detectArguments } from "../probe.ts";
export { attempt, isDomException, isInstance, unmatched } from "../exceptions.ts";
export { spawnLocal } from "../executor.ts";
export { optionalPromise, pollPromise, promise, promiseResult } from "../promise.ts";
export { chosenWorkerEntry, instanceKey, messagePort, postMessage, receiveMessage, serveWorker, spawnWorker, terminateWorker, workerEntry } from "../worker.ts";
