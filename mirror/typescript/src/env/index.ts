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
export type EnvArgsType<T> = ArgsObject<T>;
export * as EnvArgsOs from "./namespaces/env-args-os.ts";
export type EnvArgsOsType = ArgsOsObject;
export * as EnvVars from "./namespaces/env-vars.ts";
export type EnvVarsType<T> = VarsObject<T>;
export * as EnvVarsOs from "./namespaces/env-vars-os.ts";
export type EnvVarsOsType = VarsOsObject;
export * as SplitPaths from "./namespaces/split-paths.ts";
export type SplitPathsType = SplitPathsObject;
export * as VarError from "./namespaces/var-error.ts";
export type VarErrorType = VarErrorValue;
export * as JoinPathsError from "./namespaces/join-paths-error.ts";
export type JoinPathsErrorType = JoinPathsErrorObject;
