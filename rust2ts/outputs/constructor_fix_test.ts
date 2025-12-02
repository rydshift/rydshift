export interface TestClass {
    value: number;
    name: string;
}
export namespace TestClass {
    export function make(value: number): any {
        return {
            value: value,
            name: "Test"
        };
    }
    export function create_default(): any {
        return TestClass.make(0);
    }
    export function increment(self: TestClass): any {
        self.value += 1;
        return self;
    }
    export function multiply(self: TestClass, factor: number): any {
        self.value *= factor;
        return self;
    }
    export function validate(self: TestClass): any {
        return self.value >= 0 ? undefined : undefined;
    }
    export function get_doubled(self: TestClass): any {
        return self.value <= 1000 ? undefined : undefined;
    }
    export function reset_if_valid(self: TestClass): any {
        return (()=>{
            const __match = self.validate();
            return (()=>{
                self.value = 0;
                return undefined;
            })();
        })();
    }
}
export function testConstructorCalls(): TestClass {
    const instance = TestClass.make(42);
    const defaultInstance = TestClass.create_default();
    return instance;
}
export function testMethodChaining(): number {
    let instance = TestClass.make(5);
    instance.increment().multiply(3).increment();
    return instance.;
}
export function testVoidResult(): string {
    let instance = TestClass.make(10);
    return (()=>{
        const __match = instance.validate();
        return "Validation passed";
    })();
}
export function testValueResult(): string {
    const instance = TestClass.make(25);
    return (()=>{
        const __match = instance.getDoubled();
        return undefined;
    })();
}
export function testResultChain(): string {
    let instance = TestClass.make(-5);
    return (()=>{
        const __match = instance.resetIfValid();
        return "Reset successful";
    })();
}
export function main(): void {
    const testInstance = testConstructorCalls();
    const chainedResult = testMethodChaining();
    const voidResult = testVoidResult();
    const valueResult = testValueResult();
    const chainResult = testResultChain();
    let finalTest = TestClass.make(1);
    finalTest.increment().multiply(10).increment();
}
