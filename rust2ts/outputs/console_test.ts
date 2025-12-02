export function testBasicPrintln(): void {}
export function testPrintlnWithVariables(): void {
    const name = "Alice";
    const age = 30;
    const score = 95.5;
}
export function testPrintlnWithExpressions(): void {
    const x = 10;
    const y = 20;
}
export function testPrintWithoutNewline(): void {}
export function testEprintlnErrorOutput(): void {}
export function testComplexFormatting(): void {
    const userName = "Bob";
    const userId = 12345;
    const isActive = true;
    const balance = 1250.75;
}
export interface User {
    name: string;
    age: number;
    email: string;
}
export function testPrintlnWithStructs(): void {
    const user = {
        name: "Charlie",
        age: 25,
        email: "charlie@example.com"
    };
}
export function testPrintlnWithArraysAndVectors(): void {
    const numbers = [
        1,
        2,
        3,
        4,
        5
    ];
    const names = undefined;
    return (()=>{
        for (const [i, name] of names.enumerate()){}
    })();
}
export function testDebugOutput(): void {
    const point = [
        10,
        20
    ];
    const _ = undefined;
    const _ = undefined;
}
export function testMixedConsoleMethods(): void {
    (()=>{
        for (const i of undefined){}
    })();
}
export function main(): void {
    testBasicPrintln();
    testPrintlnWithVariables();
    testPrintlnWithExpressions();
    testPrintWithoutNewline();
    testEprintlnErrorOutput();
    testComplexFormatting();
    testPrintlnWithStructs();
    testPrintlnWithArraysAndVectors();
    testDebugOutput();
    testMixedConsoleMethods();
}
