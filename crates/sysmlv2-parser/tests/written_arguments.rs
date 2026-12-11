//! The written expression of an argument of a node declaration
//! (`ResolvedModel::written_argument`): the operand of a time or change
//! trigger, the payload and receiver of a send and the `via` of an accept,
//! so a diagram can label a transition as the source writes it.

#![cfg(feature = "json")]

use sysmlv2_parser::ast::Dialect;
use sysmlv2_parser::json::{Derived, DerivedValue, ElementRef, ResolvedModel};
use sysmlv2_parser::model::Model;
use sysmlv2_parser::print::print_expr_source;

const SOURCE: &str = "package W {
    attribute def OverTemp;
    attribute def Sig;
    attribute maintenanceTime;
    attribute temp;
    part controller;
    state def S {
        state a;
        state b;
        transition t1 first a accept at maintenanceTime then b;
        transition t2 first a accept when temp > 3
            do send new OverTemp() to controller then b;
        transition t3 first b accept s : Sig via controller then a;
    }
}";

fn model() -> ResolvedModel {
    let mut model = Model::new();
    model
        .load_library_dir(&sysmlv2_testkit::library_dir())
        .unwrap();
    let unit = model.add_source("written.sysml", SOURCE);
    assert!(unit.diagnostics.is_empty(), "{:?}", unit.diagnostics);
    ResolvedModel::build(&model)
}

fn named(r: &mut ResolvedModel, path: &str) -> ElementRef {
    r.resolve_qualified(path)
        .unwrap_or_else(|| panic!("no {path}"))
}

/// The written text of the argument `property` of `e`, if any.
fn argument(r: &mut ResolvedModel, e: ElementRef, property: &str) -> Option<String> {
    let Derived::Value(DerivedValue::Element(arg)) = r.derived(e, property) else {
        return None;
    };
    let expr = r.written_argument(arg)?;
    Some(print_expr_source(&expr, Dialect::Sysml))
}

#[test]
fn trigger_operands_are_written() {
    let mut r = model();
    for (t, text) in [("W::S::t1", "maintenanceTime"), ("W::S::t2", "temp > 3")] {
        let t = named(&mut r, t);
        let trigger = r.transition_parts(t).trigger.unwrap();
        assert_eq!(
            argument(&mut r, trigger, "payloadArgument").as_deref(),
            Some(text)
        );
    }
}

#[test]
fn send_payload_and_receiver_are_written() {
    let mut r = model();
    let t = named(&mut r, "W::S::t2");
    let send = r.transition_parts(t).effect.unwrap();
    assert_eq!(
        argument(&mut r, send, "payloadArgument").as_deref(),
        Some("new OverTemp()")
    );
    assert_eq!(
        argument(&mut r, send, "receiverArgument").as_deref(),
        Some("controller")
    );
}

#[test]
fn accept_via_is_written() {
    let mut r = model();
    let t = named(&mut r, "W::S::t3");
    let accept = r.transition_parts(t).trigger.unwrap();
    assert_eq!(
        argument(&mut r, accept, "receiverArgument").as_deref(),
        Some("controller")
    );
    assert_eq!(argument(&mut r, accept, "payloadArgument"), None);
}

#[test]
fn other_elements_have_no_written_argument() {
    let mut r = model();
    let a = named(&mut r, "W::S::a");
    assert!(r.written_argument(a).is_none());
}
