interface Container {
    readonly Item?: unknown;
    get(i: number): this["Item"] | null;
}

class Vec<T> {
    readonly Item!: T;
    private inner: T[] = [];
    get(i: number): T | null { return this.inner[i] ?? null; }
}

function first<C extends Container>(c: C): C["Item"] | null {
    return c.get(0);
}

declare const users: Vec<{name: string}>;
const u = first(users);

// Test: can we access .name?
if (u) console.log(u.name);
