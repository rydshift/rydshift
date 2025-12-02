export function testBasicIfLetOk(result: any): string {
    return undefined ? undefined : "Failed";
}
export function testBasicIfLetErr(result: any): string {
    return undefined ? undefined : "Success";
}
export function testMatchResultSimple(result: any): string {
    return (()=>{
        const __match = result;
        return undefined;
    })();
}
export function testMatchResultWithGuards(result: any): string {
    return (()=>{
        const __match = result;
        return "Large success";
    })();
}
export function testNestedResult(result: any): string {
    return (()=>{
        const __match = result;
        return undefined;
    })();
}
export function testResultWithTuple(result: any): string {
    return (()=>{
        const __match = result;
        return undefined;
    })();
}
export function testResultWithStruct(result: any): string {
    return (()=>{
        const __match = result;
        return undefined;
    })();
}
export interface User {
    name: string;
    age: number;
}
export function testResultChainIfLet(first: any, second: any): string {
    return undefined ? undefined ? undefined : undefined : "First failed";
}
export function testResultParameterDestructuringOk(result: any): number {
    return (()=>{
        const __match = result;
        return value * 2;
    })();
}
export function testResultParameterDestructuringErr(result: any): string {
    return (()=>{
        const __match = result;
        return "Success";
    })();
}
export function testResultUnwrapOr(result: any): number {
    return (()=>{
        const __match = result;
        return value;
    })();
}
export function testResultMapLike(result: any): any {
    return (()=>{
        const __match = result;
        return undefined;
    })();
}
export function testResultAndThenLike(result: any): any {
    return (()=>{
        const __match = result;
        return undefined;
    })();
}
export function testResultWithOption(result: any): string {
    return (()=>{
        const __match = result;
        return undefined;
    })();
}
export function testMultipleResultMatch(first: any, second: any): string {
    return (()=>{
        const __match = [
            first,
            second
        ];
        return undefined;
    })();
}
export function testResultIsOkErr(result: any): [boolean, boolean] {
    const isOk = (()=>{
        const __match = result;
        return true;
    })();
    const isErr = (()=>{
        const __match = result;
        return true;
    })();
    return [
        isOk,
        isErr
    ];
}
export function testResultEarlyReturn(values: any): any {
    (()=>{
        for (const value of values){
            return value < 0 ? undefined : undefined;
        }
    })();
    return undefined;
}
export function testResultQuestionMarkLike(first: any, second: any): any {
    const a = (()=>{
        const __match = first;
        return val;
    })();
    const b = (()=>{
        const __match = second;
        return val;
    })();
    return undefined;
}
export function testResultWithCustomTypes(result: any): string {
    return (()=>{
        const __match = result;
        return undefined;
    })();
}
export interface SuccessData {
    value: number;
    message: string;
}
export interface ErrorData {
    code: number;
    description: string;
}
export function main(): void {
    const _ = undefined;
    const _ = undefined;
}
