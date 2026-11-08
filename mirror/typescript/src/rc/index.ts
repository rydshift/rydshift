import type { Rc as RcObject, Weak as WeakObject } from "./rc.ts";
import type { Dyn } from "../lang/index.ts";

export * as Rc from "./namespaces/rc.ts";
export type Rc<T> = RcObject<T>;
export type RcValue<T> = T extends Dyn<infer Vtable> ? Dyn<Vtable, Rc<unknown>>
  : Rc<T>;
export * as Weak from "./namespaces/weak.ts";
export type Weak<T> = WeakObject<T>;
