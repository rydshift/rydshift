# Rydshift Parity Test Results

Generated: 2025-12-03T21:41:09.780Z

## Summary

| Metric | Value |
|--------|-------|
| Mode | JavaScript Only |
| Total Tests | 136 |
| Passed | 112 ✅ |
| Failed | 24 ❌ |
| Skipped | 13 ⏭️ |
| Pass Rate | 82.4% |

## Module Results

| Module | Total | Passed | Failed | Skipped | Status |
|--------|-------|--------|--------|---------|--------|
| mathematical_operations | 29 | 29 | 0 | 0 | ✅ Pass |
| option_types | 15 | 10 | 5 | 0 | ⚠️ Partial |
| result_types | 14 | 14 | 0 | 7 | ✅ Pass |
| match_expressions | 18 | 16 | 2 | 0 | ⚠️ Partial |
| shadowing_test | 10 | 10 | 0 | 4 | ✅ Pass |
| console_test | 8 | 0 | 8 | 0 | ❌ Fail |
| advanced_features | 20 | 16 | 4 | 1 | ⚠️ Partial |
| closure_types_test | 3 | 1 | 2 | 1 | ⚠️ Partial |
| parameter_destructuring | 5 | 5 | 0 | 0 | ✅ Pass |
| simple_functions | 10 | 9 | 1 | 0 | ⚠️ Partial |
| test_macros | 4 | 2 | 2 | 0 | ⚠️ Partial |

## Detailed Failure Report

### option_types

<details>
<summary>5 failed test(s)</summary>

#### ❌ basic_if_let_some_value

| Field | Value |
|-------|-------|
| Rust | `Got number: 42` |
| JavaScript | `undefined` |
| Error | Expected: Got number: 42
Actual:   undefined |

#### ❌ match_option_simple_some

| Field | Value |
|-------|-------|
| Rust | `Text: hello` |
| JavaScript | `undefined` |
| Error | Expected: Text: hello
Actual:   undefined |

#### ❌ option_tuple_some

| Field | Value |
|-------|-------|
| Rust | `Pair: 42 and hello` |
| JavaScript | `undefined` |
| Error | Expected: Pair: 42 and hello
Actual:   undefined |

#### ❌ if_let_chain_both

| Field | Value |
|-------|-------|
| Rust | `Both: 10 and world` |
| JavaScript | `undefined` |
| Error | Expected: Both: 10 and world
Actual:   undefined |

#### ❌ if_let_chain_first_only

| Field | Value |
|-------|-------|
| Rust | `Only number: 10` |
| JavaScript | `undefined` |
| Error | Expected: Only number: 10
Actual:   undefined |

</details>

### match_expressions

<details>
<summary>2 failed test(s)</summary>

#### ❌ enum_match_rgb

| Field | Value |
|-------|-------|
| Rust | `rgb\(255, 128, 64\)` |
| JavaScript | `undefined` |
| Error | Expected: rgb\(255, 128, 64\)
Actual:   undefined |

#### ❌ enum_match_named

| Field | Value |
|-------|-------|
| Rust | `named: crimson` |
| JavaScript | `undefined` |
| Error | Expected: named: crimson
Actual:   undefined |

</details>

### console_test

<details>
<summary>8 failed test(s)</summary>

#### ❌ basic_println

| Field | Value |
|-------|-------|
| Rust | `\{"stdout":\["","Hello, world\!","This is a simple message"\],"stderr":\[\]\}` |
| JavaScript | `\{"stdout":\[\],"stderr":\[\]\}` |
| Error | Console output mismatch |

#### ❌ println_with_variables

| Field | Value |
|-------|-------|
| Rust | `\{"stdout":\["Name: Alice","Age: 30","Score: 95\.5","User Alice is 30 years old with score 95\.5"\],"stderr":\[\]\}` |
| JavaScript | `\{"stdout":\[\],"stderr":\[\]\}` |
| Error | Console output mismatch |

#### ❌ println_with_expressions

| Field | Value |
|-------|-------|
| Rust | `\{"stdout":\["x \+ y = 30","x \* y = 200","Result: y is greater"\],"stderr":\[\]\}` |
| JavaScript | `\{"stdout":\[\],"stderr":\[\]\}` |
| Error | Console output mismatch |

#### ❌ print_without_newline

| Field | Value |
|-------|-------|
| Rust | `\{"stdout":\["This is ","printed ","without newlines"\],"stderr":\[\]\}` |
| JavaScript | `\{"stdout":\[\],"stderr":\[\]\}` |
| Error | Console output mismatch |

#### ❌ eprintln_error_output

| Field | Value |
|-------|-------|
| Rust | `\{"stdout":\[\],"stderr":\["This is an error message","Error code: 404","Failed to process: user\_data\.json"\]\}` |
| JavaScript | `\{"stdout":\[\],"stderr":\[\]\}` |
| Error | Console output mismatch |

#### ❌ complex_formatting

| Field | Value |
|-------|-------|
| Rust | `\{"stdout":\["User Profile:","  ID: 12345","  Name: Bob","  Active: true","  Balance: $1250\.75"\],"stderr":\[\]\}` |
| JavaScript | `\{"stdout":\[\],"stderr":\[\]\}` |
| Error | Console output mismatch |

#### ❌ println_with_structs

| Field | Value |
|-------|-------|
| Rust | `\{"stdout":\["User: Charlie \(25\) \- charlie@example\.com"\],"stderr":\[\]\}` |
| JavaScript | `\{"stdout":\[\],"stderr":\[\]\}` |
| Error | Console output mismatch |

#### ❌ debug_output

| Field | Value |
|-------|-------|
| Rust | `\{"stdout":\["Point: 10,20","Maybe value: 42","Result: \[object Object\]"\],"stderr":\[\]\}` |
| JavaScript | `\{"stdout":\[\],"stderr":\[\]\}` |
| Error | Console output mismatch |

</details>

### advanced_features

<details>
<summary>4 failed test(s)</summary>

#### ❌ point_methods

| Field | Value |
|-------|-------|
| Rust | `5` |
| JavaScript | `error` |
| Error | Point\.distance\_from\_origin is not a function\. \(In 'Point\.distance\_from\_origin\(p\)', 'Point\.distance\_from\_origin' is undefined\) |

#### ❌ process_message_move

| Field | Value |
|-------|-------|
| Rust | `Move to \(10, 20\)` |
| JavaScript | `undefined` |
| Error | Expected: Move to \(10, 20\)
Actual:   undefined |

#### ❌ process_message_write

| Field | Value |
|-------|-------|
| Rust | `Write: Hello World` |
| JavaScript | `undefined` |
| Error | Expected: Write: Hello World
Actual:   undefined |

#### ❌ process_message_color

| Field | Value |
|-------|-------|
| Rust | `Color: rgb\(255, 128, 64\)` |
| JavaScript | `undefined` |
| Error | Expected: Color: rgb\(255, 128, 64\)
Actual:   undefined |

</details>

### closure_types_test

<details>
<summary>2 failed test(s)</summary>

#### ❌ closure_in_iterator

| Field | Value |
|-------|-------|
| Rust | `undefined` |
| JavaScript | `error` |
| Error | undefined is not an object \(evaluating '\(void 0\)\.map'\) |

#### ❌ filter_closure

| Field | Value |
|-------|-------|
| Rust | `undefined` |
| JavaScript | `error` |
| Error | undefined is not an object \(evaluating '\(void 0\)\.filter'\) |

</details>

### simple_functions

<details>
<summary>1 failed test(s)</summary>

#### ❌ get_user_display_name

| Field | Value |
|-------|-------|
| Rust | `John Doe` |
| JavaScript | `undefined` |
| Error | Expected: John Doe
Actual:   undefined |

</details>

### test_macros

<details>
<summary>2 failed test(s)</summary>

#### ❌ test_panic_macros

| Field | Value |
|-------|-------|
| Rust | `panic` |
| JavaScript | `undefined` |
| Error | Expected panic but function succeeded |

#### ❌ test_assert_macros_failing

| Field | Value |
|-------|-------|
| Rust | `panic` |
| JavaScript | `undefined` |
| Error | Expected panic but function succeeded |

</details>

## Passing Modules

- ✅ **mathematical_operations**: 29 tests passed
- ✅ **result_types**: 7 tests passed (7 skipped)
- ✅ **shadowing_test**: 6 tests passed (4 skipped)
- ✅ **parameter_destructuring**: 5 tests passed

---

*Report generated by Rydshift Parity Test Runner*
