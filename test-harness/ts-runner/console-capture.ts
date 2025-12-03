/**
 * Console Capture Utility
 *
 * Intercepts console.log, console.error, and console.warn calls
 * to capture output for testing println!, eprintln!, and print! macros.
 */

export interface CapturedOutput {
	stdout: string[];
	stderr: string[];
}

export class ConsoleCapture {
	private stdout: string[] = [];
	private stderr: string[] = [];
	private originalLog: typeof console.log;
	private originalError: typeof console.error;
	private originalWarn: typeof console.warn;
	private isCapturing = false;

	constructor() {
		this.originalLog = console.log.bind(console);
		this.originalError = console.error.bind(console);
		this.originalWarn = console.warn.bind(console);
	}

	/**
	 * Start capturing console output.
	 * Clears any previously captured output.
	 */
	start(): void {
		if (this.isCapturing) {
			return;
		}

		this.stdout = [];
		this.stderr = [];
		this.isCapturing = true;

		console.log = (...args: unknown[]) => {
			const message = this.formatMessage(args);
			this.stdout.push(message);
		};

		console.error = (...args: unknown[]) => {
			const message = this.formatMessage(args);
			this.stderr.push(message);
		};

		console.warn = (...args: unknown[]) => {
			const message = this.formatMessage(args);
			this.stderr.push(message);
		};
	}

	/**
	 * Stop capturing and restore original console methods.
	 * @returns The captured stdout and stderr arrays.
	 */
	stop(): CapturedOutput {
		if (!this.isCapturing) {
			return { stdout: [], stderr: [] };
		}

		console.log = this.originalLog;
		console.error = this.originalError;
		console.warn = this.originalWarn;
		this.isCapturing = false;

		return {
			stdout: [...this.stdout],
			stderr: [...this.stderr],
		};
	}

	/**
	 * Get the currently captured stdout without stopping capture.
	 */
	getStdout(): string[] {
		return [...this.stdout];
	}

	/**
	 * Get the currently captured stderr without stopping capture.
	 */
	getStderr(): string[] {
		return [...this.stderr];
	}

	/**
	 * Clear captured output without stopping capture.
	 */
	clear(): void {
		this.stdout = [];
		this.stderr = [];
	}

	/**
	 * Check if currently capturing.
	 */
	isActive(): boolean {
		return this.isCapturing;
	}

	/**
	 * Format console arguments into a string.
	 * Handles objects, arrays, and primitives.
	 */
	private formatMessage(args: unknown[]): string {
		return args
			.map((arg) => {
				if (arg === null) return "null";
				if (arg === undefined) return "undefined";
				if (typeof arg === "object") {
					try {
						return JSON.stringify(arg);
					} catch {
						return String(arg);
					}
				}
				return String(arg);
			})
			.join(" ");
	}
}

/**
 * Global singleton instance for convenience.
 */
export const consoleCapture = new ConsoleCapture();

/**
 * Utility function to run a function with console capture.
 * @param fn The function to run with capture.
 * @returns The function result and captured output.
 */
export async function withConsoleCapture<T>(
	fn: () => T | Promise<T>,
): Promise<{ result: T; output: CapturedOutput }> {
	const capture = new ConsoleCapture();
	capture.start();

	try {
		const result = await fn();
		const output = capture.stop();
		return { result, output };
	} catch (error) {
		capture.stop();
		throw error;
	}
}
