export declare enum Ordering {
    Less = -1,
    Equal = 0,
    Greater = 1
}
export interface Add<T> {
    add(self: T, other: T): T;
}
export interface Sub<T> {
    sub(self: T, other: T): T;
}
export interface Mul<T> {
    mul(self: T, other: T): T;
}
export interface Div<T> {
    div(self: T, other: T): T;
}
export interface Rem<T> {
    rem(self: T, other: T): T;
}
export interface Neg<T> {
    neg(self: T): T;
}
export interface Not<T> {
    not(self: T): T;
}
export interface BitAnd<T> {
    bitAnd(self: T, other: T): T;
}
export interface BitOr<T> {
    bitOr(self: T, other: T): T;
}
export interface BitXor<T> {
    bitXor(self: T, other: T): T;
}
export interface Shl<T> {
    shl(self: T, other: T): T;
}
export interface Shr<T> {
    shr(self: T, other: T): T;
}
export interface Clone<T> {
    clone(self: T): T;
}
export interface Debug<T> {
    debug(self: T): string;
}
export interface Display<T> {
    display(self: T): string;
}
export interface PartialEq<T> {
    eq(self: T, other: T): boolean;
    ne(self: T, other: T): boolean;
}
export interface Eq<T> extends PartialEq<T> {
}
export interface PartialOrd<T> extends PartialEq<T> {
    partialCmp(self: T, other: T): Option<Ordering>;
    lt(self: T, other: T): boolean;
    le(self: T, other: T): boolean;
    gt(self: T, other: T): boolean;
    ge(self: T, other: T): boolean;
}
export interface Ord<T> extends Eq<T>, PartialOrd<T> {
    cmp(self: T, other: T): Ordering;
    max(self: T, other: T): T;
    min(self: T, other: T): T;
    clamp(self: T, min: T, max: T): T;
}
export interface Hasher {
    finish(): bigint;
    write(bytes: Uint8Array): void;
}
export interface Hash<T> {
    hash(self: T, state: Hasher): void;
}
export declare class Vec<T> {
    [index: number]: T;
    /** Associated type for Container trait */
    readonly Item: T;
    private inner;
    constructor(elements?: T[]);
    static new<T>(): Vec<T>;
    static from<T>(elements: T[]): Vec<T>;
    static range(start: number, end: number, inclusive?: boolean): Vec<number>;
    static rangeBigInt(start: number | bigint, end: number | bigint, inclusive?: boolean): Vec<bigint>;
    push(value: T): void;
    pop(): T | undefined;
    get(index: number): T | undefined;
    len(): number;
    isEmpty(): boolean;
    clear(): void;
    insert(index: number, element: T): void;
    remove(index: number): T;
    asSlice(): Slice<T>;
    first(): T | undefined;
    last(): T | undefined;
    contains(value: T): boolean;
    toVec(): Vec<T>;
    find(predicate: (value: T, index: number, array: T[]) => boolean): T | undefined;
    map<U>(callbackfn: (value: T, index: number, array: T[]) => U): U[];
    filter(predicate: (value: T, index: number, array: T[]) => boolean): T[];
    forEach(callbackfn: (value: T, index: number, array: T[]) => void): void;
    some(predicate: (value: T, index: number, array: T[]) => boolean): boolean;
    every(predicate: (value: T, index: number, array: T[]) => boolean): boolean;
    reduce<U>(callbackfn: (previousValue: U, currentValue: T, currentIndex: number, array: T[]) => U, initialValue: U): U;
    slice(start?: number, end?: number): T[];
    concat(...items: (T | T[])[]): T[];
    flat<D extends number = 1>(depth?: D): T extends Vec<infer U> ? Vec<U> : T extends readonly (infer U)[] ? Vec<U> : Vec<T>;
    join(separator?: string): string;
    reverse(): T[];
    sort(compareFn?: (a: T, b: T) => number): T[];
    [Symbol.iterator](): Iterator<T>;
}
/**
 * Immutable slice - borrowed view into contiguous memory.
 * Maps to Rust's `&[T]` type.
 */
export declare class Slice<T> {
    /** Associated type for Container trait */
    readonly Item: T;
    private readonly inner;
    constructor(elements: readonly T[]);
    static from<T>(elements: readonly T[]): Slice<T>;
    get(index: number): T | undefined;
    len(): number;
    isEmpty(): boolean;
    first(): T | undefined;
    last(): T | undefined;
    contains(value: T): boolean;
    find(predicate: (value: T, index: number, array: readonly T[]) => boolean): T | undefined;
    map<U>(callbackfn: (value: T, index: number, array: readonly T[]) => U): U[];
    filter(predicate: (value: T, index: number, array: readonly T[]) => boolean): T[];
    forEach(callbackfn: (value: T, index: number, array: readonly T[]) => void): void;
    some(predicate: (value: T, index: number, array: readonly T[]) => boolean): boolean;
    every(predicate: (value: T, index: number, array: readonly T[]) => boolean): boolean;
    reduce<U>(callbackfn: (previousValue: U, currentValue: T, currentIndex: number, array: readonly T[]) => U, initialValue: U): U;
    slice(start?: number, end?: number): T[];
    join(separator?: string): string;
    toVec(): Vec<T>;
    [Symbol.iterator](): Iterator<T>;
}
export declare class Option<T> {
    private value;
    private hasValue;
    constructor(value?: T, hasValue?: boolean);
    static some<T>(value: T): Option<T>;
    static none<T>(): Option<T>;
    isSome(): boolean;
    isNone(): boolean;
    unwrap(): T;
    unwrapOr(defaultValue: T): T;
    map<U>(f: (value: T) => U): Option<U>;
    unwrapOrDefault(): T;
}
export declare class Result<T, E> {
    private value;
    private error;
    private isSuccess;
    private constructor();
    static ok<T, E>(value: T): Result<T, E>;
    static err<T, E>(error: E): Result<T, E>;
    isOk(): boolean;
    isErr(): boolean;
    unwrap(): T;
    unwrapErr(): E;
    map<U>(f: (value: T) => U): Result<U, E>;
    mapErr<F>(f: (error: E) => F): Result<T, F>;
}
export interface IMapEntry<K, V> {
    orInsert(defaultValue: V): V;
    orInsertWith(setter: () => V): V;
    key(): K;
}
export declare class OccupiedEntry<K, V> implements IMapEntry<K, V> {
    private map;
    private readonly _key;
    private _value;
    constructor(map: Map<K, V>, key: K, value: V);
    orInsert(defaultValue: V): V;
    orInsertWith(setter: () => V): V;
    get(): V;
    getMut(): V;
    insert(value: V): V;
    key(): K;
    remove(): V;
    removeEntry(): [K, V];
    intoMut(): V;
    andModify(f: (value: V) => void): OccupiedEntry<K, V>;
}
export declare class VacantEntry<K, V> implements IMapEntry<K, V> {
    private map;
    private readonly _key;
    constructor(map: Map<K, V>, key: K);
    orInsert(defaultValue: V): V;
    orInsertWith(setter: () => V): V;
    insert(value: V): V;
    key(): K;
    intoKey(): K;
}
export type Entry<K, V> = OccupiedEntry<K, V> | VacantEntry<K, V>;
export declare class HashMap<K, V> {
    private inner;
    constructor(entries?: [K, V][]);
    static new<K, V>(): HashMap<K, V>;
    insert(key: K, value: V): V | undefined;
    get(key: K): V | undefined;
    remove(key: K): V | undefined;
    containsKey(key: K): boolean;
    len(): number;
    isEmpty(): boolean;
    clear(): void;
    entry(key: K): Entry<K, V>;
    [Symbol.iterator](): Iterator<[K, V]>;
}
export declare class HashSet<T> {
    private inner;
    constructor(values?: T[]);
    static new<T>(): HashSet<T>;
    insert(value: T): boolean;
    contains(value: T): boolean;
    len(): number;
    isEmpty(): boolean;
    remove(value: T): boolean;
    clear(): void;
    [Symbol.iterator](): Iterator<T>;
}
export declare class VecDeque<T> {
    private inner;
    constructor(elements?: T[]);
    static new<T>(): VecDeque<T>;
    pushBack(value: T): void;
    pushFront(value: T): void;
    popBack(): T | undefined;
    popFront(): T | undefined;
    len(): number;
    isEmpty(): boolean;
    clear(): void;
    contains(x: T): boolean;
    front(): T | undefined;
    back(): T | undefined;
    asSlice(): T[];
    find(predicate: (value: T, index: number, array: T[]) => boolean): T | undefined;
    map<U>(callbackfn: (value: T, index: number, array: T[]) => U): U[];
    filter(predicate: (value: T, index: number, array: T[]) => boolean): T[];
    forEach(callbackfn: (value: T, index: number, array: T[]) => void): void;
    [Symbol.iterator](): Iterator<T>;
}
export declare class LinkedList<T> {
    private inner;
    constructor(elements?: T[]);
    static new<T>(): LinkedList<T>;
    pushBack(value: T): void;
    pushFront(value: T): void;
    popBack(): T | undefined;
    popFront(): T | undefined;
    len(): number;
    isEmpty(): boolean;
    clear(): void;
    contains(x: T): boolean;
    asSlice(): T[];
    find(predicate: (value: T, index: number, array: T[]) => boolean): T | undefined;
    map<U>(callbackfn: (value: T, index: number, array: T[]) => U): U[];
    filter(predicate: (value: T, index: number, array: T[]) => boolean): T[];
    forEach(callbackfn: (value: T, index: number, array: T[]) => void): void;
    [Symbol.iterator](): Iterator<T>;
}
export declare class BTreeMap<K, V> {
    private inner;
    constructor(entries?: [K, V][]);
    static new<K, V>(): BTreeMap<K, V>;
    insert(key: K, value: V): V | undefined;
    get(key: K): V | undefined;
    remove(key: K): V | undefined;
    containsKey(key: K): boolean;
    len(): number;
    isEmpty(): boolean;
    clear(): void;
    entry(key: K): Entry<K, V>;
    [Symbol.iterator](): Iterator<[K, V]>;
}
export declare class BTreeSet<T> {
    private inner;
    constructor(values?: T[]);
    static new<T>(): BTreeSet<T>;
    insert(value: T): boolean;
    contains(value: T): boolean;
    len(): number;
    isEmpty(): boolean;
    remove(value: T): boolean;
    clear(): void;
    [Symbol.iterator](): Iterator<T>;
}
export declare class BinaryHeap<T> {
    private inner;
    constructor(elements?: T[]);
    static new<T>(): BinaryHeap<T>;
    push(value: T): void;
    pop(): T | undefined;
    peek(): T | undefined;
    len(): number;
    isEmpty(): boolean;
    clear(): void;
    private heapify;
    private bubbleUp;
    private bubbleDown;
    private swap;
    private compare;
}
