"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.BinaryHeap = exports.BTreeSet = exports.BTreeMap = exports.LinkedList = exports.VecDeque = exports.HashSet = exports.HashMap = exports.VacantEntry = exports.OccupiedEntry = exports.Result = exports.Option = exports.Slice = exports.Vec = exports.Ordering = void 0;
var Ordering;
(function (Ordering) {
    Ordering[Ordering["Less"] = -1] = "Less";
    Ordering[Ordering["Equal"] = 0] = "Equal";
    Ordering[Ordering["Greater"] = 1] = "Greater";
})(Ordering || (exports.Ordering = Ordering = {}));
class Vec {
    inner;
    constructor(elements) {
        this.inner = elements ? [...elements] : [];
        // Return a Proxy to enable bracket notation (vec[0], vec[0] = value)
        return new Proxy(this, {
            get(target, prop) {
                if (typeof prop === "string" && /^\d+$/.test(prop)) {
                    return target.inner[Number(prop)];
                }
                return target[prop];
            },
            set(target, prop, value) {
                if (typeof prop === "string" && /^\d+$/.test(prop)) {
                    target.inner[Number(prop)] = value;
                    return true;
                }
                target[prop] = value;
                return true;
            },
        });
    }
    static new() {
        return new Vec();
    }
    static from(elements) {
        return new Vec(elements);
    }
    static range(start, end, inclusive = false) {
        const len = inclusive ? end - start + 1 : end - start;
        return new Vec(Array.from({ length: len }, (_, i) => start + i));
    }
    static rangeBigInt(start, end, inclusive = false) {
        const s = BigInt(start);
        const e = BigInt(end);
        const len = Number(inclusive ? e - s + 1n : e - s);
        return new Vec(Array.from({ length: len }, (_, i) => s + BigInt(i)));
    }
    push(value) {
        this.inner.push(value);
    }
    pop() {
        return this.inner.pop();
    }
    get(index) {
        return this.inner[index];
    }
    len() {
        return this.inner.length;
    }
    isEmpty() {
        return this.inner.length === 0;
    }
    clear() {
        this.inner = [];
    }
    insert(index, element) {
        if (index > this.inner.length) {
            throw new Error(`index out of bounds: the len is ${this.inner.length} but the index is ${index}`);
        }
        this.inner.splice(index, 0, element);
    }
    remove(index) {
        if (index >= this.inner.length) {
            throw new Error(`index out of bounds: the len is ${this.inner.length} but the index is ${index}`);
        }
        return this.inner.splice(index, 1)[0];
    }
    asSlice() {
        return new Slice(this.inner);
    }
    first() {
        return this.inner[0];
    }
    last() {
        return this.inner[this.inner.length - 1];
    }
    contains(value) {
        return this.inner.includes(value);
    }
    toVec() {
        return this;
    }
    // Iterator methods - delegate to inner array
    find(predicate) {
        return this.inner.find(predicate);
    }
    map(callbackfn) {
        return this.inner.map(callbackfn);
    }
    filter(predicate) {
        return this.inner.filter(predicate);
    }
    forEach(callbackfn) {
        this.inner.forEach(callbackfn);
    }
    some(predicate) {
        return this.inner.some(predicate);
    }
    every(predicate) {
        return this.inner.every(predicate);
    }
    reduce(callbackfn, initialValue) {
        return this.inner.reduce(callbackfn, initialValue);
    }
    slice(start, end) {
        return this.inner.slice(start, end);
    }
    concat(...items) {
        return this.inner.concat(...items);
    }
    flat(depth) {
        return Vec.from(this.inner.flat(depth));
    }
    join(separator) {
        return this.inner.join(separator);
    }
    reverse() {
        return this.inner.reverse();
    }
    sort(compareFn) {
        return this.inner.sort(compareFn);
    }
    // Make Vec iterable
    [Symbol.iterator]() {
        return this.inner[Symbol.iterator]();
    }
}
exports.Vec = Vec;
/**
 * Immutable slice - borrowed view into contiguous memory.
 * Maps to Rust's `&[T]` type.
 */
class Slice {
    inner;
    constructor(elements) {
        this.inner = elements;
    }
    static from(elements) {
        return new Slice(elements);
    }
    get(index) {
        return this.inner[index];
    }
    len() {
        return this.inner.length;
    }
    isEmpty() {
        return this.inner.length === 0;
    }
    first() {
        return this.inner[0];
    }
    last() {
        return this.inner[this.inner.length - 1];
    }
    contains(value) {
        return this.inner.includes(value);
    }
    // Iterator methods
    find(predicate) {
        return this.inner.find(predicate);
    }
    map(callbackfn) {
        return this.inner.map(callbackfn);
    }
    filter(predicate) {
        return this.inner.filter(predicate);
    }
    forEach(callbackfn) {
        this.inner.forEach(callbackfn);
    }
    some(predicate) {
        return this.inner.some(predicate);
    }
    every(predicate) {
        return this.inner.every(predicate);
    }
    reduce(callbackfn, initialValue) {
        return this.inner.reduce(callbackfn, initialValue);
    }
    slice(start, end) {
        return this.inner.slice(start, end);
    }
    join(separator) {
        return this.inner.join(separator);
    }
    // Convert to owned Vec
    toVec() {
        return Vec.from([...this.inner]);
    }
    // Make Slice iterable
    [Symbol.iterator]() {
        return this.inner[Symbol.iterator]();
    }
}
exports.Slice = Slice;
class Option {
    value;
    hasValue;
    constructor(value, hasValue = false) {
        this.value = value;
        this.hasValue = hasValue;
    }
    static some(value) {
        return new Option(value, true);
    }
    static none() {
        return new Option(undefined, false);
    }
    isSome() {
        return this.hasValue;
    }
    isNone() {
        return !this.hasValue;
    }
    unwrap() {
        if (!this.hasValue) {
            throw new Error("called `Option::unwrap()` on a `None` value");
        }
        return this.value;
    }
    unwrapOr(defaultValue) {
        return this.hasValue ? this.value : defaultValue;
    }
    map(f) {
        if (this.hasValue) {
            return Option.some(f(this.value));
        }
        return Option.none();
    }
    unwrapOrDefault() {
        if (this.hasValue) {
            return this.value;
        }
        // Return type-appropriate default (best effort)
        return "";
    }
}
exports.Option = Option;
class Result {
    value;
    error;
    isSuccess;
    constructor(value, error, isSuccess) {
        this.value = value;
        this.error = error;
        this.isSuccess = isSuccess;
    }
    static ok(value) {
        return new Result(value, undefined, true);
    }
    static err(error) {
        return new Result(undefined, error, false);
    }
    isOk() {
        return this.isSuccess;
    }
    isErr() {
        return !this.isSuccess;
    }
    unwrap() {
        if (!this.isSuccess) {
            throw new Error(`called \`Result::unwrap()\` on an \`Err\` value: ${this.error}`);
        }
        return this.value;
    }
    unwrapErr() {
        if (this.isSuccess) {
            throw new Error(`called \`Result::unwrap_err()\` on an \`Ok\` value: ${this.value}`);
        }
        return this.error;
    }
    map(f) {
        if (this.isSuccess) {
            return Result.ok(f(this.value));
        }
        return Result.err(this.error);
    }
    mapErr(f) {
        if (this.isSuccess) {
            return Result.ok(this.value);
        }
        return Result.err(f(this.error));
    }
}
exports.Result = Result;
class OccupiedEntry {
    map;
    _key;
    _value;
    constructor(map, key, value) {
        this.map = map;
        this._key = key;
        this._value = value;
    }
    orInsert(defaultValue) {
        return this._value;
    }
    orInsertWith(setter) {
        return this._value;
    }
    get() {
        return this._value;
    }
    getMut() {
        return this._value;
    }
    insert(value) {
        const old = this.map.get(this._key);
        this.map.set(this._key, value);
        this._value = value;
        return old;
    }
    key() {
        return this._key;
    }
    remove() {
        this.map.delete(this._key);
        return this._value;
    }
    // New methods to reflect Rust's API better
    removeEntry() {
        this.map.delete(this._key);
        return [this._key, this._value];
    }
    intoMut() {
        return this._value;
    }
    // Set the value and return a mutable reference to it (in TS, the value itself)
    // This allows `entry.and_modify(|v| *v += 1)` to be simulated.
    andModify(f) {
        f(this._value);
        this.map.set(this._key, this._value); // Ensure map is updated if value is primitive
        return this;
    }
}
exports.OccupiedEntry = OccupiedEntry;
class VacantEntry {
    map;
    _key;
    constructor(map, key) {
        this.map = map;
        this._key = key;
    }
    orInsert(defaultValue) {
        this.map.set(this._key, defaultValue);
        return defaultValue;
    }
    orInsertWith(setter) {
        const value = setter();
        this.map.set(this._key, value);
        return value;
    }
    insert(value) {
        this.map.set(this._key, value);
        return value;
    }
    key() {
        return this._key;
    }
    intoKey() {
        return this._key;
    }
}
exports.VacantEntry = VacantEntry;
class HashMap {
    inner;
    constructor(entries) {
        this.inner = new Map(entries);
    }
    static new() {
        return new HashMap();
    }
    insert(key, value) {
        const old = this.inner.get(key);
        this.inner.set(key, value);
        return old;
    }
    get(key) {
        return this.inner.get(key);
    }
    remove(key) {
        const old = this.inner.get(key);
        this.inner.delete(key);
        return old;
    }
    containsKey(key) {
        return this.inner.has(key);
    }
    len() {
        return this.inner.size;
    }
    isEmpty() {
        return this.inner.size === 0;
    }
    clear() {
        this.inner.clear();
    }
    entry(key) {
        if (this.inner.has(key)) {
            return new OccupiedEntry(this.inner, key, this.inner.get(key));
        }
        else {
            return new VacantEntry(this.inner, key);
        }
    }
    [Symbol.iterator]() {
        return this.inner[Symbol.iterator]();
    }
}
exports.HashMap = HashMap;
class HashSet {
    inner;
    constructor(values) {
        this.inner = new Set(values);
    }
    static new() {
        return new HashSet();
    }
    insert(value) {
        const present = this.inner.has(value);
        this.inner.add(value);
        return !present;
    }
    contains(value) {
        return this.inner.has(value);
    }
    len() {
        return this.inner.size;
    }
    isEmpty() {
        return this.inner.size === 0;
    }
    remove(value) {
        return this.inner.delete(value);
    }
    clear() {
        this.inner.clear();
    }
    [Symbol.iterator]() {
        return this.inner[Symbol.iterator]();
    }
}
exports.HashSet = HashSet;
class VecDeque {
    inner;
    constructor(elements) {
        this.inner = elements ? [...elements] : [];
    }
    static new() {
        return new VecDeque();
    }
    pushBack(value) {
        this.inner.push(value);
    }
    pushFront(value) {
        this.inner.unshift(value);
    }
    popBack() {
        return this.inner.pop();
    }
    popFront() {
        return this.inner.shift();
    }
    len() {
        return this.inner.length;
    }
    isEmpty() {
        return this.inner.length === 0;
    }
    clear() {
        this.inner = [];
    }
    contains(x) {
        return this.inner.includes(x);
    }
    front() {
        return this.inner[0];
    }
    back() {
        return this.inner[this.inner.length - 1];
    }
    asSlice() {
        return this.inner;
    }
    // Iterator methods
    find(predicate) {
        return this.inner.find(predicate);
    }
    map(callbackfn) {
        return this.inner.map(callbackfn);
    }
    filter(predicate) {
        return this.inner.filter(predicate);
    }
    forEach(callbackfn) {
        this.inner.forEach(callbackfn);
    }
    [Symbol.iterator]() {
        return this.inner[Symbol.iterator]();
    }
}
exports.VecDeque = VecDeque;
class LinkedList {
    inner;
    constructor(elements) {
        this.inner = elements ? [...elements] : [];
    }
    static new() {
        return new LinkedList();
    }
    pushBack(value) {
        this.inner.push(value);
    }
    pushFront(value) {
        this.inner.unshift(value);
    }
    popBack() {
        return this.inner.pop();
    }
    popFront() {
        return this.inner.shift();
    }
    len() {
        return this.inner.length;
    }
    isEmpty() {
        return this.inner.length === 0;
    }
    clear() {
        this.inner = [];
    }
    contains(x) {
        return this.inner.includes(x);
    }
    asSlice() {
        return this.inner;
    }
    // Iterator methods
    find(predicate) {
        return this.inner.find(predicate);
    }
    map(callbackfn) {
        return this.inner.map(callbackfn);
    }
    filter(predicate) {
        return this.inner.filter(predicate);
    }
    forEach(callbackfn) {
        this.inner.forEach(callbackfn);
    }
    [Symbol.iterator]() {
        return this.inner[Symbol.iterator]();
    }
}
exports.LinkedList = LinkedList;
class BTreeMap {
    inner;
    constructor(entries) {
        this.inner = new Map(entries);
    }
    static new() {
        return new BTreeMap();
    }
    insert(key, value) {
        const old = this.inner.get(key);
        this.inner.set(key, value);
        return old;
    }
    get(key) {
        return this.inner.get(key);
    }
    remove(key) {
        const old = this.inner.get(key);
        this.inner.delete(key);
        return old;
    }
    containsKey(key) {
        return this.inner.has(key);
    }
    len() {
        return this.inner.size;
    }
    isEmpty() {
        return this.inner.size === 0;
    }
    clear() {
        this.inner.clear();
    }
    entry(key) {
        if (this.inner.has(key)) {
            return new OccupiedEntry(this.inner, key, this.inner.get(key));
        }
        else {
            return new VacantEntry(this.inner, key);
        }
    }
    [Symbol.iterator]() {
        return this.inner[Symbol.iterator]();
    }
}
exports.BTreeMap = BTreeMap;
class BTreeSet {
    inner;
    constructor(values) {
        this.inner = new Set(values);
    }
    static new() {
        return new BTreeSet();
    }
    insert(value) {
        const present = this.inner.has(value);
        this.inner.add(value);
        return !present;
    }
    contains(value) {
        return this.inner.has(value);
    }
    len() {
        return this.inner.size;
    }
    isEmpty() {
        return this.inner.size === 0;
    }
    remove(value) {
        return this.inner.delete(value);
    }
    clear() {
        this.inner.clear();
    }
    [Symbol.iterator]() {
        return this.inner[Symbol.iterator]();
    }
}
exports.BTreeSet = BTreeSet;
class BinaryHeap {
    inner;
    constructor(elements) {
        this.inner = elements ? [...elements] : [];
        this.heapify();
    }
    static new() {
        return new BinaryHeap();
    }
    push(value) {
        this.inner.push(value);
        this.bubbleUp(this.inner.length - 1);
    }
    pop() {
        if (this.inner.length === 0)
            return undefined;
        this.swap(0, this.inner.length - 1);
        const result = this.inner.pop();
        this.bubbleDown(0);
        return result;
    }
    peek() {
        return this.inner[0];
    }
    len() {
        return this.inner.length;
    }
    isEmpty() {
        return this.inner.length === 0;
    }
    clear() {
        this.inner = [];
    }
    heapify() {
        for (let i = Math.floor(this.inner.length / 2) - 1; i >= 0; i--) {
            this.bubbleDown(i);
        }
    }
    bubbleUp(index) {
        while (index > 0) {
            const parentIndex = Math.floor((index - 1) / 2);
            if (this.compare(this.inner[index], this.inner[parentIndex]) <= 0)
                break;
            this.swap(index, parentIndex);
            index = parentIndex;
        }
    }
    bubbleDown(index) {
        while (true) {
            let swapIndex = -1;
            const leftChild = 2 * index + 1;
            const rightChild = 2 * index + 2;
            if (leftChild < this.inner.length) {
                if (this.compare(this.inner[leftChild], this.inner[index]) > 0) {
                    swapIndex = leftChild;
                }
            }
            if (rightChild < this.inner.length) {
                const candidate = swapIndex === -1 ? index : swapIndex;
                if (this.compare(this.inner[rightChild], this.inner[candidate]) > 0) {
                    swapIndex = rightChild;
                }
            }
            if (swapIndex === -1)
                break;
            this.swap(index, swapIndex);
            index = swapIndex;
        }
    }
    swap(i, j) {
        const temp = this.inner[i];
        this.inner[i] = this.inner[j];
        this.inner[j] = temp;
    }
    compare(a, b) {
        if (a > b)
            return 1;
        if (a < b)
            return -1;
        return 0;
    }
}
exports.BinaryHeap = BinaryHeap;
