export interface Point {
    x: number;
    y: number;
}
export interface User {
    name: string;
    age: number;
    email: any;
}
export interface Rectangle {
    topLeft: Point;
    bottomRight: Point;
}
export type Color = any;
export function testTupleParams(arg0: [number, number]): number {
    return x + y;
}
export function testStructParams(arg0: Point): number {
    return x * y;
}
export function testMixedParams(name: string, arg1: Point, age: number): string {
    return undefined;
}
export function testNestedTupleParams(arg0: [[number, number], [number, number]]): number {
    return a + b + c + d;
}
export function testNestedStructParams(arg0: Rectangle): number {
    return x2 - x1 * y2 - y1;
}
export function testStructRenamedParams(arg0: Point): number {
    return width * height;
}
export function testTupleStructParams(color: Color): number {
    return (()=>{
        const __match = color;
        return r + g + b / 3;
    })();
}
export function testComplexNestedParams(arg0: [User, Point]): string {
    return (()=>{
        const __match = email;
        return undefined;
    })();
}
export function testMultipleTupleParams(arg0: [number, number], arg1: [number, number]): number {
    return a * c + b * d;
}
export function testMultipleStructParams(arg0: Point, arg1: Point): number {
    const dx = x2 - x1;
    const dy = y2 - y1;
    return Math.sqrt(dx * dx + dy * dy);
}
export function testPartialDestructuring(arg0: Point): number {
    return x * 2;
}
export function testArrayDestructuring(arg0: number[]): number {
    return first + second + third;
}
export function testSlicePatternDestructuring(slice: any): number {
    return (()=>{
        const __match = slice;
        return first + rest.length;
    })();
}
export function testReferenceDestructuring(arg0: Point): number {
    return x + y;
}
export function testMutReferenceDestructuring(point: Point): number {
    point. += 1;
    point. += 1;
    return point. + point.;
}
export function testOptionDestructuring(option: any): number {
    return (()=>{
        const __match = option;
        return value * 2;
    })();
}
export function testResultDestructuring(result: any): string {
    return (()=>{
        const __match = result;
        return undefined;
    })();
}
export function testEnumDestructuring(color: Color): string {
    return (()=>{
        const __match = color;
        return undefined;
    })();
}
export function testTripleNested(arg0: [User, Rectangle]): string {
    return (()=>{
        const __match = user.;
        return (()=>{
            const { topLeft: { x: x1, y: y1 }, bottomRight: { x: x2, y: y2 } } = rectangle;
            return undefined;
        })();
    })();
}
export function testMixedTupleDestructuring(arg0: [string, Point, any]): string {
    return undefined;
}
export function testClosureWithDestructuring(): number {
    const points = undefined;
    return points.map(()=>x + y).sum();
}
export function testGenericDestructuring(option: any): any {
    return (()=>{
        const __match = option;
        return undefined;
    })();
}
export function testWhereClauseDestructuring(arg0: Point): any {
    return undefined;
}
