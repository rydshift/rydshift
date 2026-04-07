import { Option, Result, Vec, match } from "@mirror/typescript";
export namespace resultTypes {
    export function testBasicIfLetOk(result: {
        readonly ok: true;
        value: number;
    } | {
        readonly ok: false;
        error: string;
    }): string {
        return result.ok === true ? (()=>{
            const value = result.value;
            return `Success: ${value}`;
        })() : "Failed";
    }
    export function testBasicIfLetErr(result: {
        readonly ok: true;
        value: number;
    } | {
        readonly ok: false;
        error: string;
    }): string {
        return result.ok === false ? (()=>{
            const error = result.error;
            return `Error: ${error}`;
        })() : "Success";
    }
    export function testMatchResultSimple(result: {
        readonly ok: true;
        value: string;
    } | {
        readonly ok: false;
        error: string;
    }): string {
        return match(result, {
            Ok: ({ 0: data })=>`Got data: ${data}`,
            Err: ({ 0: error })=>`Got error: ${error}`
        });
    }
    export function testMatchResultWithGuards(result: {
        readonly ok: true;
        value: number;
    } | {
        readonly ok: false;
        error: string;
    }): string {
        return match(result, {
            Ok: ({ 0: n })=>"Large success",
            Err: ({ 0: e })=>"Critical error"
        });
    }
    export function testNestedResult(result: {
        readonly ok: true;
        value: {
            readonly ok: true;
            value: number;
        } | {
            readonly ok: false;
            error: string;
        };
    } | {
        readonly ok: false;
        error: string;
    }): string {
        return match(result, {
            Ok: ({})=>`Nested success: ${value}`,
            Err: ({ 0: outer_error })=>`Outer error: ${outerError}`
        });
    }
    export function testResultWithTuple(result: {
        readonly ok: true;
        value: [number, string];
    } | {
        readonly ok: false;
        error: number;
    }): string {
        return match(result, {
            Ok: ({})=>`Success: ${number} and ${text}`,
            Err: ({ 0: code })=>`Error code: ${code}`
        });
    }
    export function testResultWithStruct(result: {
        readonly ok: true;
        value: User;
    } | {
        readonly ok: false;
        error: string;
    }): string {
        return match(result, {
            Ok: ({})=>`User: ${name} (${age})`,
            Err: ({ 0: error })=>`Failed to get user: ${error}`
        });
    }
    export interface User {
        name: string;
        age: number;
    }
    export function testResultChainIfLet(first: {
        readonly ok: true;
        value: number;
    } | {
        readonly ok: false;
        error: string;
    }, second: {
        readonly ok: true;
        value: string;
    } | {
        readonly ok: false;
        error: string;
    }): string {
        return first.ok === true ? (()=>{
            const num = first.value;
            return second.ok === true ? (()=>{
                const text = second.value;
                return `Both ok: ${num} and ${text}`;
            })() : `First ok: ${num}`;
        })() : "First failed";
    }
    export function testResultParameterDestructuringOk(result: {
        readonly ok: true;
        value: number;
    } | {
        readonly ok: false;
        error: string;
    }): number {
        return match(result, {
            Ok: ({ 0: value })=>value * 2,
            Err: ({})=>0
        });
    }
    export function testResultParameterDestructuringErr(result: {
        readonly ok: true;
        value: number;
    } | {
        readonly ok: false;
        error: string;
    }): string {
        return match(result, {
            Ok: ({})=>"Success",
            Err: ({ 0: error })=>`Error was: ${error}`
        });
    }
    export function testResultUnwrapOr(result: {
        readonly ok: true;
        value: number;
    } | {
        readonly ok: false;
        error: string;
    }): number {
        return result.unwrapOrDefault();
    }
    export function testResultMapLike(result: {
        readonly ok: true;
        value: string;
    } | {
        readonly ok: false;
        error: string;
    }): {
        readonly ok: true;
        value: number;
    } | {
        readonly ok: false;
        error: string;
    } {
        return match(result, {
            Ok: ({ 0: s })=>{
                    ok: true,
                    value: s.length
                } as const,
            Err: ({ 0: e })=>{
                    ok: false,
                    error: e
                } as const
        });
    }
    export function testResultAndThenLike(result: {
        readonly ok: true;
        value: number;
    } | {
        readonly ok: false;
        error: string;
    }): {
        readonly ok: true;
        value: string;
    } | {
        readonly ok: false;
        error: string;
    } {
        return match(result, {
            Ok: ({ 0: n })=>{
                    ok: true,
                    value: `Positive: ${n}`
                } as const,
            Err: ({ 0: e })=>{
                    ok: false,
                    error: e
                } as const
        });
    }
    export function testResultWithOption(result: {
        readonly ok: true;
        value: number | null;
    } | {
        readonly ok: false;
        error: string;
    }): string {
        return match(result, {
            Ok: ({})=>`Got value: ${value}`,
            Err: ({ 0: error })=>`Error: ${error}`
        });
    }
    export function testMultipleResultMatch(first: {
        readonly ok: true;
        value: number;
    } | {
        readonly ok: false;
        error: string;
    }, second: {
        readonly ok: true;
        value: number;
    } | {
        readonly ok: false;
        error: string;
    }): string {
        return (()=>{
            const __match = [
                first,
                second
            ];
            if (__match.length === 2) {
                const [a, b] = __match;
                return `Both ok: ${a} and ${b}`;
            }
            if (__match.length === 2) {
                const [a, e] = __match;
                return `First ok: ${a}, second error: ${e}`;
            }
            if (__match.length === 2) {
                const [e, b] = __match;
                return `First error: ${e}, second ok: ${b}`;
            }
            if (__match.length === 2) {
                const [e1, e2] = __match;
                return `Both errors: ${e1} and ${e2}`;
            }
        })();
    }
    export function testResultIsOkErr(result: {
        readonly ok: true;
        value: number;
    } | {
        readonly ok: false;
        error: string;
    }): [boolean, boolean] {
        const isOk = result.isOk();
        const isErr = result.isErr();
        return [
            isOk,
            isErr
        ];
    }
    export function testResultEarlyReturn(values: Vec<number>): {
        readonly ok: true;
        value: number;
    } | {
        readonly ok: false;
        error: string;
    } {
        (()=>{
            for (const value of values){
                value < 0 ? (()=>{
                    return {
                        ok: false,
                        error: "Negative value found"
                    } as const;
                })() : undefined;
            }
        })();
        return {
            ok: true,
            value: values.asSlice().reduce((__a, __b)=>__a + __b, 0)
        } as const;
    }
    export function testResultQuestionMarkLike(first: {
        readonly ok: true;
        value: number;
    } | {
        readonly ok: false;
        error: string;
    }, second: {
        readonly ok: true;
        value: number;
    } | {
        readonly ok: false;
        error: string;
    }): {
        readonly ok: true;
        value: number;
    } | {
        readonly ok: false;
        error: string;
    } {
        const __try0 = first;
        if (!__try0.ok) return __try0;
        const a = __try0.value;
        const __try1 = second;
        if (!__try1.ok) return __try1;
        const b = __try1.value;
        return {
            ok: true,
            value: a + b
        } as const;
    }
    export function testResultWithCustomTypes(result: {
        readonly ok: true;
        value: SuccessData;
    } | {
        readonly ok: false;
        error: ErrorData;
    }): string {
        return match(result, {
            Ok: ({})=>`Success: ${value} (${message})`,
            Err: ({})=>`Error ${code}: ${description}`
        });
    }
    export interface SuccessData {
        value: number;
        message: string;
    }
    export interface ErrorData {
        code: number;
        description: string;
    }
    export function main(): undefined {
        const okResult = {
            ok: true,
            value: 42
        } as const;
        const errResult = {
            ok: false,
            error: "Something went wrong"
        } as const;
        (()=>{
            console.log(`${testBasicIfLetOk(okResult)}`);
        })();
        (()=>{
            console.log(`${testBasicIfLetErr(errResult)}`);
        })();
        (()=>{
            console.log(`${testMatchResultSimple({
                ok: true,
                value: "hello"
            } as const)}`);
        })();
        (()=>{
            console.log(`${testMatchResultWithGuards({
                ok: true,
                value: 150
            } as const)}`);
        })();
        (()=>{
            console.log(`${testNestedResult({
                ok: true,
                value: {
                    ok: true,
                    value: 10
                } as const
            } as const)}`);
        })();
        (()=>{
            console.log(`${testResultWithTuple({
                ok: true,
                value: [
                    1,
                    "world"
                ]
            } as const)}`);
        })();
    }
}
