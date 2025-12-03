Rydshift fakes Rayon’s “many threads + work-stealing” with a **worker pool + task queue** in JS, “Rayon calls” are really “parallel worker jobs.”

I’ll break it into:

1. The mental model
2. What the compiler would actually do
3. A concrete Rayon → TypeScript worker-pool example
4. Limitations / gotchas

---

## 1. Mental model

Rayon gives you:

* `par_iter`, `into_par_iter`
* combinators like `map`, `for_each`, `filter`, `reduce`, `sum`, etc.
* a global thread pool with work-stealing

In JS, you can approximate this with:

* A **fixed pool of Web Workers**
* A **job queue** in the main thread
* Each parallel operation (`par_iter().map(...)`, `par_iter().sum()`) becomes:

  1. Split work into chunks
  2. Post chunk + closure body to workers
  3. Wait for all responses (Promises)
  4. Recombine in main thread

Your transpiler’s job:
**Recognize Rayon patterns in the Rust AST and lower them into calls to a JS/TS worker-pool runtime.**

---

## 2. What the compiler does, conceptually

Take something like:

```rust
use rayon::prelude::*;

fn sum_squares(nums: &[i32]) -> i64 {
    nums.par_iter()
        .map(|&x| (x as i64) * (x as i64))
        .sum()
}
```

The compiler:

1. **Detects Rayon usage**

   * `use rayon::prelude::*;`
   * `.par_iter()` (or `.into_par_iter()`) + chain of “known” combinators.

2. **Builds a small “parallel pipeline IR”**
   For example, “on slice `nums`:

   * operation: `map` with closure `|x| x*x`
   * then `sum` reduction.”

3. **Generates JS/TS that calls into a runtime worker pool**
   It might emit something like:

   ```ts
   import { parallelMapReduce } from "./rayon_runtime";

   function sum_squares(nums: number[]): Promise<number> {
     return parallelMapReduce(
       nums,
       (x: number) => x * x,
       (a: number, b: number) => a + b,
       0
     );
   }
   ```

4. **The runtime** (`rayon_runtime.ts`) uses a pool of Workers and coordinates chunks.

So from the user’s POV, they wrote Rayon code; from the JS side, it is just a worker-backed `parallelMapReduce`.

---

## 3. Concrete example: Rayon → TypeScript worker pool

### 3.1 Rust with Rayon (what you want to support)

```rust
use rayon::prelude::*;

pub fn sum_squares(nums: &[i32]) -> i64 {
    nums.par_iter()
        .map(|&x| (x as i64) * (x as i64))
        .sum()
}
```

Assumptions for the “nice path”:

* The closure is **pure** and only captures `Copy` values (no shared mutation).
* `sum()` is a simple associative reduction.

Your compiler detects this and emits something like:

### 3.2 TypeScript runtime API (what you target)

**`rayon_runtime.ts`** – your transpiler always imports this

```ts
// A simple worker pool for CPU-bound tasks over arrays.

type JobMessage<T, R> = {
  jobId: number;
  chunk: T[];
};

type ResultMessage<R> = {
  jobId: number;
  partial: R;
};

export class WorkerPool {
  private workers: Worker[] = [];
  private nextJobId = 1;

  constructor(workerCount: number, workerUrl: URL) {
    for (let i = 0; i < workerCount; i++) {
      const w = new Worker(workerUrl, { type: "module" });
      this.workers.push(w);
    }
  }

  parallelMapReduce<T, R>(
    data: T[],
    mapCode: string,          // stringified function body
    reduceCode: string,       // stringified reduce function
    init: R
  ): Promise<R> {
    const jobId = this.nextJobId++;
    const chunks = this.splitIntoChunks(data, this.workers.length);

    const results: Promise<R>[] = [];

    // Create real functions from code strings
    const mapFn = new Function("x", mapCode) as (x: T) => R;
    const reduceFn = new Function("a", "b", reduceCode) as (a: R, b: R) => R;

    for (let i = 0; i < this.workers.length; i++) {
      const worker = this.workers[i];
      const chunk = chunks[i] ?? [];

      const promise = new Promise<R>((resolve) => {
        const handler = (event: MessageEvent<ResultMessage<R>>) => {
          if (event.data.jobId === jobId) {
            worker.removeEventListener("message", handler);
            resolve(event.data.partial);
          }
        };
        worker.addEventListener("message", handler);

        worker.postMessage({
          jobId,
          chunk,
          mapCode,
          reduceCode,
          init
        } as any);
      });

      results.push(promise);
    }

    return Promise.all(results).then((partials) =>
      partials.reduce((acc, p) => reduceFn(acc, p), init)
    );
  }

  private splitIntoChunks<T>(data: T[], n: number): T[][] {
    const len = data.length;
    const size = Math.ceil(len / n) || 1;
    const chunks: T[][] = [];
    for (let i = 0; i < len; i += size) {
      chunks.push(data.slice(i, i + size));
    }
    while (chunks.length < n) chunks.push([]);
    return chunks;
  }
}
```

### 3.3 The worker implementation

**`rayon_worker.ts`** – the code that runs inside each Worker

```ts
type WorkerRequest<T, R> = {
  jobId: number;
  chunk: T[];
  mapCode: string;
  reduceCode: string;
  init: R;
};

type WorkerResponse<R> = {
  jobId: number;
  partial: R;
};

self.onmessage = (event: MessageEvent<WorkerRequest<any, any>>) => {
  const { jobId, chunk, mapCode, reduceCode, init } = event.data;

  const mapFn = new Function("x", mapCode) as (x: any) => any;
  const reduceFn = new Function("a", "b", reduceCode) as (a: any, b: any) => any;

  let acc = init;
  for (const item of chunk) {
    const mapped = mapFn(item);
    acc = reduceFn(acc, mapped);
  }

  const msg: WorkerResponse<any> = { jobId, partial: acc };
  (self as DedicatedWorkerGlobalScope).postMessage(msg);
};
```

> Note: in a real system you’d avoid `new Function` & stringified code for safety and instead compile closures into named functions that both main + worker import. But for illustration, this shows the idea.

### 3.4 JS/TS emitted for our specific Rayon call

Your compiler might emit something like:

**`sum_squares.ts`**:

```ts
import { WorkerPool } from "./rayon_runtime";

const pool = new WorkerPool(
  navigator.hardwareConcurrency || 4,
  new URL("./rayon_worker.ts", import.meta.url)
);

// Compiled from `|&x| (x as i64) * (x as i64)`
const MAP_CODE = "return x * x;";

// Compiled from `.sum()` (with i64 -> number)
const REDUCE_CODE = "return a + b;";

export function sum_squares(nums: number[]): Promise<number> {
  return pool.parallelMapReduce<number, number>(nums, MAP_CODE, REDUCE_CODE, 0);
}
```

So:

* `par_iter().map(|x| x*x).sum()`
  → one `parallelMapReduce` call with a **map** and a **sum**.

Your compiler “desugars” the nice Rayon chain into that one runtime call.

---

## 4. Limitations / gotchas

If you go this route, you’ll almost certainly want to:

1. **Restrict what “Rayon” means in your Rust subset**

   * No cross-thread shared mutation.
   * Closures must be “serializable” or refer only to pure functions you know how to import on the JS side.

2. **Support only a subset of Rayon’s API**

   * Focus on:

     * `par_iter().map().collect()`
     * `par_iter().map().sum()/product()/reduce()`
     * `par_iter().for_each()`
   * Maybe later: `join`, `scope`, nested parallelism.

3. **Accept different performance characteristics**

   * Real Rayon = work-stealing on native threads.
   * Your runtime = chunked jobs on Workers; overhead is higher, but behavior is similar enough.

4. **Decide between:**

   * **“Stringified closures”** like the example (easier for explanation but less safe), or
   * **“Named functions”**: compile closures into top-level functions with known names, and have both main and worker import them (better design).

---
