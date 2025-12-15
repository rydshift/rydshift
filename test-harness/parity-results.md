# Rydshift Parity Test Results

Generated: 2025-12-13T09:29:59.882Z

## Summary

| Metric | Value |
|--------|-------|
| Mode | Dual Execution (Rust WASM + JavaScript) |
| Total Tests | 136 |
| Passed | 31 ✅ |
| Failed | 105 ❌ |
| Skipped | 1 ⏭️ |
| Pass Rate | 22.8% |

## Module Results

| Module | Total | Passed | Failed | Skipped | Status |
|--------|-------|--------|--------|---------|--------|
| mathematical_operations | 29 | 29 | 0 | 0 | ✅ Pass |
| option_types | 15 | 0 | 15 | 0 | ❌ Fail |
| result_types | 14 | 0 | 14 | 0 | ❌ Fail |
| match_expressions | 18 | 0 | 18 | 0 | ❌ Fail |
| shadowing_test | 10 | 0 | 10 | 0 | ❌ Fail |
| console_test | 8 | 0 | 8 | 0 | ❌ Fail |
| advanced_features | 20 | 0 | 20 | 0 | ❌ Fail |
| closure_types_test | 3 | 1 | 2 | 1 | ⚠️ Partial |
| parameter_destructuring | 5 | 0 | 5 | 0 | ❌ Fail |
| simple_functions | 10 | 0 | 10 | 0 | ❌ Fail |
| test_macros | 4 | 1 | 3 | 0 | ⚠️ Partial |

## Detailed Failure Report

### option_types

<details>
<summary>15 failed test(s)</summary>

#### ❌ basic_if_let_some_value

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js' |

#### ❌ basic_if_let_some_none

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js' |

#### ❌ basic_if_let_none_with_none

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js' |

#### ❌ basic_if_let_none_with_some

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js' |

#### ❌ match_option_simple_some

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js' |

#### ❌ match_option_simple_none

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js' |

#### ❌ option_tuple_some

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js' |

#### ❌ option_tuple_none

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js' |

#### ❌ if_let_chain_both

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js' |

#### ❌ if_let_chain_first_only

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js' |

#### ❌ if_let_chain_neither

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js' |

#### ❌ option_param_destructure_some

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js' |

#### ❌ option_param_destructure_none

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js' |

#### ❌ option_is_some_none_with_some

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js' |

#### ❌ option_is_some_none_with_none

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/option\_types/output\.js' |

</details>

### result_types

<details>
<summary>14 failed test(s)</summary>

#### ❌ basic_if_let_ok_success

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js' |

#### ❌ basic_if_let_ok_error

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js' |

#### ❌ basic_if_let_err_error

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js' |

#### ❌ basic_if_let_err_success

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js' |

#### ❌ match_result_simple_ok

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js' |

#### ❌ match_result_simple_err

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js' |

#### ❌ result_chain_both_ok

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js' |

#### ❌ result_chain_first_ok

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js' |

#### ❌ result_chain_first_failed

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js' |

#### ❌ result_param_destructure_ok

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js' |

#### ❌ result_param_destructure_err

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js' |

#### ❌ result_question_mark_both_ok

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js' |

#### ❌ result_question_mark_first_err

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js' |

#### ❌ result_question_mark_second_err

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/result\_types/output\.js' |

</details>

### match_expressions

<details>
<summary>18 failed test(s)</summary>

#### ❌ basic_match_zero

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js' |

#### ❌ basic_match_one

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js' |

#### ❌ basic_match_two

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js' |

#### ❌ basic_match_other

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js' |

#### ❌ enum_match_red

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js' |

#### ❌ enum_match_green

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js' |

#### ❌ enum_match_blue

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js' |

#### ❌ enum_match_rgb

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js' |

#### ❌ enum_match_named

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js' |

#### ❌ range_match_small

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js' |

#### ❌ range_match_medium

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js' |

#### ❌ range_match_large

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js' |

#### ❌ range_match_out_of_range

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js' |

#### ❌ or_pattern_vowel_a

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js' |

#### ❌ or_pattern_vowel_e

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js' |

#### ❌ or_pattern_digit

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js' |

#### ❌ or_pattern_letter

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js' |

#### ❌ or_pattern_other

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/match\_expressions/output\.js' |

</details>

### shadowing_test

<details>
<summary>10 failed test(s)</summary>

#### ❌ basic_shadow

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/shadowing\_test/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/shadowing\_test/output\.js' |

#### ❌ type_shadow

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/shadowing\_test/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/shadowing\_test/output\.js' |

#### ❌ nested_shadow

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/shadowing\_test/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/shadowing\_test/output\.js' |

#### ❌ closure_shadow

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/shadowing\_test/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/shadowing\_test/output\.js' |

#### ❌ param_shadow_5

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/shadowing\_test/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/shadowing\_test/output\.js' |

#### ❌ param_shadow_10

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/shadowing\_test/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/shadowing\_test/output\.js' |

#### ❌ loop_shadow

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/shadowing\_test/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/shadowing\_test/output\.js' |

#### ❌ multi_shadow

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/shadowing\_test/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/shadowing\_test/output\.js' |

#### ❌ match_shadow_some

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/shadowing\_test/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/shadowing\_test/output\.js' |

#### ❌ match_shadow_none

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/shadowing\_test/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/shadowing\_test/output\.js' |

</details>

### console_test

<details>
<summary>8 failed test(s)</summary>

#### ❌ basic_println

| Field | Value |
|-------|-------|
| Rust | `null` |
| JavaScript | `\{"stdout":\["","Hello, world\!","This is a simple message"\],"stderr":\[\]\}` |
| Error | Rust: null vs JS: \{"stdout":\["","Hello, world\!","This is a simple message"\],"stderr":\[\]\} |

#### ❌ println_with_variables

| Field | Value |
|-------|-------|
| Rust | `null` |
| JavaScript | `\{"stdout":\["Name: Alice","Age: 30","Score: 95\.5","User Alice is 30 years old with score 95\.5"\],"stderr":\[\]\}` |
| Error | Rust: null vs JS: \{"stdout":\["Name: Alice","Age: 30","Score: 95\.5","User Alice is 30 years old with score 95\.5"\],"stderr":\[\]\} |

#### ❌ println_with_expressions

| Field | Value |
|-------|-------|
| Rust | `null` |
| JavaScript | `\{"stdout":\["x \+ y = 30","x \* y = 200","Result: y is greater"\],"stderr":\[\]\}` |
| Error | Rust: null vs JS: \{"stdout":\["x \+ y = 30","x \* y = 200","Result: y is greater"\],"stderr":\[\]\} |

#### ❌ print_without_newline

| Field | Value |
|-------|-------|
| Rust | `null` |
| JavaScript | `\{"stdout":\["This is ","printed ","without newlines"\],"stderr":\[\]\}` |
| Error | Rust: null vs JS: \{"stdout":\["This is ","printed ","without newlines"\],"stderr":\[\]\} |

#### ❌ eprintln_error_output

| Field | Value |
|-------|-------|
| Rust | `null` |
| JavaScript | `\{"stdout":\[\],"stderr":\["This is an error message","Error code: 404","Failed to process: user\_data\.json"\]\}` |
| Error | Rust: null vs JS: \{"stdout":\[\],"stderr":\["This is an error message","Error code: 404","Failed to process: user\_data\.json"\]\} |

#### ❌ complex_formatting

| Field | Value |
|-------|-------|
| Rust | `null` |
| JavaScript | `\{"stdout":\["User Profile:","  ID: 12345","  Name: Bob","  Active: true","  Balance: $1250\.75"\],"stderr":\[\]\}` |
| Error | Rust: null vs JS: \{"stdout":\["User Profile:","  ID: 12345","  Name: Bob","  Active: true","  Balance: $1250\.75"\],"stderr":\[\]\} |

#### ❌ println_with_structs

| Field | Value |
|-------|-------|
| Rust | `null` |
| JavaScript | `\{"stdout":\["User: Charlie \(25\) \- charlie@example\.com"\],"stderr":\[\]\}` |
| Error | Rust: null vs JS: \{"stdout":\["User: Charlie \(25\) \- charlie@example\.com"\],"stderr":\[\]\} |

#### ❌ debug_output

| Field | Value |
|-------|-------|
| Rust | `null` |
| JavaScript | `\{"stdout":\["Point: 10,20","Maybe value: 42","Result: \[object Object\]"\],"stderr":\[\]\}` |
| Error | Rust: null vs JS: \{"stdout":\["Point: 10,20","Maybe value: 42","Result: \[object Object\]"\],"stderr":\[\]\} |

</details>

### advanced_features

<details>
<summary>20 failed test(s)</summary>

#### ❌ bigint_literals

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js' |

#### ❌ bigint_arithmetic

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js' |

#### ❌ get_static_number

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js' |

#### ❌ point_methods

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js' |

#### ❌ traffic_light_duration

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js' |

#### ❌ drawable_rectangle

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js' |

#### ❌ drawable_circle

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js' |

#### ❌ process_message_quit

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js' |

#### ❌ process_message_move

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js' |

#### ❌ process_message_write

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js' |

#### ❌ process_message_color

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js' |

#### ❌ create_move_message

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js' |

#### ❌ create_color_message

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js' |

#### ❌ convert_km_to_miles

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js' |

#### ❌ distance_point_2d

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js' |

#### ❌ module_add

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js' |

#### ❌ module_multiply

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js' |

#### ❌ module_is_even_true

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js' |

#### ❌ module_is_even_false

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js' |

#### ❌ unsafe_function

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js' |

</details>

### closure_types_test

<details>
<summary>2 failed test(s)</summary>

#### ❌ closure_in_iterator

| Field | Value |
|-------|-------|
| Rust | `null` |
| JavaScript | `\{"stdout":\["2,4,6,8,10"\],"stderr":\[\]\}` |
| Error | Rust: null vs JS: \{"stdout":\["2,4,6,8,10"\],"stderr":\[\]\} |

#### ❌ filter_closure

| Field | Value |
|-------|-------|
| Rust | `null` |
| JavaScript | `\{"stdout":\["2,4"\],"stderr":\[\]\}` |
| Error | Rust: null vs JS: \{"stdout":\["2,4"\],"stderr":\[\]\} |

</details>

### parameter_destructuring

<details>
<summary>5 failed test(s)</summary>

#### ❌ tuple_params

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/parameter\_destructuring/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/parameter\_destructuring/output\.js' |

#### ❌ struct_params

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/parameter\_destructuring/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/parameter\_destructuring/output\.js' |

#### ❌ nested_tuple_params

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/parameter\_destructuring/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/parameter\_destructuring/output\.js' |

#### ❌ array_destructuring

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/parameter\_destructuring/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/parameter\_destructuring/output\.js' |

#### ❌ multiple_struct_params

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/parameter\_destructuring/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/parameter\_destructuring/output\.js' |

</details>

### simple_functions

<details>
<summary>10 failed test(s)</summary>

#### ❌ add_two_numbers

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/simple\_functions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/simple\_functions/output\.js' |

#### ❌ add_two_numbers_negative

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/simple\_functions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/simple\_functions/output\.js' |

#### ❌ calculate_discount_10_percent

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/simple\_functions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/simple\_functions/output\.js' |

#### ❌ calculate_discount_25_percent

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/simple\_functions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/simple\_functions/output\.js' |

#### ❌ get_user_display_name

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/simple\_functions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/simple\_functions/output\.js' |

#### ❌ validate_email_valid

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/simple\_functions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/simple\_functions/output\.js' |

#### ❌ validate_email_no_at

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/simple\_functions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/simple\_functions/output\.js' |

#### ❌ validate_email_no_dot

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/simple\_functions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/simple\_functions/output\.js' |

#### ❌ convert_temperature_freezing

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/simple\_functions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/simple\_functions/output\.js' |

#### ❌ convert_temperature_boiling

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/simple\_functions/output\.js'` |
| Error | Failed to load JS module: ResolveMessage: Cannot find module '@mirror/typescript' from '/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/simple\_functions/output\.js' |

</details>

### test_macros

<details>
<summary>3 failed test(s)</summary>

#### ❌ test_panic_macros

| Field | Value |
|-------|-------|
| Rust | `error: Unreachable code should not be executed \(evaluating 'wasm\.runTestFunction\(ptr0, len0, ptr1, len1, ptr2, len2\)'\)` |
| JavaScript | `This is a panic message` |
| Error | Rust: error: Unreachable code should not be executed \(evaluating 'wasm\.runTestFunction\(ptr0, len0, ptr1, len1, ptr2, len2\)'\) vs JS: This is a panic message |

#### ❌ test_assert_macros_passing

| Field | Value |
|-------|-------|
| Rust | `null` |
| JavaScript | `undefined` |
| Error | Rust: null vs JS: undefined |

#### ❌ test_assert_macros_failing

| Field | Value |
|-------|-------|
| Rust | `error: Unreachable code should not be executed \(evaluating 'wasm\.runTestFunction\(ptr0, len0, ptr1, len1, ptr2, len2\)'\)` |
| JavaScript | `x should be less than y` |
| Error | Rust: error: Unreachable code should not be executed \(evaluating 'wasm\.runTestFunction\(ptr0, len0, ptr1, len1, ptr2, len2\)'\) vs JS: x should be less than y |

</details>

## Passing Modules

- ✅ **mathematical_operations**: 29 tests passed

---

*Report generated by Rydshift Parity Test Runner*
