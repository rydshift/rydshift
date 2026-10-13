import type { Rc as RcObject, Weak as WeakObject } from "./rc.ts";

export * as Rc from "./namespaces/rc.ts";
export type Rc<T> = RcObject<T>;
export * as Weak from "./namespaces/weak.ts";
export type Weak<T> = WeakObject<T>;
