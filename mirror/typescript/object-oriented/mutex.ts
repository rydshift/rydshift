
export class Mutex<T> {
    private value: T;

    constructor(value: T) {
        this.value = value;
    }

    // Synchronous "lock" that never blocks because
    // nothing else can be running anyway.
    lock(): { unwrap: () => T } {
        return {
            unwrap: () => this.value
        };
    }
}

export class AsyncMutex {
    private queue: Array<(release: () => void) => void> = [];
    private locked = false;

    lock(): Promise<() => void> {
        return new Promise((resolve) => {
            const execute = () => {
                this.locked = true;
                resolve(() => {
                    this.locked = false;
                    const next = this.queue.shift();
                    if (next) next(execute);
                });
            };

            if (this.locked) {
                this.queue.push(execute);
            } else {
                execute();
            }
        });
    }
}

export class SharedMutex {
    private state: Int32Array;

    constructor(sab: SharedArrayBuffer) {
        this.state = new Int32Array(sab);
    }

    lock() {
        // 1. CompareExchange: If 0, set to 1.
        // If not 0, wait (block the thread) until notified.
        while (Atomics.compareExchange(this.state, 0, 0, 1) === 1) {
            Atomics.wait(this.state, 0, 1);
        }
    }

    unlock() {
        Atomics.store(this.state, 0, 0);
        Atomics.notify(this.state, 0, 1);
    }
}
