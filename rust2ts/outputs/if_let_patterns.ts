export type Color = any;
export interface Point {
    x: number;
    y: number;
}
export interface User {
    name: string;
    age: number;
    email: any;
}
export function testBasicIfLet(maybeValue: any): string {
    return undefined ? undefined : "No value";
}
export function testIfLetResult(result: any): string {
    return undefined ? undefined : "Failed";
}
export function testIfLetEnum(color: Color): string {
    return undefined ? undefined : undefined ? undefined : "Basic color";
}
export function testIfLetTuple(pointTuple: any): string {
    return undefined ? undefined : "No point";
}
export function testIfLetStruct(maybePoint: any): string {
    return undefined ? undefined : "No point available";
}
export function testIfLetNestedStruct(user: User): string {
    return undefined ? undefined : undefined;
}
export function testComplexIfLet(result: any): string {
    return undefined ? undefined : undefined ? "Successfully got no point" : undefined ? undefined : "Unknown state";
}
export function testIfLetWithAdditionalConditions(maybeValue: any): string {
    return undefined ? undefined > 10 ? undefined : undefined : "No value to check";
}
export function testMultipleIfLetChains(first: any, second: any, third: any): string {
    return undefined ? undefined ? undefined ? undefined : undefined : undefined : "No values available";
}
export function testIfLetWithGuardLikeLogic(maybeUser: any): string {
    return undefined ? undefined. >= 18 ? undefined : undefined : "No user";
}
export function testIfLetDestructuringComplex(data: any): string {
    return undefined ? undefined : "Invalid or incomplete data";
}
export function testIfLetWithMutableBinding(maybeVec: any): number {
    return undefined ? undefined.length : 0;
}
export function testIfLetPatternAlternatives(value: any): string {
    return undefined ? undefined : undefined ? "Got empty option" : "Got error";
}
