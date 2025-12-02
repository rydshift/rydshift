export interface TestStruct {
    fieldName: string;
    numberValue: number;
    isEnabled: boolean;
}
export namespace TestStruct {
    export function get_field_name(self: TestStruct): string {
        return structuredClone(self.fieldName);
    }
    export function get_number(self: TestStruct): number {
        return self.numberValue;
    }
}
export function testSimpleVariables(): void {
    const userName = "Alice";
    const userAge = 30;
    const accountBalance = 150.75;
}
export function testPrecisionFormatting(): void {
    const priceValue = 99.99;
    const taxRate = 0.08;
}
export function testStructFields(): void {
    const testObj = {
        fieldName: "test",
        numberValue: 42,
        isEnabled: true
    };
}
export function testMethodCalls(): void {
    const testObj = {
        fieldName: "test",
        numberValue: 42,
        isEnabled: true
    };
}
export function testMultipleArgs(): void {
    const firstName = "John";
    const lastName = "Doe";
    const userId = 123;
}
export function main(): void {
    testSimpleVariables();
    testPrecisionFormatting();
    testStructFields();
    testMethodCalls();
    testMultipleArgs();
}
