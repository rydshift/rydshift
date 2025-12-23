export namespace debugMacro {
	export interface TestStruct {
		fieldName: string;
		numberValue: number;
		isEnabled: boolean;
	}
	export namespace TestStruct {
		export function getFieldName(self: TestStruct): string {
			return structuredClone(self.fieldName);
		}
		export function getNumber(self: TestStruct): number {
			return self.numberValue;
		}
	}
	export function testSimpleVariables(): undefined {
		const userName = "Alice";
		const userAge = 30;
		const accountBalance = 150.75;
		(() => {
			console.log(`Name: ${userName}`);
		})();
		(() => {
			console.log(`Age: ${userAge}`);
		})();
		(() => {
			console.log(`Balance: ${accountBalance}`);
		})();
	}
	export function testPrecisionFormatting(): undefined {
		const priceValue = 99.99;
		const taxRate = 0.08;
		(() => {
			console.log(`Price: $${priceValue}`);
		})();
		(() => {
			console.log(`Tax: ${taxRate}%`);
		})();
	}
	export function testStructFields(): undefined {
		const testObj = {
			fieldName: "test",
			numberValue: 42,
			isEnabled: true,
		} as TestStruct;
		(() => {
			console.log(`Field: ${testObj.fieldName}`);
		})();
		(() => {
			console.log(`Number: ${testObj.numberValue}`);
		})();
		(() => {
			console.log(`Enabled: ${testObj.isEnabled}`);
		})();
	}
	export function testMethodCalls(): undefined {
		const testObj = {
			fieldName: "test",
			numberValue: 42,
			isEnabled: true,
		} as TestStruct;
		(() => {
			console.log(`Name: ${TestStruct.get_field_name(testObj)}`);
		})();
		(() => {
			console.log(`Number: ${TestStruct.get_number(testObj)}`);
		})();
	}
	export function testMultipleArgs(): undefined {
		const firstName = "John";
		const lastName = "Doe";
		const userId = 123;
		(() => {
			console.log(`User: ${firstName} ${lastName} (ID: ${userId})`);
		})();
	}
	export function main(): undefined {
		testSimpleVariables();
		testPrecisionFormatting();
		testStructFields();
		testMethodCalls();
		testMultipleArgs();
	}
}
