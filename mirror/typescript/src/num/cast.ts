import type { CastSourceKind, IntegerNamespace } from "./integer/types.ts";

export function to<T extends number | bigint>(
    destination: IntegerNamespace<T>,
    value: number | bigint | string | boolean,
    fromKind: CastSourceKind,
  ): T {
    return destination.cast(value, fromKind);
  }
