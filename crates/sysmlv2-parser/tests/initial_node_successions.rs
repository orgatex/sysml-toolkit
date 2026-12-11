//! A `then` or a guarded transition after an initial node member (`first
//! start; then a;`, `first a; if g then b;`) leaves the feature that the
//! member names, as the Pilot Implementation's
//! `UsageUtil.getPreviousFeature` reads the owned memberships of the body.

#![cfg(feature = "json")]

use sysmlv2_parser::json::{Derived, DerivedValue, ElementRef, ResolvedModel};
use sysmlv2_parser::model::Model;

const SOURCE: &str = "package I {
    action def A {
        first start;
        then a;
        action a;
        then b;
        action b;
    }
    action def G {
        attribute x = 1;
        action a;
        action b;
        first a;
        if x > 0 then b;
    }
}";

fn name(r: &ResolvedModel, e: Option<ElementRef>) -> Option<String> {
    e.and_then(|e| r.element_name(e)).map(str::to_owned)
}

fn model() -> ResolvedModel {
    let mut model = Model::new();
    model
        .load_library_dir(&sysmlv2_testkit::library_dir())
        .unwrap();
    let unit = model.add_source("initial.sysml", SOURCE);
    assert!(unit.diagnostics.is_empty(), "{:?}", unit.diagnostics);
    ResolvedModel::build(&model)
}

fn names(r: &mut ResolvedModel, succession: ElementRef) -> Vec<String> {
    let Derived::Value(DerivedValue::References(ends)) = r.derived(succession, "relatedFeature")
    else {
        return Vec::new();
    };
    ends.iter()
        .filter_map(|end| end.element())
        .map(|e| r.element_name(e).unwrap_or_default().to_owned())
        .collect()
}

#[test]
fn then_after_first_leaves_the_named_feature() {
    let mut r = model();
    let owner = r.resolve_qualified("I::A").unwrap();
    let successions: Vec<ElementRef> = r
        .owned_members(owner)
        .into_iter()
        .filter(|&m| r.element_type(m) == "SuccessionAsUsage")
        .collect();
    let ends: Vec<Vec<String>> = successions.iter().map(|&s| names(&mut r, s)).collect();
    assert_eq!(ends, [["start", "a"], ["a", "b"]]);
}

#[test]
fn guarded_transition_after_first_leaves_the_named_feature() {
    let mut r = model();
    let owner = r.resolve_qualified("I::G").unwrap();
    let transition = r
        .owned_members(owner)
        .into_iter()
        .find(|&m| r.element_type(m) == "TransitionUsage")
        .unwrap();
    let parts = r.transition_parts(transition);
    assert_eq!(
        [name(&r, parts.source), name(&r, parts.target)],
        [Some("a".to_owned()), Some("b".to_owned())]
    );
}
