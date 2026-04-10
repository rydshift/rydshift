import { Option, Vec } from "@mirror/typescript";
export namespace assignmentOperations {
	export function testAssignmentOperators(
		counterValue: number,
		incrementAmount: number,
	): number {
		let totalScore = 0;
		let bonusPoints = 10;
		let _multiplier_rate = 1.5;
		let remainingLives = 3;
		totalScore += incrementAmount;
		bonusPoints -= 2;
		counterValue *= 3;
		remainingLives /= 2;
		totalScore %= 100;
		totalScore += bonusPoints * 2 + incrementAmount;
		MultiplierRate *= counterValue / 10.0;
		const _unused_bonus = bonusPoints - (remainingLives + 1) * 2;
		return totalScore;
	}
	export function calculateComplexMath(
		baseValue: number,
		powerFactor: number,
		adjustmentRate: number,
	): number {
		const calculationStep = powerFactor * 2.0;
		let resultValue = (baseValue + calculationStep) * adjustmentRate;
		resultValue += (Math.sqrt(powerFactor) * baseValue) / 3.0;
		resultValue -= (adjustmentRate ** 2 + calculationStep) / 2.0;
		const integerPart = resultValue;
		const fractionalPart = resultValue - integerPart;
		const finalAdjustment = integerPart * 0.1 + fractionalPart * 2.0;
		resultValue += finalAdjustment;
		return resultValue;
	}
	export interface CalculationState {
		currentValue: number;
		operationCount: number;
		isActive: boolean;
		lastResult: number | null;
	}
	export namespace CalculationState {
		export function newInstance(initialValue: number): CalculationState {
			return {
				currentValue: initialValue,
				operationCount: 0,
				isActive: true,
				lastResult: null,
			} as CalculationState;
		}
		export function performCalculation(
			self: CalculationState,
			inputValue: number,
			operationType: number,
		): number {
			self.operationCount += 1;
			const previousValue = self.currentValue;
			(() => {
				switch (operationType) {
					case 1: {
						return (() => {
							self.currentValue += inputValue;
							self.currentValue *= 1.1;
						})();
					}
					case 2: {
						return (() => {
							self.currentValue -= inputValue;
							self.currentValue /= 1.05;
						})();
					}
					case 3: {
						return (() => {
							self.currentValue *= inputValue;
							const bonusFactor = self.operationCount / 10.0;
							self.currentValue += bonusFactor;
						})();
					}
					case 4: {
						return inputValue !== 0.0
							? (() => {
									self.currentValue /= inputValue;
									self.currentValue -= 0.1;
								})()
							: undefined;
					}
					default: {
						return (() => {
							const tempResult = (previousValue + inputValue) / 2.0;
							self.currentValue = tempResult * 0.9 + self.operationCount * 0.01;
						})();
					}
				}
			})();
			self.lastResult = previousValue;
			return self.currentValue;
		}
		export function applyPercentageChange(
			self: CalculationState,
			percentageValue: number,
		): undefined {
			const changeAmount = (self.currentValue * percentageValue) / 100.0;
			self.currentValue += changeAmount;
			self.currentValue > 1000.0
				? (() => {
						self.currentValue *= 0.95;
					})()
				: self.currentValue < 10.0
					? (() => {
							self.currentValue += 5.0;
						})()
					: undefined;
		}
		export function getWeightedAverage(
			self: CalculationState,
			otherValues: Vec<number>,
			weightFactors: Vec<number>,
		): number {
			let totalWeighted = 0.0;
			let totalWeights = 0.0;
			(() => {
				for (const [i, value] of otherValues.map(
					(__v, __i) => [__i, __v] as const,
				)) {
					i < weightFactors.length
						? (() => {
								const weight = weightFactors[i];
								totalWeighted += value * weight;
								totalWeights += weight;
							})()
						: undefined;
				}
			})();
			totalWeighted += self.currentValue * 2.0;
			totalWeights += 2.0;
			return totalWeights > 0.0
				? totalWeighted / totalWeights
				: self.currentValue;
		}
	}
	export function processArrayOperations(
		inputNumbers: Vec<number>,
		scaleFactor: number,
	): Vec<number> {
		let resultList = Vec.new<number>();
		let runningTotal = 0.0;
		(() => {
			for (const currentNumber of inputNumbers) {
				const scaledValue = currentNumber * scaleFactor;
				runningTotal += scaledValue;
				const processedValue = (scaledValue + runningTotal) / 2.0;
				const finalValue = processedValue * 1.1 + currentNumber * 0.01;
				resultList.push(finalValue);
			}
		})();
		return resultList;
	}
	export function demonstrateTypeCasting(
		integerValue: number,
		floatValue: number,
		stringValue: string,
	): string {
		const intToFloat = integerValue;
		const floatToInt = floatValue;
		const calculationResult = (intToFloat + floatValue) * 2.0;
		const mixedCalculation = integerValue + floatToInt / 3.0;
		const percentageValue = (mixedCalculation / calculationResult) * 100.0;
		return `Original: ${integerValue}, Calculated: ${calculationResult}, Percentage: ${percentageValue}%, String: ${stringValue}`;
	}
	export function main(): undefined {
		let calcState = CalculationState.new_instance(100.0);
		const result1 = testAssignmentOperators(5, 10);
		(() => {
			console.log(`Assignment test result: ${result1}`);
		})();
		const result2 = calculateComplexMath(50.0, 3.0, 1.2);
		(() => {
			console.log(`Complex math result: ${result2}`);
		})();
		const calcResult = CalculationState.perform_calculation(calcState, 25.0, 1);
		CalculationState.apply_percentage_change(calcState, 15.0);
		(() => {
			console.log(`Calculation state result: ${calcResult}`);
		})();
		const numbers = undefined;
		const processed = processArrayOperations(numbers, 2.5);
		(() => {
			console.log(
				`Processed array: ${Array.isArray(processed) ? processed.join(",") : processed}`,
			);
		})();
		const castResult = demonstrateTypeCasting(42, 3.4, "test");
		(() => {
			console.log(`Type casting result: ${castResult}`);
		})();
	}
}
