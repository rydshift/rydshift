import { Vec } from "@mirror/typescript";
export function testBasicIfLetOk(
	result:
		| {
				readonly ok: true;
				value: number;
		  }
		| {
				readonly ok: false;
				error: string;
		  },
): string {
	return result.ok === true
		? (() => {
				const value = result;
				return `Success: ${value}`;
			})()
		: "Failed";
}
export function testBasicIfLetErr(
	result:
		| {
				readonly ok: true;
				value: number;
		  }
		| {
				readonly ok: false;
				error: string;
		  },
): string {
	return result.ok === false
		? (() => {
				const error = result;
				return `Error: ${error}`;
			})()
		: "Success";
}
export function testMatchResultSimple(
	result:
		| {
				readonly ok: true;
				value: string;
		  }
		| {
				readonly ok: false;
				error: string;
		  },
): string {
	return (() => {
		const __match = result;
		switch (__match.ok) {
			case true: {
				const data = __match;
				return `Got data: ${data}`;
			}
			case false: {
				const error = __match;
				return `Got error: ${error}`;
			}
		}
	})();
}
export function testMatchResultWithGuards(
	result:
		| {
				readonly ok: true;
				value: number;
		  }
		| {
				readonly ok: false;
				error: string;
		  },
): string {
	return (() => {
		const __match = result;
		switch (__match.ok) {
			case true: {
				const n = __match;
				if (n > 100) {
					return "Large success";
				}
				if (n > 0) {
					return "Small success";
				}
				return `Zero or negative success: ${n}`;
			}
			case false: {
				const e = __match;
				if (e.includes("critical")) {
					return "Critical error";
				}
				return `Regular error: ${e}`;
			}
		}
	})();
}
export function testNestedResult(
	result:
		| {
				readonly ok: true;
				value:
					| {
							readonly ok: true;
							value: number;
					  }
					| {
							readonly ok: false;
							error: string;
					  };
		  }
		| {
				readonly ok: false;
				error: string;
		  },
): string {
	return (() => {
		const __match = result;
		switch (__match.ok) {
			case true: {
				const value = __match;
				return `Nested success: ${value}`;
				return `Inner error: ${innerError}`;
			}
			case false: {
				const outerError = __match;
				return `Outer error: ${outerError}`;
			}
		}
	})();
}
export function testResultWithTuple(
	result:
		| {
				readonly ok: true;
				value: [number, string];
		  }
		| {
				readonly ok: false;
				error: number;
		  },
): string {
	return (() => {
		const __match = result;
		switch (__match.ok) {
			case true: {
				const [number, text] = __match;
				return `Success: ${number} and ${text}`;
			}
			case false: {
				const code = __match;
				return `Error code: ${code}`;
			}
		}
	})();
}
export function testResultWithStruct(
	result:
		| {
				readonly ok: true;
				value: User;
		  }
		| {
				readonly ok: false;
				error: string;
		  },
): string {
	return (() => {
		const __match = result;
		switch (__match.ok) {
			case true: {
				const { name, age } = __match;
				return `User: ${name} (${age})`;
			}
			case false: {
				const error = __match;
				return `Failed to get user: ${error}`;
			}
		}
	})();
}
export interface User {
	name: string;
	age: number;
}
export function testResultChainIfLet(
	first:
		| {
				readonly ok: true;
				value: number;
		  }
		| {
				readonly ok: false;
				error: string;
		  },
	second:
		| {
				readonly ok: true;
				value: string;
		  }
		| {
				readonly ok: false;
				error: string;
		  },
): string {
	return first.ok === true
		? (() => {
				const num = first;
				return second.ok === true
					? (() => {
							const text = second;
							return `Both ok: ${num} and ${text}`;
						})()
					: `First ok: ${num}`;
			})()
		: "First failed";
}
export function testResultParameterDestructuringOk(
	result:
		| {
				readonly ok: true;
				value: number;
		  }
		| {
				readonly ok: false;
				error: string;
		  },
): number {
	return (() => {
		const __match = result;
		switch (__match.ok) {
			case true: {
				const value = __match;
				return value * 2;
			}
			case false: {
				return 0;
			}
		}
	})();
}
export function testResultParameterDestructuringErr(
	result:
		| {
				readonly ok: true;
				value: number;
		  }
		| {
				readonly ok: false;
				error: string;
		  },
): string {
	return (() => {
		const __match = result;
		switch (__match.ok) {
			case true: {
				return "Success";
			}
			case false: {
				const error = __match;
				return `Error was: ${error}`;
			}
		}
	})();
}
export function testResultUnwrapOr(
	result:
		| {
				readonly ok: true;
				value: number;
		  }
		| {
				readonly ok: false;
				error: string;
		  },
): number {
	return result.unwrapOrDefault();
}
export function testResultMapLike(
	result:
		| {
				readonly ok: true;
				value: string;
		  }
		| {
				readonly ok: false;
				error: string;
		  },
):
	| {
			readonly ok: true;
			value: number;
	  }
	| {
			readonly ok: false;
			error: string;
	  } {
	return (() => {
		const __match = result;
		switch (__match.ok) {
			case true: {
				const s = __match;
				return {
					ok: true,
					value: s.length,
				} as const;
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
export function testResultAndThenLike(
	result:
		| {
				readonly ok: true;
				value: number;
		  }
		| {
				readonly ok: false;
				error: string;
		  },
):
	| {
			readonly ok: true;
			value: string;
	  }
	| {
			readonly ok: false;
			error: string;
	  } {
	return (() => {
		const __match = result;
		switch (__match.ok) {
			case true: {
				const n = __match;
				if (n > 0) {
					return {
						ok: true,
						value: `Positive: ${n}`,
					} as const;
				}
				return {
					ok: false,
					error: "Non-positive number",
				} as const;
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
export function testResultWithOption(
	result:
		| {
				readonly ok: true;
				value: number | null;
		  }
		| {
				readonly ok: false;
				error: string;
		  },
): string {
	return (() => {
		const __match = result;
		switch (__match.ok) {
			case true: {
				const value = __match;
				return `Got value: ${value}`;
				return "Got None";
			}
			case false: {
				const error = __match;
				return `Error: ${error}`;
			}
		}
	})();
}
export function testMultipleResultMatch(
	first:
		| {
				readonly ok: true;
				value: number;
		  }
		| {
				readonly ok: false;
				error: string;
		  },
	second:
		| {
				readonly ok: true;
				value: number;
		  }
		| {
				readonly ok: false;
				error: string;
		  },
): string {
	return (() => {
		const __match = [first, second];
		if (__match.length === 2) {
			const [a, b] = __match;
			return `Both ok: ${a} and ${b}`;
		}
		if (__match.length === 2) {
			const [a, e] = __match;
			return `First ok: ${a}, second error: ${e}`;
		}
		if (__match.length === 2) {
			const [e, b] = __match;
			return `First error: ${e}, second ok: ${b}`;
		}
		if (__match.length === 2) {
			const [e1, e2] = __match;
			return `Both errors: ${e1} and ${e2}`;
		}
	})();
}
export function testResultIsOkErr(
	result:
		| {
				readonly ok: true;
				value: number;
		  }
		| {
				readonly ok: false;
				error: string;
		  },
): [boolean, boolean] {
	const isOk = result.isOk();
	const isErr = result.isErr();
	return [isOk, isErr];
}
export function testResultEarlyReturn(values: Vec<number>):
	| {
			readonly ok: true;
			value: number;
	  }
	| {
			readonly ok: false;
			error: string;
	  } {
	(() => {
		for (const value of values) {
			value < 0
				? (() => {
						return {
							ok: false,
							error: "Negative value found",
						} as const;
					})()
				: undefined;
		}
	})();
	return {
		ok: true,
		value: values.asSlice().reduce((__a, __b) => __a + __b, 0),
	} as const;
}
export function testResultQuestionMarkLike(
	first:
		| {
				readonly ok: true;
				value: number;
		  }
		| {
				readonly ok: false;
				error: string;
		  },
	second:
		| {
				readonly ok: true;
				value: number;
		  }
		| {
				readonly ok: false;
				error: string;
		  },
):
	| {
			readonly ok: true;
			value: number;
	  }
	| {
			readonly ok: false;
			error: string;
	  } {
	const __try = first;
	if (!__try.ok) return __try;
	const a = __try.value;
	const __try = second;
	if (!__try.ok) return __try;
	const b = __try.value;
	return {
		ok: true,
		value: a + b,
	} as const;
}
export function testResultWithCustomTypes(
	result:
		| {
				readonly ok: true;
				value: SuccessData;
		  }
		| {
				readonly ok: false;
				error: ErrorData;
		  },
): string {
	return (() => {
		const __match = result;
		switch (__match.ok) {
			case true: {
				const { value, message } = __match;
				return `Success: ${value} (${message})`;
			}
			case false: {
				const { code, description } = __match;
				return `Error ${code}: ${description}`;
			}
		}
	})();
}
export interface SuccessData {
	value: number;
	message: string;
}
export interface ErrorData {
	code: number;
	description: string;
}
export function main(): undefined {
	const okResult = {
		ok: true,
		value: 42,
	} as const;
	const errResult = {
		ok: false,
		error: "Something went wrong",
	} as const;
	console.log(`${testBasicIfLetOk(okResult)}`);
	console.log(`${testBasicIfLetErr(errResult)}`);
	console.log(
		`${testMatchResultSimple({
			ok: true,
			value: "hello",
		} as const)}`,
	);
	console.log(
		`${testMatchResultWithGuards({
			ok: true,
			value: 150,
		} as const)}`,
	);
	console.log(
		`${testNestedResult({
			ok: true,
			value: {
				ok: true,
				value: 10,
			} as const,
		} as const)}`,
	);
	console.log(
		`${testResultWithTuple({
			ok: true,
			value: [1, "world"],
		} as const)}`,
	);
}
