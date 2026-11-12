import type { Debug, Display } from "../lang/traits.ts";
import { pad } from "../fmt/fmt.ts";
import { debugTuple, fieldDebugTuple, finishDebugTuple } from "../fmt/builders.ts";
import { DebugUnit } from "../lang/unit.ts";

/** `array::TryFromSliceError`: a slice whose length is not the array's. */
export class TryFromSliceError extends Error {
  constructor() {
    super("could not convert slice to array");
    this.name = "TryFromSliceError";
  }
}

export const DisplayTryFromSliceError: Display<TryFromSliceError> = {
  fmt: (_value, formatter) => pad(formatter, "could not convert slice to array"),
};

/** As its derive writes it: a tuple struct of a unit. */
export const DebugTryFromSliceError: Debug<TryFromSliceError> = {
  fmt: (_value, formatter) => finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "TryFromSliceError"), undefined, DebugUnit)),
};
