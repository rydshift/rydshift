import type { JoinPathsError as JoinPathsErrorObject, VarError as VarErrorValue } from "./env.ts";
import type {
	Args as ArgsObject,
	ArgsOs as ArgsOsObject,
	SplitPaths as SplitPathsObject,
	Vars as VarsObject,
	VarsOs as VarsOsObject,
} from "./iterators.ts";
export * as Env from "./namespaces/env.ts";
export * as EnvArgs from "./namespaces/env-args.ts";
export type EnvArgs<T> = ArgsObject<T>;
export * as EnvArgsOs from "./namespaces/env-args-os.ts";
export type EnvArgsOs = ArgsOsObject;
export * as EnvVars from "./namespaces/env-vars.ts";
export type EnvVars<T> = VarsObject<T>;
export * as EnvVarsOs from "./namespaces/env-vars-os.ts";
export type EnvVarsOs = VarsOsObject;
export * as SplitPaths from "./namespaces/split-paths.ts";
export type SplitPaths = SplitPathsObject;
export * as VarError from "./namespaces/var-error.ts";
export type VarError = VarErrorValue;
export * as JoinPathsError from "./namespaces/join-paths-error.ts";
export type JoinPathsError = JoinPathsErrorObject;
