export interface TestClass {
	value: number;
	name: string;
}
export namespace TestClass {
	export function make(value: number): TestClass {
		return {
			value: value,
			name: "Test",
		} as TestClass;
	}
	export function create_default(): TestClass {
		return TestClass.make(0);
	}
	export function increment(self: TestClass): TestClass {
		self.value += 1;
		return self;
	}
	export function multiply(self: TestClass, factor: number): TestClass {
		self.value *= factor;
		return self;
	}
	export function validate(self: TestClass):
		| {
				readonly ok: true;
				value: [];
		  }
		| {
				readonly ok: false;
				error: string;
		  } {
		return self.value >= 0
			? ({
					ok: true,
					value: [],
				} as const)
			: ({
					ok: false,
					error: "Value cannot be negative",
				} as const);
	}
	export function get_doubled(self: TestClass):
		| {
				readonly ok: true;
				value: number;
		  }
		| {
				readonly ok: false;
				error: string;
		  } {
		return self.value <= 1000
			? ({
					ok: true,
					value: self.value * 2,
				} as const)
			: ({
					ok: false,
					error: "Value too large to double",
				} as const);
	}
	export function reset_if_valid(self: TestClass):
		| {
				readonly ok: true;
				value: [];
		  }
		| {
				readonly ok: false;
				error: string;
		  } {
		return (() => {
			const __match = TestClass.validate(self);
			switch (__match.ok) {
				case true: {
					return (() => {
						self.value = 0;
						return {
							ok: true,
							value: [],
						} as const;
					})();
				}
				case false: {
					const e = __match;
					return {
						ok: false,
						error: e,
					} as const;
				}
			}
		})();
	}
}
export function testConstructorCalls(): TestClass {
	const instance = TestClass.make(42);
	const _default_instance = TestClass.create_default();
	return instance;
}
export function testMethodChaining(): number {
	let instance = TestClass.make(5);
	TestClass.increment(TestClass.multiply(TestClass.increment(instance), 3));
	return instance.value;
}
export function testVoidResult(): string {
	let instance = TestClass.make(10);
	return (() => {
		const __match = TestClass.validate(instance);
		switch (__match.ok) {
			case true: {
				return "Validation passed";
			}
			case false: {
				const e = __match;
				return `Validation failed: ${e}`;
			}
		}
	})();
}
export function testValueResult(): string {
	const instance = TestClass.make(25);
	return (() => {
		const __match = TestClass.get_doubled(instance);
		switch (__match.ok) {
			case true: {
				const doubled = __match;
				return `Doubled value: ${doubled}`;
			}
			case false: {
				const e = __match;
				return `Error: ${e}`;
			}
		}
	})();
}
export function testResultChain(): string {
	let instance = TestClass.make(-5);
	return (() => {
		const __match = TestClass.reset_if_valid(instance);
		switch (__match.ok) {
			case true: {
				return "Reset successful";
			}
			case false: {
				const e = __match;
				return `Reset failed: ${e}`;
			}
		}
	})();
}
export function main(): undefined {
	const testInstance = testConstructorCalls();
	console.log(`Constructor test: ${testInstance.value}`);
	const chainedResult = testMethodChaining();
	console.log(`Method chaining result: ${chainedResult}`);
	const voidResult = testVoidResult();
	console.log(`Void Result test: ${voidResult}`);
	const valueResult = testValueResult();
	console.log(`Value Result test: ${valueResult}`);
	const chainResult = testResultChain();
	console.log(`Result chain test: ${chainResult}`);
	let finalTest = TestClass.make(1);
	TestClass.increment(TestClass.multiply(TestClass.increment(finalTest), 10));
	console.log(`Final chaining test: ${finalTest.value}`);
}
