// What generated code names of the platform it runs on. The parity suite type-checks against
// the language's own library alone, so that nothing generated leans on the globals of a
// browser or a runtime by accident: the module that loads an island names `URL`, and a spawned
// worker `Worker`, written as a bundler finds a worker's module by.

declare class URL {
  constructor(url: string, base?: string | URL);
  readonly href: string;
}

interface ImportMeta {
  readonly url: string;
}

declare class Worker {
  constructor(url: URL, options: { readonly type: "module" });
}
