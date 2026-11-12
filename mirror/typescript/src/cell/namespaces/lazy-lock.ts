// The `LazyLock` namespace, a `LazyCell` of any thread.
export {
	lazyNewLock as new,
	force,
	force as forceMut,
	forceMutRef,
	lazyGet as get,
	lazyGet as getMut,
	lazyGetMutRef as getMutRef,
	lazyIntoInner as intoInner,
	dropLazy as drop,
	DefaultLazyLock as Default,
	DebugLazy as Debug,
} from "../once.ts";
