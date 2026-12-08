//! Pack options: a pack offers ways of working it out (an authority's printed table or the formula), each
//! choice replacing some constants. Tests run with their own choices; a structure gets the chosen constants.

use std::collections::BTreeMap;

use serde_json::{json, Value};
use swift_payroll_core::{Kind, PackChecks, RuleErrorKind, RulePack};

const EXPRESSION: &str = "step > 0 ? ceil(income / step) * step * rate : income * rate";

fn description(tests: Value) -> Value {
    json!({
        "id": "xx.tax.2025", "country": "xx", "kind": "income_tax", "currency": "XXX", "valid_from": "2025-01-01",
        "source": "test", "inputs": ["income"], "constants": { "rate": 0.1, "step": 0 },
        "options": { "method": { "label": "How", "default": "formula", "choices": {
            "formula": { "label": "Formula", "constants": { "step": 0 } },
            "table": { "label": "Printed table, rows of 5", "constants": { "step": 5 }, "source_ref": "table.pdf" } } } },
        "tests": tests,
    })
}

fn parse(d: &Value) -> Result<RulePack, swift_payroll_core::RuleError> {
    RulePack::parse(&d.to_string(), EXPRESSION)
}

fn pick(choice: &str) -> BTreeMap<String, String> {
    BTreeMap::from([("method".to_string(), choice.to_string())])
}

#[test]
fn each_test_runs_with_its_own_choice() {
    let pack = parse(&description(json!([
        { "name": "formula", "inputs": { "income": 12 }, "expect": "1.20" },
        { "name": "table", "options": { "method": "table" }, "inputs": { "income": 12 }, "expect": "1.50" },
    ])))
    .unwrap();
    for (name, outcome) in pack.run_tests() {
        assert!(outcome.is_ok(), "{name}: {outcome:?}");
    }
}

#[test]
fn a_test_meant_for_another_choice_fails() {
    let pack = parse(&description(json!([{ "name": "table figure, no choice", "inputs": { "income": 12 }, "expect": "1.50" }]))).unwrap();
    assert!(pack.run_tests()[0].1.is_err());
}

#[test]
fn choose_replaces_constants_and_defaults_the_rest() {
    let pack = parse(&description(json!([]))).unwrap();
    assert_eq!(pack.choices(&BTreeMap::new()).unwrap(), pick("formula"));
    let inputs = BTreeMap::from([("income".to_string(), json!(12))]);
    assert_eq!(pack.choose(&BTreeMap::new()).unwrap().evaluate(&inputs).unwrap().to_string(), "1.20");
    assert_eq!(pack.choose(&pick("table")).unwrap().evaluate(&inputs).unwrap().to_string(), "1.50");
}

#[test]
fn the_chosen_constants_go_into_the_structure() {
    let pack = parse(&description(json!([]))).unwrap().choose(&pick("table")).unwrap();
    let arguments = BTreeMap::from([("income".to_string(), "gross".to_string())]);
    let (constants, _) = pack.as_component("tax", "Tax", Kind::Deduction, &arguments, &PackChecks::new().allow_unverified().any_date()).unwrap();
    assert_eq!(constants["xx_tax_2025_step"], json!(5));
}

#[test]
fn an_option_or_choice_the_pack_does_not_offer_is_refused() {
    let pack = parse(&description(json!([]))).unwrap();
    assert_eq!(pack.choose(&pick("nope")).unwrap_err().kind, RuleErrorKind::Choice);
    let unknown = BTreeMap::from([("nope".to_string(), "table".to_string())]);
    assert_eq!(pack.choose(&unknown).unwrap_err().kind, RuleErrorKind::Choice);
}

#[test]
fn a_pack_whose_options_do_not_fit_it_is_refused() {
    let mut d = description(json!([]));
    d["options"]["method"]["default"] = json!("missing");
    assert_eq!(parse(&d).unwrap_err().kind, RuleErrorKind::Choice);
    let mut d = description(json!([]));
    d["options"]["method"]["choices"]["table"]["constants"] = json!({ "not_a_constant": 5 });
    assert_eq!(parse(&d).unwrap_err().kind, RuleErrorKind::Choice);
}
