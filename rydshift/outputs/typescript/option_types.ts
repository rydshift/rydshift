export function testBasicIfLetSome(maybeNumber: number | null): string {
    return maybeNumber !== null ? (()=>{
        const value = maybeNumber;
        return `Got number: ${value}`;
    })() : "No number";
}
export function testBasicIfLetNone(maybeNumber: number | null): string {
    return maybeNumber === null ? "Value is None" : "Value exists";
}
export function testMatchOptionSimple(maybeText: string | null): string {
    return (()=>{
        const __match = maybeText;
        if (__match !== null) {
            const text = __match;
            return `Text: ${text}`;
        }
        const none = __match;
        return "No text";
    })();
}
export function testMatchOptionWithGuard(maybeAge: number | null): string {
    return (()=>{
        const __match = maybeAge;
        if (age >= 18) {
            return "Adult";
        }
        if (__match !== null) {
            const age = __match;
        }
        if (age < 18) {
            return "Minor";
        }
        if (__match !== null) {
            const age = __match;
        }
        if (__match !== null) {
            const age = __match;
            return `Age: ${age}`;
        }
        const none = __match;
        return "Age unknown";
    })();
}
export function testNestedOption(maybeMaybeValue: number | null | null): string {
    return (()=>{
        const __match = maybeMaybeValue;
        if (__match !== null) {
            const value = __match;
            return `Nested value: ${value}`;
        }
        if (__match !== null) {
            const none = __match;
            return "Inner None";
        }
        const none = __match;
        return "Outer None";
    })();
}
export function testOptionTuple(maybePair: [number, string] | null): string {
    return (()=>{
        const __match = maybePair;
        if (__match !== null) {
            const [number, text] = __match;
            return `Pair: ${number} and ${text}`;
        }
        const none = __match;
        return "No pair";
    })();
}
export function testOptionInIfLetChain(first: number | null, second: string | null): string {
    return first !== null ? (()=>{
        const num = first;
        return second !== null ? (()=>{
            const text = second;
            return `Both: ${num} and ${text}`;
        })() : `Only number: ${num}`;
    })() : "No number";
}
export function testOptionParameterDestructuring(option: number | null): number {
    return (()=>{
        const __match = option;
        if (__match !== null) {
            const value = __match;
            return value * 2;
        }
        const none = __match;
        return 0;
    })();
}
export function testMultipleOptionMatch(first: number | null, second: number | null): string {
    return (()=>{
        const __match = [
            first,
            second
        ];
        if (__match.length === 2) {
            const [a, b] = __match;
            return `Both values: ${a} and ${b}`;
        }
        if (__match.length === 2) {
            const [a, none] = __match;
            return `First only: ${a}`;
        }
        if (__match.length === 2) {
            const [none, b] = __match;
            return `Second only: ${b}`;
        }
        if (__match.length === 2) {
            const [none, none] = __match;
            return "No values";
        }
    })();
}
export function testOptionUnwrapOr(maybeValue: number | null): number {
    return maybeValue.unwrapOrDefault();
}
export function testOptionMapLike(maybeString: string | null): number | null {
    return maybeString.map((s)=>s.length);
}
export function testOptionAndThenLike(maybeNum: number | null): string | null {
    return (()=>{
        const __match = maybeNum;
        if (n > 0) {
            return `Positive: ${n}`;
        }
        if (__match !== null) {
            const n = __match;
        }
        if (__match !== null) {
            return "Non-positive";
        }
        const none = __match;
        return null;
    })();
}
export function testOptionWithStruct(maybeUser: User | null): string {
    return (()=>{
        const __match = maybeUser;
        if (__match !== null) {
            const { name, age } = __match;
            return `User: ${name} (${age})`;
        }
        const none = __match;
        return "No user";
    })();
}
export interface User {
    name: string;
    age: number;
}
export function testOptionIsSomeNone(maybeValue: number | null): [boolean, boolean] {
    const isSome = maybeValue !== null;
    const isNone = maybeValue === null;
    return [
        isSome,
        isNone
    ];
}
export function testOptionTakeLike(maybeValue: number | null): number | null {
    return (()=>{
        const __match = maybeValue;
        if (__match !== null) {
            return (()=>{
                const value = maybeValue;
                maybeValue = null;
                return value;
            })();
        }
        const none = __match;
        return null;
    })();
}
export function main(): undefined {
    const someValue = 42;
    const noneValue = null;
    console.log(`${testBasicIfLetSome(someValue)}`);
    console.log(`${testBasicIfLetNone(noneValue)}`);
    console.log(`${testMatchOptionSimple("hello")}`);
    console.log(`${testMatchOptionWithGuard(25)}`);
    console.log(`${testNestedOption(10)}`);
    console.log(`${testOptionTuple([
        1,
        "world"
    ])}`);
}
