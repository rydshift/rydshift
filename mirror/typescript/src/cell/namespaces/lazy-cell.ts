// The `LazyCell` namespace: the functions and records generated code reaches through it.
export {
	lazyNewCell as new,
	force,
	force as forceMut,
	forceMutRef,
	lazyGet as get,
	lazyGet as getMut,
	lazyGetMutRef as getMutRef,
	lazyIntoInner as intoInner,
	dropLazy as drop,
	DefaultLazyCell as Default,
	DebugLazy as Debug,
} from "../once.ts";
