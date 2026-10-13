import type { Debug, Display } from "../../lang/traits.ts";
import { writeStrFormatter } from "../../fmt/fmt.ts";

export type ParseIntErrorKind =
  | "Empty"
  | "InvalidDigit"
  | "PosOverflow"
  | "NegOverflow"
  | "Zero";

export class ParseIntError extends Error {
  readonly kind: ParseIntErrorKind;
  constructor(kind: ParseIntErrorKind) {
    const messages: Record<ParseIntErrorKind, string> = {
      Empty: "cannot parse integer from empty string",
      InvalidDigit: "invalid digit found in string",
      PosOverflow: "number too large to fit in target type",
      NegOverflow: "number too small to fit in target type",
      Zero: "number would be zero for non-zero type",
    };
    super(messages[kind]);
    this.kind = kind;
    this.name = "ParseIntError";
  }
}

export const DisplayParseIntError: Display<ParseIntError> = {
  fmt: (value, formatter) => writeStrFormatter(formatter, value.message),
};

export const DebugParseIntError: Debug<ParseIntError> = {
  fmt: (value, formatter) =>
    writeStrFormatter(formatter, `ParseIntError { kind: ${value.kind} }`),
};

export class TryFromIntError extends Error {
  constructor() {
    super("out of range integral type conversion attempted");
    this.name = "TryFromIntError";
  }
}

export const DisplayTryFromIntError: Display<TryFromIntError> = {
  fmt: (_value, formatter) =>
    writeStrFormatter(formatter, "out of range integral type conversion attempted"),
};

export const DebugTryFromIntError: Debug<TryFromIntError> = {
  fmt: (_value, formatter) => writeStrFormatter(formatter, "TryFromIntError(())"),
};
