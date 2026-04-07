export namespace simpleDebug {
	export function testSingleVariable(): undefined {
		const userName = "Alice";
		(() => {
			console.log(`Name: ${userName}`);
		})();
	}
	export function testPrecision(): undefined {
		const price = 99.99;
		(() => {
			console.log(`Price: $${price}`);
		})();
	}
	export function testTwoVariables(): undefined {
		const firstName = "John";
		const lastName = "Doe";
		(() => {
			console.log(`User: ${firstName} ${lastName}`);
		})();
	}
	export interface SimpleStruct {
		fieldName: string;
	}
	export namespace SimpleStruct {
		export function getName(self: SimpleStruct): string {
			return structuredClone(self.fieldName);
		}
	}
	export function testFieldAccess(): undefined {
		const obj = {
			fieldName: "test",
		} as SimpleStruct;
		(() => {
			console.log(`Field: ${obj.fieldName}`);
		})();
	}
	export function testMethodCall(): undefined {
		const obj = {
			fieldName: "test",
		} as SimpleStruct;
		(() => {
			console.log(`Method: ${SimpleStruct.get_name(obj)}`);
		})();
	}
	export function main(): undefined {
		testSingleVariable();
		testPrecision();
		testTwoVariables();
		testFieldAccess();
		testMethodCall();
	}
}
