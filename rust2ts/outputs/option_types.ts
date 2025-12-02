export function testBasicIfLetSome(maybeNumber: any): string {
    return undefined ? undefined : "No number";
}
export function testBasicIfLetNone(maybeNumber: any): string {
    return undefined ? "Value is None" : "Value exists";
}
export function testMatchOptionSimple(maybeText: any): string {
    return (()=>{
        const __match = maybeText;
        return undefined;
    })();
}
export function testMatchOptionWithGuard(maybeAge: any): string {
    return (()=>{
        const __match = maybeAge;
        return "Adult";
    })();
}
export function testNestedOption(maybeMaybeValue: any): string {
    return (()=>{
        const __match = maybeMaybeValue;
        return undefined;
    })();
}
export function testOptionTuple(maybePair: any): string {
    return (()=>{
        const __match = maybePair;
        return undefined;
    })();
}
export function testOptionInIfLetChain(first: any, second: any): string {
    return undefined ? undefined ? undefined : undefined : "No number";
}
export function testOptionParameterDestructuring(option: any): number {
    return (()=>{
        const __match = option;
        return value * 2;
    })();
}
export function testMultipleOptionMatch(first: any, second: any): string {
    return (()=>{
        const __match = [
            first,
            second
        ];
        return undefined;
    })();
}
export function testOptionUnwrapOr(maybeValue: any): number {
    return (()=>{
        const __match = maybeValue;
        return value;
    })();
}
export function testOptionMapLike(maybeString: any): any {
    return (()=>{
        const __match = maybeString;
        return undefined;
    })();
}
export function testOptionAndThenLike(maybeNum: any): any {
    return (()=>{
        const __match = maybeNum;
        return undefined;
    })();
}
export function testOptionWithStruct(maybeUser: any): string {
    return (()=>{
        const __match = maybeUser;
        return undefined;
    })();
}
export interface User {
    name: string;
    age: number;
}
export function testOptionIsSomeNone(maybeValue: any): [boolean, boolean] {
    const isSome = (()=>{
        const __match = maybeValue;
        return true;
    })();
    const isNone = (()=>{
        const __match = maybeValue;
        return true;
    })();
    return [
        isSome,
        isNone
    ];
}
export function testOptionTakeLike(maybeValue: any): any {
    return (()=>{
        const __match = maybeValue;
        return (()=>{
            const value = maybeValue;
            maybeValue = undefined;
            return value;
        })();
    })();
}
export function main(): void {
    const someValue = undefined;
    const _ = undefined;
}
