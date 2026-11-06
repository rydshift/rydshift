import { debugTuple, fieldDebugTuple, finishDebugTuple } from "../fmt/builders.ts";
import type { Clone, Debug, Default, PartialEq } from "../lang/traits.ts";
import { Debug as DebugU8 } from "../num/integer/namespaces/u8.ts";

/** `process::ExitCode`, held as the status it ends the process with. */
export type ExitCode = number;

export const PartialEqExitCode: PartialEq<ExitCode> = { eq: (left, right) => left === right };

export const CloneExitCode: Clone<ExitCode> = { clone: (value) => value };

/** `ExitCode::default()`, which is `ExitCode::SUCCESS`. */
export const DefaultExitCode: Default<ExitCode> = { default: () => 0 };

/** `Debug` of the status a platform holds in its `ExitCode`, in the struct it holds it as. */
function heldStatus(platformName: string): Debug<ExitCode> {
  return { fmt: (value, formatter) => finishDebugTuple(fieldDebugTuple(debugTuple(formatter, platformName), value, DebugU8)) };
}

function debugIn(platformName: string): Debug<ExitCode> {
  const held = heldStatus(platformName);
  return { fmt: (value, formatter) => finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "ExitCode"), value, held)) };
}

/** `Debug` of an `ExitCode` compiled for a Unix target, which holds a Unix exit status. */
export const DebugUnixExitCode: Debug<ExitCode> = debugIn("unix_exit_status");

/** `Debug` of an `ExitCode` compiled for any other target, which holds its own `ExitCode`. */
export const DebugExitCode: Debug<ExitCode> = debugIn("ExitCode");
