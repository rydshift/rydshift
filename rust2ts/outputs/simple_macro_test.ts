export function testPanic(): void {}
export function testAssert(): void {}
export function testDbg(): number {
    const x = 5;
    return undefined;
}
export function testUnreachable(): void {
    return false ? undefined : undefined;
}
export function main(): void {
    testAssert();
    const result = testDbg();
}
