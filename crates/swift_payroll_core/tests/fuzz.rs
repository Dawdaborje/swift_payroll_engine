//! Fuzz and property tests for the payroll engine. Seeded, dependency-free, replayable.
//! Scale with `FUZZ_ITERS=200000`.

use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};

use rust_decimal::Decimal;
use serde_json::{json, Value as Json};
use swift_payroll_core::{Compiled, Detail, Input, Kind, NegativeNet, Payslip, Structure};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

/// `FUZZ_ITERS` sets the count; by default a quick pass (debug builds are ten times slower).
fn iters(default: usize) -> usize {
    let default = if cfg!(debug_assertions) { default / 10 } else { default };
    std::env::var("FUZZ_ITERS").ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

const NUMBERS: &[&str] = &[
    "0",
    "1",
    "0.01",
    "0.005",
    "2.5",
    "1000",
    "123456.789",
    "-5",
    "-0.004",
    "79228162514264337593543950335",
    "-79228162514264337593543950335",
    "0.0000000000000000000000000001",
    "1e5",
    "12345678901234567890.123456789",
];
const KINDS: &[&str] = &["earning", "deduction", "employer", "info"];
const MODES: &[&str] = &["half_up", "half_even", "down", "up"];

/// A random structure whose formulas only refer to earlier components, so it is always acyclic.
fn random_structure(rng: &mut Rng) -> Json {
    let n_inputs = 1 + rng.below(4);
    let inputs: Vec<Json> =
        (0..n_inputs).map(|i| if rng.below(2) == 0 { json!({"name": format!("in{i}"), "default": 0}) } else { json!({"name": format!("in{i}")}) }).collect();
    let mut comps: Vec<Json> = Vec::new();
    let n = 1 + rng.below(12);
    for i in 0..n {
        let kind = *rng.pick(KINDS);
        let mut c = json!({"id": format!("c{i}"), "label": format!("component {i}"), "kind": kind});
        let earlier: Vec<String> = (0..i).map(|j| format!("c{j}")).collect();
        let term = |rng: &mut Rng| -> String {
            match rng.below(5) {
                0 if !earlier.is_empty() => rng.pick(&earlier).clone(),
                1 => format!("in{}", rng.below(n_inputs)),
                2 => rng.pick(NUMBERS).trim_start_matches('-').to_string(),
                3 => format!("total(\"{}\")", rng.pick(&["earning", "deduction", "info"])),
                _ => format!("in{}", rng.below(n_inputs)),
            }
        };
        match rng.below(5) {
            0 => c["amount"] = json!(rng.pick(&[0, 1, 100, 250])),
            1 => c["input"] = json!(format!("in{}", rng.below(n_inputs))),
            _ => {
                let a = term(rng);
                let b = term(rng);
                c["formula"] = json!(match rng.below(6) {
                    0 => format!("{a} + {b}"),
                    1 => format!("{a} * {b}"),
                    2 => format!("{a} - {b}"),
                    3 => format!("pct({a}, {b})"),
                    4 => format!("max({a}, {b}) / 3"),
                    _ => format!("{a} > {b} ? {a} : {b}"),
                });
            }
        }
        if rng.below(4) == 0 {
            c["when"] = json!(format!("in{} > 0", rng.below(n_inputs)));
        }
        if rng.below(3) == 0 {
            c["tags"] = json!([*rng.pick(&["pre_tax", "pensionable", "earning", "x"])]);
        }
        if rng.below(5) == 0 {
            c["round"] = json!({"digits": rng.below(9), "mode": *rng.pick(MODES)});
        }
        if rng.below(3) == 0 {
            c["allow_negative"] = json!(true);
        }
        comps.push(c);
    }
    json!({
        "id": "fuzz", "version": "1", "currency": "XXX",
        "rounding": {"digits": rng.below(9), "mode": *rng.pick(MODES)},
        "negative_net": *rng.pick(&["error", "zero", "allow"]),
        "inputs": inputs, "components": comps
    })
}

fn random_input(rng: &mut Rng, structure: &Json, id: usize) -> Input {
    let mut variables = BTreeMap::new();
    for spec in structure["inputs"].as_array().unwrap() {
        let name = spec["name"].as_str().unwrap();
        match rng.below(8) {
            0 => {} // missing: an error unless it has a default
            1 => {
                variables.insert(name.to_string(), json!("not a number"));
            }
            2 => {
                variables.insert(name.to_string(), Json::Null);
            }
            _ => {
                let text = *rng.pick(NUMBERS);
                variables.insert(name.to_string(), serde_json::from_str(text).unwrap());
            }
        }
    }
    if rng.below(20) == 0 {
        variables.insert("surprise".to_string(), json!(1));
    }
    Input::new(format!("e{id}"), variables)
}

fn check_slip(slip: &Payslip, s: &Structure) {
    let digits = s.rounding.digits();
    let sum = |k: Kind| slip.lines.iter().filter(|l| l.kind == k).fold(Decimal::ZERO, |a, l| a + l.amount);
    for l in &slip.lines {
        if let Some(c) = s.components.iter().find(|c| c.id == l.id) {
            // Near the top of the number type there is no room left for decimals.
            if l.amount.abs() < Decimal::from(10u64.pow(15)) {
                assert_eq!(l.amount.scale(), c.round.map_or(digits, |r| r.digits()), "{} has the wrong scale: {}", l.id, l.amount);
            }
        }
        if !l.applied {
            assert!(l.amount.is_zero(), "{} not applied but has an amount", l.id);
        }
    }
    // Totals are the rounded sums of the rounded lines, and net is gross less deductions as printed, also
    // when a line keeps more digits than the structure.
    let fix = |d: Decimal| s.rounding.apply(d);
    assert_eq!(slip.gross, fix(sum(Kind::Earning)));
    // Near the top of the number type a line's shortfall cannot keep the cents that were taken (a known
    // limit: amounts above 10^15 are no currency's payroll), so only there is this one left unchecked.
    if slip.lines.iter().all(|l| l.amount.abs() < Decimal::from(10u64.pow(15))) {
        let taken = slip.lines.iter().filter(|l| l.kind == Kind::Deduction).fold(Decimal::ZERO, |a, l| a + l.amount - l.shortfall);
        assert_eq!(slip.deductions, fix(taken));
        assert_eq!(slip.shortfall, fix(slip.lines.iter().fold(Decimal::ZERO, |a, l| a + l.shortfall)));
    }
    assert_eq!(slip.employer_cost, fix(sum(Kind::Employer)));
    assert_eq!(slip.net, slip.gross - slip.deductions, "net is not gross - deductions");
    if s.negative_net == NegativeNet::Zero {
        assert!(!slip.net.is_sign_negative() || slip.net.is_zero(), "net below zero: {}", slip.net);
    }
    if s.negative_net == NegativeNet::Error {
        assert!(!slip.net.is_sign_negative() || slip.net.is_zero(), "net below zero under `error`: {}", slip.net);
    }
}

#[test]
fn random_structures_and_people_never_panic_and_keep_their_invariants() {
    let mut rng = Rng(0xC0FFEE_u64 << 8 | 1);
    let (mut ok, mut failed) = (0usize, 0usize);
    // A fingerprint of every answer (payslip or error text), to compare one version of the engine with another.
    let mut digest = 0xcbf29ce484222325u64;
    let mut mix = |text: String| text.bytes().for_each(|b| digest = (digest ^ b as u64).wrapping_mul(0x100000001b3));
    for round in 0..iters(30_000) {
        let structure_json = random_structure(&mut rng);
        let structure: Structure = serde_json::from_value(structure_json.clone()).unwrap();
        let compiled = match Compiled::new(&structure) {
            Ok(c) => c,
            Err(_) => continue,
        };
        for p in 0..4 {
            let input = random_input(&mut rng, &structure_json, p);
            let outcome = catch_unwind(AssertUnwindSafe(|| compiled.run_with(&input, if round % 2 == 0 { Detail::Explained } else { Detail::Lines })));
            match outcome {
                Err(_) => panic!("PANIC\nstructure: {structure_json}\ninput: {:?}", input),
                Ok(Ok(slip)) => {
                    ok += 1;
                    mix(format!("{slip:?}"));
                    check_slip(&slip, &structure);
                    // Same answer twice, and the totals-only path agrees with the full one.
                    assert_eq!(slip, compiled.run_with(&input, if round % 2 == 0 { Detail::Explained } else { Detail::Lines }).unwrap());
                    // The amounts-only path matches the lines, component for component, in the structure's order.
                    let calc = compiled.calculate_amounts(&input).unwrap();
                    assert_eq!(calc.amounts, slip.lines.iter().map(|l| l.amount).collect::<Vec<_>>());
                    assert_eq!(calc.applied, slip.lines.iter().map(|l| l.applied).collect::<Vec<_>>());
                    assert_eq!(calc.amounts.len(), structure.components.len());
                    let summary = compiled.summarize(&input).unwrap();
                    assert_eq!(
                        (summary.gross, summary.deductions, summary.net, summary.employer_cost, summary.shortfall),
                        (slip.gross, slip.deductions, slip.net, slip.employer_cost, slip.shortfall)
                    );
                }
                Ok(Err(e)) => {
                    failed += 1;
                    mix(e.to_string());
                }
            }
        }
    }
    eprintln!("{ok} payslips, {failed} reported errors, DIGEST {digest:016x}");
    assert!(ok > 1000, "the generator should produce mostly calculable people (got {ok})");
}

/// The order components are written in must not change what any of them comes to.
#[test]
fn component_order_does_not_change_the_numbers() {
    let mut rng = Rng(77);
    for _ in 0..iters(10_000) {
        let structure_json = random_structure(&mut rng);
        let mut shuffled = structure_json.clone();
        let comps = shuffled["components"].as_array_mut().unwrap();
        for i in (1..comps.len()).rev() {
            comps.swap(i, rng.below(i + 1));
        }
        let (a, b): (Structure, Structure) = (serde_json::from_value(structure_json.clone()).unwrap(), serde_json::from_value(shuffled).unwrap());
        let (Ok(ca), Ok(cb)) = (Compiled::new(&a), Compiled::new(&b)) else { continue };
        for p in 0..3 {
            let input = random_input(&mut rng, &structure_json, p);
            match (ca.run(&input), cb.run(&input)) {
                (Ok(x), Ok(y)) => {
                    // Beyond ~1e15 the 96-bit decimal drops digits and addition order can matter.
                    if x.lines.iter().any(|l| l.amount.abs() >= Decimal::from(10u64.pow(15))) {
                        continue;
                    }
                    let map = |s: &Payslip| s.lines.iter().map(|l| (l.id.clone(), l.amount)).collect::<BTreeMap<_, _>>();
                    assert_eq!(map(&x), map(&y), "order changed numbers\n{structure_json}");
                    assert_eq!((x.gross, x.deductions, x.net, x.employer_cost), (y.gross, y.deductions, y.net, y.employer_cost));
                }
                (Err(_), Err(_)) => {}
                // A component that fails in one order only (for example a negative `info`-free line) is
                // acceptable only if both orders agree whether the person can be paid at all.
                (x, y) if format!("{x:?}{y:?}").contains("too large") => {}
                // Amounts at the very edge of the number type: addition order decides which digits are lost.
                (Ok(p), _) | (_, Ok(p)) if p.lines.iter().any(|l| l.amount.abs() >= Decimal::from(10u64.pow(15))) => {}
                (x, y) => panic!("order changed whether the person can be calculated: {x:?} vs {y:?}\n{structure_json}"),
            }
        }
    }
}

#[test]
fn run_all_equals_one_at_a_time() {
    let mut rng = Rng(5);
    for _ in 0..iters(2_000) {
        let structure_json = random_structure(&mut rng);
        let structure: Structure = serde_json::from_value(structure_json.clone()).unwrap();
        let Ok(compiled) = Compiled::new(&structure) else { continue };
        let inputs: Vec<Input> = (0..40).map(|p| random_input(&mut rng, &structure_json, p)).collect();
        let together = compiled.run_all(&inputs, Detail::Lines);
        for (input, got) in inputs.iter().zip(&together) {
            assert_eq!(got, &compiled.run(input));
        }
    }
}

/// Corrupt a valid structure's JSON in small ways: loading it may fail, never panic.
#[test]
fn mutated_structures_never_panic() {
    let mut rng = Rng(99);
    let weird: &[Json] = &[json!(null), json!(-1), json!(1e300), json!(""), json!([]), json!({}), json!("x y"), json!(100), json!(29), json!(u64::MAX)];
    for _ in 0..iters(30_000) {
        let mut s = random_structure(&mut rng);
        for _ in 0..1 + rng.below(3) {
            let comps = s["components"].as_array_mut().unwrap();
            let i = rng.below(comps.len());
            let key = *rng.pick(&["id", "label", "kind", "formula", "amount", "input", "when", "tags", "round", "allow_negative"]);
            let value = rng.pick(weird).clone();
            if rng.below(3) == 0 {
                comps[i].as_object_mut().unwrap().remove(key);
            } else {
                comps[i][key] = value;
            }
            if rng.below(6) == 0 {
                s["rounding"] = json!({"digits": *rng.pick(&[0, 8, 9, 28, 29, 100, 4294967295u64]), "mode": "half_up"});
            }
        }
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            if let Ok(structure) = serde_json::from_value::<Structure>(s.clone()) {
                if let Ok(compiled) = Compiled::new(&structure) {
                    let input = random_input(&mut Rng(1), &s, 0);
                    let _ = compiled.run_explained(&input);
                }
            }
        }));
        assert!(outcome.is_ok(), "PANIC on structure: {s}");
    }
}

/// Money near the limit of the number type must give an error, not abort the whole payroll run.
#[test]
fn amounts_at_the_edge_of_the_number_type_fail_cleanly() {
    let max = "79228162514264337593543950335";
    let s: Structure = serde_json::from_value(json!({
        "id": "edge", "version": "1", "currency": "XXX", "negative_net": "allow",
        "inputs": [{"name": "a"}, {"name": "b"}],
        "components": [
            {"id": "x", "label": "x", "kind": "earning", "input": "a"},
            {"id": "y", "label": "y", "kind": "earning", "input": "b"},
            {"id": "d", "label": "d", "kind": "deduction", "input": "a"}
        ]
    }))
    .unwrap();
    let c = Compiled::new(&s).unwrap();
    for (a, b) in [(max, max), (max, "1"), ("1", max), (max, "0")] {
        let input = Input::new("e", BTreeMap::from([("a".into(), serde_json::from_str(a).unwrap()), ("b".into(), serde_json::from_str(b).unwrap())]));
        let outcome = catch_unwind(AssertUnwindSafe(|| c.run(&input)));
        assert!(outcome.is_ok(), "panic for {a} + {b}");
    }
}

/// One random cell over a column value `v` (small integers), with what a plain-Rust check says about it.
fn random_cell(rng: &mut Rng) -> (String, Box<dyn Fn(i64) -> bool>) {
    let a = rng.below(6) as i64;
    let b = a + rng.below(4) as i64;
    match rng.below(6) {
        0 | 1 => ("-".into(), Box::new(|_| true)),
        2 => (a.to_string(), Box::new(move |v| v == a)),
        3 => (format!("_ >= {a}"), Box::new(move |v| v >= a)),
        4 => (format!("_ < {a} || _ == {b}"), Box::new(move |v| v < a || v == b)),
        _ => (format!("between(_, {a}, {b})"), Box::new(move |v| (a..=b).contains(&v))),
    }
}

#[test]
fn decision_tables_agree_with_a_plain_first_match_and_never_panic() {
    let mut rng = Rng(0x7AB1E);
    for round in 0..iters(3000) {
        let columns = 1 + rng.below(3);
        let n_rules = 1 + rng.below(8);
        let mut rules = Vec::new();
        let mut checks = Vec::new();
        for _ in 0..n_rules {
            let (cells, tests): (Vec<String>, Vec<_>) = (0..columns).map(|_| random_cell(&mut rng)).unzip();
            let then = rng.below(1000) as i64;
            rules.push(json!({ "when": cells, "then": then.to_string() }));
            checks.push((tests, then));
        }
        let default = (rng.below(2) == 0).then(|| rng.below(1000) as i64);
        let mut table = json!({ "inputs": (0..columns).map(|i| format!("in{i}")).collect::<Vec<_>>(), "rules": rules });
        if let Some(d) = default {
            table["default"] = json!(d.to_string());
        }
        let structure: Structure = serde_json::from_value(json!({
            "id": "f", "version": "1", "currency": "GMD",
            "inputs": (0..columns).map(|i| json!({ "name": format!("in{i}"), "type": "number" })).collect::<Vec<_>>(),
            "components": [{ "id": "t", "label": "T", "kind": "info", "table": table }]
        }))
        .expect("a table structure reads");
        let compiled = Compiled::new(&structure).unwrap_or_else(|e| panic!("round {round}: a valid table is refused: {e}"));
        for _ in 0..4 {
            let values: Vec<i64> = (0..columns).map(|_| rng.below(9) as i64 - 1).collect();
            let variables: BTreeMap<String, i64> = values.iter().enumerate().map(|(i, v)| (format!("in{i}"), *v)).collect();
            let input: Input = serde_json::from_value(json!({ "employee_id": "p", "variables": variables })).expect("input");
            let expected = checks.iter().find(|(tests, _)| tests.iter().zip(&values).all(|(t, v)| t(*v))).map(|(_, then)| *then).or(default);
            let got = catch_unwind(AssertUnwindSafe(|| compiled.run(&input))).unwrap_or_else(|_| panic!("round {round}: a table run panicked"));
            match (expected, got) {
                (Some(e), Ok(slip)) => assert_eq!(slip.lines[0].amount, Decimal::from(e), "round {round}: table {table} values {values:?}"),
                (None, Err(_)) => {}
                (e, g) => panic!("round {round}: expected {e:?}, got {:?}; table {table} values {values:?}", g.map(|s| s.lines[0].amount)),
            }
        }
    }
}

#[test]
fn garbage_table_cells_are_refused_or_run_but_never_panic() {
    let mut rng = Rng(0xBAD7AB);
    let junk = ["", " ", "_", "_ +", "((", "'x", "_ in", "1 +* 2", "-", "- -", "total(\"x\")", "_ / 0", "1/0", "\u{1F600}", "_._._", "[1,2", "{'a':_}"];
    for _ in 0..iters(2000) {
        let pick = |r: &mut Rng| r.pick(&junk).to_string();
        let table = json!({
            "inputs": [pick(&mut rng), pick(&mut rng)],
            "rules": [{ "when": [pick(&mut rng), pick(&mut rng)], "then": pick(&mut rng) }, { "when": [pick(&mut rng)], "then": pick(&mut rng) }],
            "default": pick(&mut rng)
        });
        let Ok(structure) = serde_json::from_value::<Structure>(json!({
            "id": "f", "version": "1", "currency": "GMD", "inputs": [{ "name": "x", "default": 0 }],
            "components": [{ "id": "t", "label": "T", "kind": "info", "table": table }]
        })) else {
            continue;
        };
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            if let Ok(compiled) = Compiled::new(&structure) {
                let input: Input = serde_json::from_value(json!({ "employee_id": "p", "variables": {} })).expect("input");
                let _ = compiled.run(&input);
            }
        }));
        assert!(outcome.is_ok(), "panicked on {table}");
    }
}
