import { Vec } from "@mirror/typescript";
export namespace simpleFunctions {
	export function addTwoNumbers(
		firstNumber: number,
		secondNumber: number,
	): number {
		return firstNumber + secondNumber;
	}
	export function calculateDiscountPrice(
		originalPrice: number,
		discountRate: number,
	): number {
		const discountAmount = originalPrice * discountRate;
		return originalPrice - discountAmount;
	}
	export function getUserDisplayName(
		firstName: string,
		lastName: string,
	): string {
		const fullName = `${firstName} ${lastName}`;
		return fullName;
	}
	export function validateEmailFormat(emailAddress: string): boolean {
		const hasAtSymbol = emailAddress.includes("@");
		const hasDot = emailAddress.includes(".");
		return hasAtSymbol && hasDot;
	}
	export function processListItems(inputList: Vec<string>): Vec<string> {
		let processedItems = Vec.new<string>();
		(() => {
			for (const currentItem of inputList) {
				const trimmedItem = currentItem.trim();
				!(trimmedItem.length === 0)
					? (() => {
							processedItems.push(trimmedItem);
						})()
					: undefined;
			}
		})();
		return processedItems;
	}
	export function convertTemperatureUnits(celsiusTemp: number): number {
		return (celsiusTemp * 9.0) / 5.0 + 32.0;
	}
}
