// `process::Stdio`: what a stream of a child is. One the program makes of nothing it holds is the
// name the host's `spawnSync` takes it by; one it makes of a file, of a child's pipe or of its own
// standard streams is an object that holds it.

import { debugStruct, finishNonExhaustiveDebugStruct } from "../fmt/builders.ts";
import { dropFile, type File } from "../fs/file.ts";
import type { Debug } from "../lang/traits.ts";
import type { ChildPipe } from "./child-pipe.ts";

/** `Stdio::inherit()`, `Stdio::piped()` and `Stdio::null()`. */
export type PlainStdio = "inherit" | "pipe" | "ignore";

/** A stream of something the program holds: what it was made of owns a descriptor, but for a
 * standard stream of the process, which nothing closes. */
export type HeldStdio =
	| { readonly kind: "file"; readonly file: File }
	| { readonly kind: "pipe"; readonly pipe: ChildPipe }
	| { readonly kind: "standard"; readonly fd: number };

export type Stdio = PlainStdio | HeldStdio;

export function stdioInherit(): Stdio {
	return "inherit";
}

export function stdioPiped(): Stdio {
	return "pipe";
}

export function stdioNull(): Stdio {
	return "ignore";
}

export const stdioFromFile = (file: File): Stdio => ({ kind: "file", file });
export const stdioFromChildStream = (pipe: ChildPipe): Stdio => ({ kind: "pipe", pipe });
export const stdioFromStdout = (_stdout: unknown): Stdio => ({ kind: "standard", fd: 1 });
export const stdioFromStderr = (_stderr: unknown): Stdio => ({ kind: "standard", fd: 2 });

/** The drop of a stream: what it was made of closes. */
export function dropStdio(stdio: Stdio): undefined {
	if (typeof stdio === "string" || stdio.kind === "standard") return undefined;
	return stdio.kind === "file" ? dropFile(stdio.file) : stdio.pipe.close();
}

/** `Stdio { .. }`, which says nothing of the stream. */
export const DebugStdio: Debug<Stdio> = {
	fmt: (_stdio, formatter) => finishNonExhaustiveDebugStruct(debugStruct(formatter, "Stdio")),
};
