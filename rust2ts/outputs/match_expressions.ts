export type Color = any;
export interface Point {
    x: number;
    y: number;
}
export function testBasicMatch(value: number): string {
    return (()=>{
        const __match = value;
        return "zero";
    })();
}
export function testEnumMatch(color: Color): string {
    return (()=>{
        const __match = color;
        return "red";
    })();
}
export function testTupleMatch(point: [number, number]): string {
    return (()=>{
        const __match = point;
        return "origin";
    })();
}
export function testStructMatch(point: Point): string {
    return (()=>{
        const __match = point;
        return "origin";
    })();
}
export function testGuardClauses(value: number): string {
    return (()=>{
        const __match = value;
        return "negative";
    })();
}
export function testRangeMatch(value: number): string {
    return (()=>{
        const __match = value;
        return "small";
    })();
}
export function testOrPatterns(value: string): string {
    return (()=>{
        const __match = value;
        return "vowel";
    })();
}
export function testNestedMatch(optionTuple: any): string {
    return (()=>{
        const __match = optionTuple;
        return "no value";
    })();
}
export function testComplexEnumMatch(result: any): string {
    return (()=>{
        const __match = result;
        return "successful origin";
    })();
}
export function testWildcardWithBinding(values: [number, number, number]): number {
    return (()=>{
        const __match = values;
        return x;
    })();
}
