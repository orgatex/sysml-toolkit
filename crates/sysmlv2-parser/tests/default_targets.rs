//! The default target succession of a decision, `else t;`
//! (`ResolvedModel::is_default_target`), apart from a guarded succession in
//! an action body and a target transition in a state body, which have the
//! same shape in the model.

#![cfg(feature = "json")]

use sysmlv2_parser::json::{ElementRef, ResolvedModel};
use sysmlv2_parser::model::Model;

const SOURCE: &str = "package D {
    attribute x;
    action def A {
        decide;
            if x > 0 then a;
            else b;
        action a;
        action b;
    }
    state def S {
        state s1;
        state s2;
        transition first s1 then s2;
        transition t first s2 then s1;
    }
}";

fn model() -> ResolvedModel {
    let mut model = Model::new();
    model
        .load_library_dir(&sysmlv2_testkit::library_dir())
        .unwrap();
    let unit = model.add_source("defaults.sysml", SOURCE);
    assert!(unit.diagnostics.is_empty(), "{:?}", unit.diagnostics);
    ResolvedModel::build(&model)
}

fn transitions(r: &mut ResolvedModel, owner: &str) -> Vec<ElementRef> {
    let owner = r.resolve_qualified(owner).unwrap();
    r.owned_members(owner)
        .into_iter()
        .filter(|&m| r.element_type(m) == "TransitionUsage")
        .collect()
}

#[test]
fn else_is_the_default_target() {
    let mut r = model();
    let actions = transitions(&mut r, "D::A");
    let defaults: Vec<bool> = actions.iter().map(|&t| r.is_default_target(t)).collect();
    assert_eq!(defaults, [false, true]);
}

#[test]
fn state_transitions_are_no_default_target() {
    let mut r = model();
    let states = transitions(&mut r, "D::S");
    assert_eq!(states.len(), 2);
    for t in states {
        assert!(!r.is_default_target(t));
    }
}
