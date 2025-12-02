export function testPanicMacros(): void {}
export function testAssertMacros(x: number, y: number): void {}
export function testDbgMacros(value: number): number {
    const result = undefined;
    return result;
}
export function testUnreachableMacros(): void {
    false ? undefined : undefined;
    true ? undefined : undefined;
}
export function main(): void {
    const x = 5;
    const y = 10;
    const doubled = undefined;
    x < 0 ? undefined : undefined;
}
