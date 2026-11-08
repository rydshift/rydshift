import { Future, Process } from "@rydshift/mirror";

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

async function writeError(message: string): Promise<void> {
  const bytes = new TextEncoder().encode(message);
  let written = 0;
  while (written < bytes.length) {
    written += await Deno.stderr.write(bytes.subarray(written));
  }
}

const [modulePath, exportName, panicFile, ...extraArguments] = Deno.args;
if (modulePath === undefined || exportName === undefined || extraArguments.length !== 0) {
  await writeError("usage: driver.ts <module.ts> <exportName> [<panicFile>]\n");
  Deno.exit(2);
}

try {
  const absoluteModulePath = await Deno.realPath(modulePath);
  const loadedModule: unknown = await import(absoluteModulePath);
  if (!isRecord(loadedModule)) {
    throw new Error(`fixture module ${modulePath} did not load as an object`);
  }
  const fixtureExport = loadedModule[exportName];
  if (typeof fixtureExport !== "function") {
    throw new Error(`fixture module ${modulePath} has no callable export ${exportName}`);
  }
  // An async entry gives back its future, which runs to its end as a program blocking on it: one
  // a promise wraps is taken back from it and polled until it is ready, as Rust's executor polls.
  const made: unknown = fixtureExport();
  Future.drive(Future.promisedFuture(made) ?? (await made));
  // The main thread ends with the entry, dropping its `thread_local!` values, as a process
  // ends once `main` returns.
  Process.endMainThread();
} catch (error: unknown) {
  if (isRecord(error) && error.name === "RustPanic" && typeof error.message === "string") {
    Process.endPanickedMainThread(error);
    // The message goes to its own file when one is named, so it is read exactly and never
    // mistaken for the program's own stderr.
    if (panicFile === undefined) {
      await writeError(`panicked: ${error.message}\n`);
    } else {
      // Where the panic began, as the fixture probe writes it, then its message.
      const location = error.location;
      const at = isRecord(location) && typeof location.file === "string"
        ? `${location.file}:${String(location.line)}:${String(location.column)}\n`
        : "";
      await Deno.writeTextFile(panicFile, `${at}${error.message}`);
    }
    Deno.exit(101);
  }
  if (isRecord(error) && typeof error.stack === "string") {
    await writeError(`${error.stack}\n`);
  } else {
    await writeError(`${String(error)}\n`);
  }
  Deno.exit(1);
}
