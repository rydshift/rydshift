export interface Cents {
    0: bigint;
}
export namespace Cents {
    export function add(self: Cents, rhs: any): any {
        return undefined;
    }
}
export interface Tagged {
    0: any;
    0: string;
}
export interface Matrix {
    0: any[][];
}
export namespace Matrix {
    export function zeros(): any {
        return undefined;
    }
    export function at(self: Matrix, r: number, c: number): any {
        return undefined.get(r).andThen(()=>row.get(c));
    }
}
export namespace Matrix {
    export function index(self: Matrix, idx: [number, number]): any {
        return undefined[idx.][idx.];
    }
}
export namespace Matrix {
    export function index_mut(self: Matrix, idx: [number, number]): any {
        return undefined[idx.][idx.];
    }
}
export interface User {
    id: any;
    name: string;
    age: number;
    balance: Cents;
    tags: any;
    prefs: any;
}
export interface Point {
    0: number;
    0: number;
}
export interface Unit {
}
export namespace User {
    export function summary(self: User): string {
        return undefined;
    }
}
export type Status = "Active" | "Inactive";
export type Message = any;
export type AppError = any;
export namespace AppError {
    export function fmt(self: AppError, f: any): any {
        return (()=>{
            const __match = self;
            return undefined;
        })();
    }
}
export interface RefHolder {
    s: string;
}
export function longest(x: string, y: string): string {
    return x.length >= y.length ? x : y;
}
export function accumulate(values: any): number {
    return values.length;
}
export function addGeneric(a: any, b: any): any {
    return undefined;
}
export function histogram(words: any): any {
    let map = undefined;
    (()=>{
        for (const w of words){
            _ += 1;
        }
    })();
    return map;
}
export function transformNumbers(nums: any): any {
    return nums.enumerate().filter(()=>i % 2 === 0).map(()=>undefined * 2).slice(0, 10);
}
export interface Boxed {
    0: any;
}
export namespace Boxed {
    export function deref(self: Boxed): any {
        return undefined;
    }
}
export function sharedUsers(u: User): [any, any] {
    return [
        undefined,
        undefined
    ];
}
export function handleMessage(msg: Message): string {
    return (()=>{
        const __match = msg;
        return "quit";
    })();
}
export function parsePositive(s: string): any {
    const _ = undefined;
    undefined === 0 ? undefined : undefined;
    return undefined;
}
export function firstEven(nums: any): any {
    return nums.cloned().find(()=>n % 2 === 0);
}
export function tri(n: number): number {
    return n * n + 1 / 2;
}
export interface Id {
    raw: bigint;
    marker: any;
}
export namespace Id {
    export function make(raw: bigint): any {
        return {
            raw: raw,
            marker: undefined
        };
    }
    export function raw(self: Id): bigint {
        return self.raw;
    }
}
export function collectionsLab(): [any, any, any] {
    let dq = undefined;
    dq.pushFront(0);
    dq.pushBack(4);
    let set = undefined;
    (()=>{
        for (const s of [
            "a",
            "b",
            "c",
            "a"
        ]){
            set.insert(s);
        }
    })();
    let map = undefined;
    (()=>{
        for (const [k, v] of [
            [
                "x",
                1
            ],
            [
                "y",
                2
            ],
            [
                "z",
                3
            ]
        ]){
            map.insert(k, v);
        }
    })();
    return [
        dq,
        set,
        map
    ];
}
export function matrixDemo(): number {
    const _ = undefined;
    undefined[[
        1,
        2
    ]] += 10;
    const _ = undefined..flat().copied().sum();
    return undefined;
}
export function lookupUser(map: any, id: any): any {
    return map.get(id).okOr(undefined);
}
export function main(): void {
    const _ = undefined;
    const _ = 9007199254740992;
    const _ = 1000000000000000000000000000000;
    const _ = undefined;
    const _ = undefined;
    const _ = undefined;
    const u = {
        id: 7,
        name: "Jakob",
        age: 25,
        balance: undefined,
        tags: undefined,
        prefs: undefined
    };
    const p = undefined;
    const unit = undefined;
    const [x, y] = p;
    const s1 = undefined;
    const s2 = undefined;
    const longer = longest(s1, s2);
    const holder = {
        s: longer
    };
    const maybe = firstEven([
        1,
        3,
        5,
        8,
        9
    ]);
    (()=>{
        const __match = parsePositive("13");
        return undefined;
    })();
    const _ = undefined;
    const tx = transformNumbers(undefined);
    const words = undefined;
    const hist = histogram(words);
    (()=>{
        for (const [i, [k, v]] of hist.enumerate()){}
    })();
    const [rcu, arcu] = sharedUsers(structuredClone(u));
    const boxed = undefined;
    const [dq, set, map] = collectionsLab();
    const sum = matrixDemo();
    (()=>{
        for (const msg of [
            undefined,
            undefined,
            undefined,
            undefined,
            undefined,
            undefined,
            undefined
        ]){}
    })();
    const users = undefined;
    const tid = undefined;
    return sum < 0 ? undefined : undefined;
}
