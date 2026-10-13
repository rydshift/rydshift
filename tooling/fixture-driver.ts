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

const [modulePath, exportName, ...extraArguments] = Deno.args;
if (modulePath === undefined || exportName === undefined || extraArguments.length !== 0) {
  await writeError("usage: fixture-driver.ts <module.ts> <exportName>\n");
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
  await fixtureExport();
} catch (error: unknown) {
  if (isRecord(error) && error.name === "RustPanic" && typeof error.message === "string") {
    await writeError(`panicked: ${error.message}\n`);
    Deno.exit(101);
  }
  if (isRecord(error) && typeof error.stack === "string") {
    await writeError(`${error.stack}\n`);
  } else {
    await writeError(`${String(error)}\n`);
  }
  Deno.exit(1);
}
