type MatchHandlers<T extends string | number | symbol, R> = {
  [K in T]?: (value: T) => R;
} & {
  _?: (value: T) => R; // The "Default" or "Catch-all" handler
};

export const match = <T extends string | number | symbol, R>(
  arg: T,
  handlers: MatchHandlers<T, R>
): R => {
  // 1. Try to find the specific handler for the argument
  const specificHandler = handlers[arg];

  if (specificHandler) {
    return specificHandler(arg);
  }

  // 2. Fallback to the default handler ('_') if provided
  const defaultHandler = handlers['_'];

  if (defaultHandler) {
    return defaultHandler(arg);
  }

  // 3. If no match and no default, throw an error (Exhaustiveness check)
  throw new Error(`No handler found for match value: ${String(arg)}`);
};
