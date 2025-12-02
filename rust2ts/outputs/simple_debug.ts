export function testSingleVariable(): void {
    const userName = "Alice";
}
export function testPrecision(): void {
    const price = 99.99;
}
export function testTwoVariables(): void {
    const firstName = "John";
    const lastName = "Doe";
}
export interface SimpleStruct {
    fieldName: string;
}
export namespace SimpleStruct {
    export function get_name(self: SimpleStruct): string {
        return structuredClone(self.fieldName);
    }
}
export function testFieldAccess(): void {
    const obj = {
        fieldName: "test"
    };
}
export function testMethodCall(): void {
    const obj = {
        fieldName: "test"
    };
}
export function main(): void {
    testSingleVariable();
    testPrecision();
    testTwoVariables();
    testFieldAccess();
    testMethodCall();
}
