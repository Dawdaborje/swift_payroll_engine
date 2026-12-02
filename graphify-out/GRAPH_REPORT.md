# Graph Report - swift_payroll_engine  (2026-11-27)

## Corpus Check
- 74 files · ~109,956 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 12 file(s) not represented in the graph (top: (none) 8, .pyi 1, .typed 1)

## Summary
- 818 nodes · 1910 edges · 39 communities (36 shown, 3 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 87 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Docs, Bindings and Releases
- Expression Unit Tests
- Rule Packs
- Expression AST Nodes
- Python Package Wrapper
- Engine Unit Tests
- Stress Harness and Oracle
- Engine Property Tests
- JS Wasm Binding
- Exact Decimal Arithmetic
- Rounding Modes
- Builtin Functions
- Engine Errors and Inputs
- Evaluation Environment
- Binary Operators
- Expression Errors
- Expression Analysis
- JSON Values and Payslip Lines
- Component Builder
- Component Error Kinds
- CI Lint and MSRV Steps
- Structure Compilation
- CLI Entry Point
- CI Action Inputs
- Structure Conversion
- Input Specs
- Compiled Structure and Warnings
- CI Audit and Kani Jobs
- CI Job List
- Wasm Benchmark
- CI Triggers and Env
- CI Binding Jobs
- CI Test Matrix
- JS Binding Tests
- Crate Manifests
- Detail and Streaming
- CI Semver Check
- Install Script
- npm Package Name

## God Nodes (most connected - your core abstractions)
1. `Value` - 59 edges
2. `Node` - 33 edges
3. `Structure` - 32 edges
4. `Input` - 32 edges
5. `Compiled` - 31 edges
6. `Precision` - 29 edges
7. `EngineError` - 28 edges
8. `Test` - 28 edges
9. `ErrorKind` - 22 edges
10. `with` - 21 edges

## Surprising Connections (you probably didn't know these)
- `JSON Schemas (draft 2020-12)` --semantically_similar_to--> `Unknown JSON Fields Rejected`  [INFERRED] [semantically similar]
  schemas/README.md → docs/data-format.md
- `Deliberately Not Done (YTD, multi-currency, retro, Rhai)` --semantically_similar_to--> `Scope: One Pay Period, One Person, No Memory`  [INFERRED] [semantically similar]
  docs/design.md → README.md
- `Payroll(structure) binding API (run / run_all / runAll / warnings)` --semantically_similar_to--> `swift_payroll_engine CLI`  [INFERRED] [semantically similar]
  bindings/README.md → swift_payroll_engine/README.md
- `Compiled` --references--> `total("tag") function`  [INFERRED]
  crates/swift_payroll_core/README.md → docs/data-format.md
- `Deliberately Not Done (YTD, multi-currency, retro, Rhai)` --conceptually_related_to--> `Python binding (PyO3 + maturin, abi3)`  [AMBIGUOUS]
  docs/design.md → bindings/README.md

## Import Cycles
- 1-file cycle: `crates/swift_payroll_core/src/model.rs -> crates/swift_payroll_core/src/model.rs`
- 1-file cycle: `crates/swift_payroll_expr/src/builtins.rs -> crates/swift_payroll_expr/src/builtins.rs`
- 2-file cycle: `crates/swift_payroll_expr/src/arith.rs -> crates/swift_payroll_expr/src/lib.rs -> crates/swift_payroll_expr/src/arith.rs`
- 2-file cycle: `crates/swift_payroll_expr/src/ast.rs -> crates/swift_payroll_expr/src/eval.rs -> crates/swift_payroll_expr/src/ast.rs`
- 3-file cycle: `crates/swift_payroll_expr/src/arith.rs -> crates/swift_payroll_expr/src/lib.rs -> crates/swift_payroll_expr/src/ast.rs -> crates/swift_payroll_expr/src/arith.rs`
- 3-file cycle: `crates/swift_payroll_expr/src/arith.rs -> crates/swift_payroll_expr/src/lib.rs -> crates/swift_payroll_expr/src/eval.rs -> crates/swift_payroll_expr/src/arith.rs`
- 4-file cycle: `crates/swift_payroll_expr/src/arith.rs -> crates/swift_payroll_expr/src/lib.rs -> crates/swift_payroll_expr/src/ast.rs -> crates/swift_payroll_expr/src/eval.rs -> crates/swift_payroll_expr/src/arith.rs`
- 4-file cycle: `crates/swift_payroll_expr/src/arith.rs -> crates/swift_payroll_expr/src/lib.rs -> crates/swift_payroll_expr/src/eval.rs -> crates/swift_payroll_expr/src/ast.rs -> crates/swift_payroll_expr/src/arith.rs`
- 4-file cycle: `crates/swift_payroll_expr/src/arith.rs -> crates/swift_payroll_expr/src/lib.rs -> crates/swift_payroll_expr/src/eval.rs -> crates/swift_payroll_expr/src/builtins.rs -> crates/swift_payroll_expr/src/arith.rs`
- 5-file cycle: `crates/swift_payroll_expr/src/arith.rs -> crates/swift_payroll_expr/src/lib.rs -> crates/swift_payroll_expr/src/ast.rs -> crates/swift_payroll_expr/src/eval.rs -> crates/swift_payroll_expr/src/builtins.rs -> crates/swift_payroll_expr/src/arith.rs`

## Hyperedges (group relationships)
- **Layered Verification Strategy** — contributing_golden_payslips, fuzz_readme_cargo_fuzz_targets, example_data_readme_stress_harness, example_data_readme_independent_oracle, kani_readme_kani_verification, schemas_check [INFERRED 0.85]
- **Structure -> Compiled -> Payslip Pipeline** — crates_swift_payroll_core_readme_structure, crates_swift_payroll_core_readme_compiled, crates_swift_payroll_core_readme_input, crates_swift_payroll_core_readme_payslip, crates_swift_payroll_core_readme_detail [INFERRED 0.85]
- **Three Crates Released Together** — crates_swift_payroll_expr_readme_swift_payroll_expr, crates_swift_payroll_core_readme_swift_payroll_core, swift_payroll_engine_readme_swift_payroll_engine_cli [EXTRACTED 1.00]

## Communities (39 total, 3 thin omitted)

### Community 0 - "Docs, Bindings and Releases"
Cohesion: 0.06
Nodes (64): Language Bindings, JS/TS binding (wasm-bindgen + wasm-pack, Node), Payroll(structure) binding API (run / run_all / runAll / warnings), Python binding (PyO3 + maturin, abi3), swift-payroll-engine npm package, swift-payroll-engine PyPI package, Changelog, Crate Rename sp_expr/sp_engine -> swift_payroll_expr/swift_payroll_core (+56 more)

### Community 1 - "Expression Unit Tests"
Cohesion: 0.09
Nodes (43): MapEnv, compile(), a_bracket_table_is_progressive(), a_character_outside_ascii_is_named_whole(), a_list_position_too_large_is_not_in_the_list(), arithmetic_is_exact(), comments_and_errors_say_where(), d() (+35 more)

### Community 2 - "Rule Packs"
Cohesion: 0.08
Nodes (25): PackChecks, PackInfo, RuleError, RuleErrorKind, Currency, Description, Evaluation, Expression (+17 more)

### Community 3 - "Expression AST Nodes"
Cohesion: 0.11
Nodes (28): Node, And, Call, Chain, Cond, Ident, Index, List (+20 more)

### Community 4 - "Python Package Wrapper"
Cohesion: 0.08
Nodes (16): Payroll, _text(), test_bad_structure_raises(), test_decimal_input_is_exact_and_duplicates_refused(), test_demo_run_matches_cli(), test_empty_employee_id_refused(), test_run_raises_for_a_bad_employee(), bracket() (+8 more)

### Community 5 - "Engine Unit Tests"
Cohesion: 0.13
Nodes (34): a_bad_structure_is_refused_before_any_payroll_runs(), a_broken_bracket_table_is_refused_before_any_payroll_runs(), a_condition_can_switch_a_line_off(), a_negative_line_is_an_error_unless_allowed(), a_pack_becomes_a_component_of_a_structure(), a_payslip_is_exact(), a_person_with_wrong_input_gets_a_clear_error(), a_rule_pack_is_refused_when_it_cannot_work() (+26 more)

### Community 6 - "Stress Harness and Oracle"
Cohesion: 0.10
Nodes (31): bracket(), check(), fnv(), frac4(), main(), make_rules(), Oracle, pct() (+23 more)

### Community 7 - "Engine Property Tests"
Cohesion: 0.15
Nodes (15): check_slip(), component_order_does_not_change_the_numbers(), iters(), KINDS, MODES, mutated_structures_never_panic(), NUMBERS, random_input() (+7 more)

### Community 8 - "JS Wasm Binding"
Cohesion: 0.13
Nodes (9): bad(), detail(), from_js(), Payroll, to_js(), bad(), detail(), _native() (+1 more)

### Community 9 - "Exact Decimal Arithmetic"
Cohesion: 0.21
Nodes (19): d(), div(), exact_add(), exact_agrees_with_rust_decimal_whenever_it_succeeds(), exact_arithmetic_refuses_what_it_cannot_hold(), exact_mul(), exact_results_keep_their_natural_scale(), fit() (+11 more)

### Community 10 - "Rounding Modes"
Cohesion: 0.11
Nodes (11): every_admitted_rounding_applies_without_panicking(), is_default(), Mode, Down, HalfEven, HalfUp, Up, representative_integer_survives_zero_digit_rounding() (+3 more)

### Community 11 - "Builtin Functions"
Cohesion: 0.15
Nodes (19): deserialize(), serialize(), add(), Precision, Exact, Round, sub(), arity() (+11 more)

### Community 12 - "Engine Errors and Inputs"
Cohesion: 0.21
Nodes (10): EngineError, Component, Input, NegativeNet, Structure, TooLarge, Input, Payslip (+2 more)

### Community 13 - "Evaluation Environment"
Cohesion: 0.14
Nodes (11): RunEnv, eval(), NULL, truth(), Value, Bool, List, Map (+3 more)

### Community 14 - "Binary Operators"
Cohesion: 0.13
Nodes (20): Op, Add, Div, Eq, Ge, Gt, In, Le (+12 more)

### Community 15 - "Expression Errors"
Cohesion: 0.11
Nodes (13): Error, ErrorKind, Arity, DivisionByZero, Host, InvalidArgument, Overflow, Precision (+5 more)

### Community 16 - "Expression Analysis"
Cohesion: 0.19
Nodes (7): collect_calls(), collect_idents(), Expr, walk(), Result, Ctx, Env

### Community 17 - "JSON Values and Payslip Lines"
Cohesion: 0.21
Nodes (11): value_from_json(), value_to_json(), Calculation, Explanation, Line, NegativeNet, Allow, Error (+3 more)

### Community 18 - "Component Builder"
Cohesion: 0.18
Nodes (6): Component, Kind, Deduction, Earning, Employer, Info

### Community 19 - "Component Error Kinds"
Cohesion: 0.13
Nodes (11): ComponentErrorKind, Expression, InputNotANumber, Negative, NotACondition, NotANumber, Total, Deductions (+3 more)

### Community 20 - "CI Lint and MSRV Steps"
Cohesion: 0.18
Nodes (15): steps, RUSTDOCFLAGS, steps, msrv, schemas, steps, runs-on, steps (+7 more)

### Community 21 - "Structure Compilation"
Cohesion: 0.18
Nodes (3): Item, NameHasher, RESERVED

### Community 22 - "CLI Entry Point"
Cohesion: 0.28
Nodes (8): check_rules(), compile(), detail(), out!, main(), real_main(), stream(), USAGE

### Community 23 - "CI Action Inputs"
Cohesion: 0.15
Nodes (13): with, args, components, kani-version, name, node-version, package, path (+5 more)

### Community 24 - "Structure Conversion"
Cohesion: 0.23
Nodes (9): bad(), bad_in(), is_name(), Slot, Constant, Input, Item, typed() (+1 more)

### Community 25 - "Input Specs"
Cohesion: 0.20
Nodes (6): InputSpec, InputType, Any, Bool, Number, Text

### Community 26 - "Compiled Structure and Warnings"
Cohesion: 0.24
Nodes (6): Compiled, InputSlot, NameMap, Warning, UnusedConstant, UnusedInput

### Community 27 - "CI Audit and Kani Jobs"
Cohesion: 0.20
Nodes (10): runs-on, steps, runs-on, steps, audit, features, kani, runs-on (+2 more)

### Community 28 - "CI Job List"
Cohesion: 0.20
Nodes (10): runs-on, runs-on, jobs, cli, fuzz, lint, package, runs-on (+2 more)

### Community 29 - "Wasm Benchmark"
Cohesion: 0.25
Nodes (3): Structure, Run, Run

### Community 30 - "CI Triggers and Env"
Cohesion: 0.22
Nodes (8): env, CARGO_TERM_COLOR, RUSTFLAGS, name, on, pull_request, push, branches

### Community 31 - "CI Binding Jobs"
Cohesion: 0.22
Nodes (9): run, js, python, defaults, runs-on, steps, defaults, runs-on (+1 more)

### Community 32 - "CI Test Matrix"
Cohesion: 0.25
Nodes (8): test, os, python, strategy, matrix, runs-on, steps, strategy

### Community 34 - "Crate Manifests"
Cohesion: 0.40
Nodes (6): swift-payroll-engine, swift_payroll_core, swift_payroll_engine_py, swift_payroll_expr, swift_payroll_fuzz, swift_payroll_engine

### Community 35 - "Detail and Streaming"
Cohesion: 0.33
Nodes (3): Detail, Explained, Lines

### Community 36 - "CI Semver Check"
Cohesion: 0.33
Nodes (6): semver, steps, runs-on, steps, id, if

## Ambiguous Edges - Review These
- `Deliberately Not Done (YTD, multi-currency, retro, Rhai)` → `Python binding (PyO3 + maturin, abi3)`  [AMBIGUOUS]
  docs/design.md · relation: conceptually_related_to

## Knowledge Gaps
- **101 isolated node(s):** `swift-payroll-engine`, `swift_payroll_engine_py`, `swift-payroll-engine`, `Expression`, `NotANumber` (+96 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 238 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **3 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Value` connect `Evaluation Environment` to `Expression Unit Tests`, `Rule Packs`, `Expression AST Nodes`, `Builtin Functions`, `Engine Errors and Inputs`, `Binary Operators`, `Expression Analysis`, `JSON Values and Payslip Lines`, `Structure Compilation`, `Structure Conversion`, `Compiled Structure and Warnings`?**
  _High betweenness centrality (0.130) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `Value` (e.g. with `num()` and `run()`) actually correct?**
  _`Value` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `swift-payroll-engine`, `swift_payroll_engine_py`, `swift-payroll-engine` to the rest of the system?**
  _101 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Docs, Bindings and Releases` be split into smaller, more focused modules?**
  _Cohesion score 0.06220095693779904 - nodes in this community are weakly interconnected._
- **Why does `Compiled` connect `Compiled Structure and Warnings` to `Rule Packs`, `Engine Unit Tests`, `Stress Harness and Oracle`, `Engine Property Tests`, `JS Wasm Binding`, `Builtin Functions`, `Evaluation Environment`, `JSON Values and Payslip Lines`, `Structure Compilation`, `CLI Entry Point`, `Structure Conversion`, `Wasm Benchmark`?**
  _High betweenness centrality (0.108) - this node is a cross-community bridge._
- **Should `Expression Unit Tests` be split into smaller, more focused modules?**
  _Cohesion score 0.08883693746347165 - nodes in this community are weakly interconnected._

### Low-confidence Hints
_AMBIGUOUS edges — the extractor was unsure. Verify before acting on these._

- **What is the exact relationship between `Deliberately Not Done (YTD, multi-currency, retro, Rhai)` and `Python binding (PyO3 + maturin, abi3)`?**
  _Edge tagged AMBIGUOUS (relation: conceptually_related_to) - confidence is low._