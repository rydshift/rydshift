# Rydshift Test Results

Generated: 2025-12-03T11:12:18.497Z

## Summary

| Metric | Value |
|--------|-------|
| Total Tests | 136 |
| Passed | 100 ✅ |
| Failed | 30 ❌ |
| Skipped | 6 ⏭️ |
| Pass Rate | 76.9% |

## Module Results

| Module | Total | Passed | Failed | Skipped | Status |
|--------|-------|--------|--------|---------|--------|
| mathematical_operations | 29 | 29 | 0 | 0 | ✅ Pass |
| option_types | 15 | 13 | 2 | 0 | ⚠️ Partial |
| result_types | 14 | 0 | 14 | 0 | ❌ Fail |
| match_expressions | 18 | 14 | 4 | 0 | ⚠️ Partial |
| shadowing_test | 10 | 5 | 1 | 4 | ⚠️ Partial |
| console_test | 8 | 8 | 0 | 0 | ✅ Pass |
| advanced_features | 20 | 18 | 1 | 1 | ⚠️ Partial |
| closure_types_test | 3 | 2 | 0 | 1 | ✅ Pass |
| parameter_destructuring | 5 | 0 | 5 | 0 | ❌ Fail |
| simple_functions | 10 | 9 | 1 | 0 | ⚠️ Partial |
| test_macros | 4 | 2 | 2 | 0 | ⚠️ Partial |

## Detailed Failure Report

### option_types

**File:** `option_types.js`

<details>
<summary>2 failed test(s)</summary>

#### ❌ match_option_simple_some

| Field | Value |
|-------|-------|
| Expected | `Text: hello` |
| Actual | `Text: "hello"` |
| Error | Expected: Text: hello Actual:   Text: "hello" |

#### ❌ if_let_chain_both

| Field | Value |
|-------|-------|
| Expected | `Both: 10 and world` |
| Actual | `Both: 10 and "world"` |
| Error | Expected: Both: 10 and world Actual:   Both: 10 and "world" |

</details>

### result_types

**File:** `result_types.js`

<details>
<summary>14 failed test(s)</summary>

#### ❌ basic_if_let_ok_success

| Field | Value |
|-------|-------|
| Expected | `Success: 42` |
| Actual | `error` |
| Error | Failed to import module: BuildMessage: "__try" has already been declared |

#### ❌ basic_if_let_ok_error

| Field | Value |
|-------|-------|
| Expected | `Failed` |
| Actual | `error` |
| Error | Failed to import module: BuildMessage: "__try" has already been declared |

#### ❌ basic_if_let_err_error

| Field | Value |
|-------|-------|
| Expected | `Error: something went wrong` |
| Actual | `error` |
| Error | Failed to import module: BuildMessage: "__try" has already been declared |

#### ❌ basic_if_let_err_success

| Field | Value |
|-------|-------|
| Expected | `Success` |
| Actual | `error` |
| Error | Failed to import module: BuildMessage: "__try" has already been declared |

#### ❌ match_result_simple_ok

| Field | Value |
|-------|-------|
| Expected | `Got data: hello` |
| Actual | `error` |
| Error | Failed to import module: BuildMessage: "__try" has already been declared |

#### ❌ match_result_simple_err

| Field | Value |
|-------|-------|
| Expected | `Got error: oops` |
| Actual | `error` |
| Error | Failed to import module: BuildMessage: "__try" has already been declared |

#### ❌ result_chain_both_ok

| Field | Value |
|-------|-------|
| Expected | `Both ok: 10 and world` |
| Actual | `error` |
| Error | Failed to import module: BuildMessage: "__try" has already been declared |

#### ❌ result_chain_first_ok

| Field | Value |
|-------|-------|
| Expected | `First ok: 10` |
| Actual | `error` |
| Error | Failed to import module: BuildMessage: "__try" has already been declared |

#### ❌ result_chain_first_failed

| Field | Value |
|-------|-------|
| Expected | `First failed` |
| Actual | `error` |
| Error | Failed to import module: BuildMessage: "__try" has already been declared |

#### ❌ result_param_destructure_ok

| Field | Value |
|-------|-------|
| Expected | `10` |
| Actual | `error` |
| Error | Failed to import module: BuildMessage: "__try" has already been declared |

#### ❌ result_param_destructure_err

| Field | Value |
|-------|-------|
| Expected | `0` |
| Actual | `error` |
| Error | Failed to import module: BuildMessage: "__try" has already been declared |

#### ❌ result_question_mark_both_ok

| Field | Value |
|-------|-------|
| Expected | `{"ok":true,"value":30}` |
| Actual | `error` |
| Error | Failed to import module: BuildMessage: "__try" has already been declared |

#### ❌ result_question_mark_first_err

| Field | Value |
|-------|-------|
| Expected | `{"ok":false,"error":"first failed"}` |
| Actual | `error` |
| Error | Failed to import module: BuildMessage: "__try" has already been declared |

#### ❌ result_question_mark_second_err

| Field | Value |
|-------|-------|
| Expected | `{"ok":false,"error":"second failed"}` |
| Actual | `error` |
| Error | Failed to import module: BuildMessage: "__try" has already been declared |

</details>

### match_expressions

**File:** `match_expressions.js`

<details>
<summary>4 failed test(s)</summary>

#### ❌ or_pattern_vowel_a

| Field | Value |
|-------|-------|
| Expected | `vowel` |
| Actual | `other` |
| Error | Expected: vowel Actual:   other |

#### ❌ or_pattern_vowel_e

| Field | Value |
|-------|-------|
| Expected | `vowel` |
| Actual | `other` |
| Error | Expected: vowel Actual:   other |

#### ❌ or_pattern_digit

| Field | Value |
|-------|-------|
| Expected | `digit` |
| Actual | `other` |
| Error | Expected: digit Actual:   other |

#### ❌ or_pattern_letter

| Field | Value |
|-------|-------|
| Expected | `letter` |
| Actual | `other` |
| Error | Expected: letter Actual:   other |

</details>

### shadowing_test

**File:** `shadowing_test.js`

<details>
<summary>1 failed test(s)</summary>

#### ❌ multi_shadow

| Field | Value |
|-------|-------|
| Expected | `11` |
| Actual | `13` |
| Error | Expected: 11 Actual:   13 |

</details>

### advanced_features

**File:** `advanced_features.js`

<details>
<summary>1 failed test(s)</summary>

#### ❌ drawable_circle

| Field | Value |
|-------|-------|
| Expected | `78.54` |
| Actual | `78.53981633974483` |
| Error | Expected: 78.54 Actual:   78.53981633974483 |

</details>

### parameter_destructuring

**File:** `parameter_destructuring.js`

<details>
<summary>5 failed test(s)</summary>

#### ❌ tuple_params

| Field | Value |
|-------|-------|
| Expected | `8` |
| Actual | `error` |
| Error | x$1 is not defined |

#### ❌ struct_params

| Field | Value |
|-------|-------|
| Expected | `30` |
| Actual | `error` |
| Error | x$2 is not defined |

#### ❌ nested_tuple_params

| Field | Value |
|-------|-------|
| Expected | `10` |
| Actual | `error` |
| Error | a$1 is not defined |

#### ❌ array_destructuring

| Field | Value |
|-------|-------|
| Expected | `60` |
| Actual | `error` |
| Error | first$1 is not defined |

#### ❌ multiple_struct_params

| Field | Value |
|-------|-------|
| Expected | `5` |
| Actual | `error` |
| Error | x2$2 is not defined |

</details>

### simple_functions

**File:** `simple_functions.js`

<details>
<summary>1 failed test(s)</summary>

#### ❌ get_user_display_name

| Field | Value |
|-------|-------|
| Expected | `John Doe` |
| Actual | `"John" "Doe"` |
| Error | Expected: John Doe Actual:   "John" "Doe" |

</details>

### test_macros

**File:** `test_macros.js`

<details>
<summary>2 failed test(s)</summary>

#### ❌ test_assert_macros_failing

| Field | Value |
|-------|-------|
| Expected | `panic` |
| Actual | `undefined` |
| Error | Expected panic but function succeeded |

#### ❌ test_dbg_macros

| Field | Value |
|-------|-------|
| Expected | `42` |
| Actual | `84` |
| Error | Expected: 42 Actual:   84 |

</details>

## Passing Modules

- ✅ **mathematical_operations**: 29 tests passed
- ✅ **console_test**: 8 tests passed
- ✅ **closure_types_test**: 2 tests passed (1 skipped)

## Skipped Tests

| Module | Test | Reason |
|--------|------|--------|
| shadowing_test | type_shadow | Generated code adds Result object instead of parsed value |
| shadowing_test | closure_shadow | Generated code has undefined + x$1 bug |
| shadowing_test | match_shadow_some | Generated code has scoping issue with x$1 reference in None branch |
| shadowing_test | match_shadow_none | Generated code has scoping issue - x$1 not in scope |
| advanced_features | get_static_number | Static variable not properly initialized in generated code |
| closure_types_test | closure_with_explicit_types | Generated code returns undefined instead of calling the closure |

## Test Categories

| Category | Description |
|----------|-------------|
| mathematical_operations | Basic arithmetic, math functions |
| option_types | Option<T> handling (Some/None) |
| result_types | Result<T, E> handling (Ok/Err) |
| match_expressions | Pattern matching, guards, ranges |
| shadowing_test | Variable shadowing semantics |
| console_test | println!/eprintln! output |
| advanced_features | BigInt, statics, traits, enums |

---

*Report generated by Rydshift Test Harness*
