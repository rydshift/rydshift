// Minimal DOM glue - imports the generated Rust library
import { User, Counter, add, multiply, factorial, isEven, greet, checksum, byteAt, byteCounts } from "../generated/lib.js";

// Test runner function for e2e tests
function runTests() {
	const testCases = [
		["User.make creates user", () => User.make(1, "Test", "test@test.com").name === "Test"],
		["User.isActive returns true for new user", () => User.isActive(User.make(1, "A", "a@a.com"))],
		["Counter starts at 0", () => Counter.get(Counter.make()) === 0],
		["Counter.increment works", () => { const c = Counter.make(); Counter.increment(c); return Counter.get(c) === 1; }],
		["add(2,3) = 5", () => add(2, 3) === 5],
		["multiply(4,5) = 20", () => multiply(4, 5) === 20],
		["factorial(5) = 120", () => factorial(5) === 120],
		["isEven(4) = true", () => isEven(4)],
		["isEven(3) = false", () => !isEven(3)],
		["greet('World')", () => greet("World") === "Hello, World!"],
		["checksum('hello') in the island", () => checksum("hello") === 1335831723],
		["byteAt('abc', 1) in the island", () => byteAt("abc", 1) === 98],
	];
	let passed = 0, failed = 0;
	for (const [, fn] of testCases) {
		try { if (fn()) passed++; else failed++; } catch { failed++; }
	}
	return { passed, failed };
}

// Expose for e2e tests
window.__rydshiftTests = { User, Counter, add, multiply, factorial, isEven, greet, checksum, byteAt, byteCounts, runTests };

// State
let currentUser = null;
const counter = Counter.make();

// DOM elements
const $ = (id) => document.getElementById(id);

// User handlers
$("create-user").onclick = () => {
	const name = $("user-name").value;
	const email = $("user-email").value;
	currentUser = User.make(1, name, email);
	updateUserDisplay();
};

$("toggle-active").onclick = () => {
	if (currentUser) {
		if (User.isActive(currentUser)) {
			User.deactivate(currentUser);
		} else {
			currentUser.active = true;
		}
		updateUserDisplay();
	}
};

function updateUserDisplay() {
	if (currentUser) {
		const active = User.isActive(currentUser);
		$("user-result").textContent = `${User.displayName(currentUser)} - active: ${active}`;
	}
}

// Counter handlers
$("counter-increment").onclick = () => { Counter.increment(counter); updateCounter(); };
$("counter-decrement").onclick = () => { Counter.decrement(counter); updateCounter(); };
$("counter-add-5").onclick = () => { Counter.add(counter, 5); updateCounter(); };
$("counter-reset").onclick = () => { Counter.reset(counter); updateCounter(); };

function updateCounter() {
	$("counter-result").textContent = `Counter: ${Counter.get(counter)}`;
}

// Math handlers
$("calc-add").onclick = () => {
	const a = parseInt($("num-a").value);
	const b = parseInt($("num-b").value);
	$("math-result").textContent = `Result: ${add(a, b)}`;
};

$("calc-multiply").onclick = () => {
	const a = parseInt($("num-a").value);
	const b = parseInt($("num-b").value);
	$("math-result").textContent = `Result: ${multiply(a, b)}`;
};

$("calc-factorial").onclick = () => {
	const n = parseInt($("factorial-input").value);
	$("factorial-result").textContent = `Result: ${factorial(n)}`;
};

$("check-even").onclick = () => {
	const n = parseInt($("factorial-input").value);
	$("factorial-result").textContent = `Result: ${isEven(n) ? "Yes, even" : "No, odd"}`;
};

// Greet handler
$("greet-btn").onclick = () => {
	const name = $("greet-name").value;
	$("greet-result").textContent = greet(name);
};

// Island handlers: each calls into the crate's WebAssembly
$("island-checksum").onclick = () => {
	$("island-result").textContent = `Checksum: ${checksum($("island-text").value)}`;
};

$("island-counts").onclick = () => {
	const counts = byteCounts($("island-text").value);
	$("island-result").textContent = `Bytes: ${counts.map(([byte, count]) => `${byte}x${count}`).join(" ")}`;
};

$("island-byte").onclick = () => {
	const index = parseInt($("island-index").value);
	try {
		$("island-byte-result").textContent = `Byte: ${byteAt($("island-text").value, index)}`;
	} catch (error) {
		// A panic in the island arrives here as the panic it is.
		$("island-byte-result").textContent = `Panicked: ${error.message}`;
	}
};

// Run initial tests and display results
const tests = [
	["User.make creates user", () => User.make(1, "Test", "test@test.com").name === "Test"],
	["User.isActive returns true for new user", () => User.isActive(User.make(1, "A", "a@a.com"))],
	["Counter starts at 0", () => Counter.get(Counter.make()) === 0],
	["Counter.increment works", () => { const c = Counter.make(); Counter.increment(c); return Counter.get(c) === 1; }],
	["add(2,3) = 5", () => add(2, 3) === 5],
	["multiply(4,5) = 20", () => multiply(4, 5) === 20],
	["factorial(5) = 120", () => factorial(5) === 120],
	["isEven(4) = true", () => isEven(4)],
	["isEven(3) = false", () => !isEven(3)],
	["greet('World')", () => greet("World") === "Hello, World!"],
	["checksum('hello') in the island", () => checksum("hello") === 1335831723],
	["byteAt('abc', 1) in the island", () => byteAt("abc", 1) === 98],
];

let passed = 0, failed = 0;
const results = tests.map(([name, fn]) => {
	try {
		if (fn()) { passed++; return `passed: ${name}`; }
		else { failed++; return `failed: ${name}`; }
	} catch (e) { failed++; return `failed: ${name} - ${e.message}`; }
});

$("test-results").innerHTML = results.map(r =>
	`<div class="${r.startsWith("passed") ? "success" : "error"}">${r}</div>`
).join("") + `<div><strong>${passed} passed, ${failed} failed</strong></div>`;
