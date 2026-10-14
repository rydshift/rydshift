import type { Clone, Default, PartialEq } from "../lang/traits.ts";

/** `process::ExitCode`, held as the status it ends the process with. */
export type ExitCode = number;

export const PartialEqExitCode: PartialEq<ExitCode> = { eq: (left, right) => left === right };

export const CloneExitCode: Clone<ExitCode> = { clone: (value) => value };

/** `ExitCode::default()`, which is `ExitCode::SUCCESS`. */
export const DefaultExitCode: Default<ExitCode> = { default: () => 0 };
