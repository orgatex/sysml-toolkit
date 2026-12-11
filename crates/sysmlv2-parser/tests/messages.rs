//! A message apart from a flow (`ResolvedModel::is_message`), as the model
//! holds both as a `FlowUsage`, and the events of a message that event
//! usages name (`ResolvedModel::message_events`).

#![cfg(feature = "json")]

use sysmlv2_parser::json::ResolvedModel;
use sysmlv2_parser::model::Model;

const SOURCE: &str = "package M {
    item def Sig;
    part def P {
        part a { event occurrence sent; out item x : Sig; }
        part b { event occurrence received; in item y : Sig; }
        message m of Sig from a.sent to b.received;
        message bare;
        flow f of Sig from a.x to b.y;
        succession flow s from a.x to b.y;
        flow g : Flows::Message { end :>> source ::> a; end :>> target ::> b; }
    }
    part def Q {
        part c { event late.sourceEvent; }
        part d { event late.targetEvent; }
        part e { event occurrence other; }
        message late of Sig;
        message none;
    }
    part def R :> P {
        flow :>> m from a.x to b.y;
        flow :>> f from a.x to b.y;
        flow :>> s;
        flow :>> bare;
    }
}";

fn model() -> ResolvedModel {
    let mut model = Model::new();
    model
        .load_library_dir(&sysmlv2_testkit::library_dir())
        .unwrap();
    let unit = model.add_source("messages.sysml", SOURCE);
    assert!(unit.diagnostics.is_empty(), "{:?}", unit.diagnostics);
    ResolvedModel::build(&model)
}

fn member(r: &mut ResolvedModel, owner: &str, name: &str) -> sysmlv2_parser::json::ElementRef {
    let owner = r.resolve_qualified(owner).unwrap();
    r.owned_members(owner)
        .into_iter()
        .find(|&m| r.element_name(m) == Some(name))
        .unwrap()
}

#[test]
fn messages_are_told_from_flows() {
    let mut r = model();
    let owner = r.resolve_qualified("M::P").unwrap();
    let told: Vec<(String, bool)> = r
        .owned_members(owner)
        .into_iter()
        .filter(|&m| r.element_type(m).contains("Flow"))
        .collect::<Vec<_>>()
        .into_iter()
        .map(|m| (r.element_name(m).unwrap().to_owned(), r.is_message(m)))
        .collect();
    let expected = [
        ("m", true),
        ("bare", true),
        ("f", false),
        ("s", false),
        ("g", false),
    ];
    let expected: Vec<(String, bool)> = expected.iter().map(|&(n, b)| (n.to_owned(), b)).collect();
    assert_eq!(told, expected);
}

#[test]
fn a_redefining_flow_usage_is_what_it_redefines() {
    let mut r = model();
    let owner = r.resolve_qualified("M::R").unwrap();
    let told: Vec<bool> = r
        .owned_members(owner)
        .into_iter()
        .filter(|&m| r.element_type(m) == "FlowUsage")
        .collect::<Vec<_>>()
        .into_iter()
        .map(|m| r.is_message(m))
        .collect();
    assert_eq!(told, [true, false, false, true]);
}

#[test]
fn events_name_the_ends_of_a_message() {
    let mut r = model();
    let late = member(&mut r, "M::Q", "late");
    let [source, target] = r.message_events(late);
    let owner = |r: &mut ResolvedModel, e| {
        let o = r.owner(e).unwrap();
        r.element_name(o).map(str::to_owned)
    };
    assert_eq!(owner(&mut r, source.unwrap()).as_deref(), Some("c"));
    assert_eq!(owner(&mut r, target.unwrap()).as_deref(), Some("d"));
    let none = member(&mut r, "M::Q", "none");
    assert_eq!(r.message_events(none), [None, None]);
}
