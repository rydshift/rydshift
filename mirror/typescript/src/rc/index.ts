import type { Rc as RcObject, Weak as WeakObject } from "./rc.ts";
import type { Dyn } from "../lang/dyn.ts";

export * as Rc from "./namespaces/rc.ts";
export type RcType<T> = RcObject<T>;
export type RcValue<T> = T extends Dyn<infer Vtable> ? Dyn<Vtable, RcObject<unknown>>
  : RcObject<T>;
export * as Weak from "./namespaces/weak.ts";
export type WeakType<T> = WeakObject<T>;
