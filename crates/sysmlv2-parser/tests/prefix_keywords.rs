//! `prefix_keywords` gives the prefixes the textual notation writes. An
//! enumeration definition is a variation by derivation (SysML 8.3.12), but
//! `enum def` has no `variation` prefix.

#![cfg(feature = "json")]

use sysmlv2_parser::{json::ResolvedModel, model::Model};

const SYSML: &str = "package Pk {
    enum def Colour { enum red; enum green; }
    variation part def V { variant part a; }
    abstract part def A;
    enum c : Colour;
}";

fn prefixes(name: &str) -> Vec<&'static str> {
    let mut model = Model::new();
    let unit = model.add_source("prefixes.sysml", SYSML);
    assert!(unit.diagnostics.is_empty(), "{:?}", unit.diagnostics);
    let mut r = ResolvedModel::build(&model);
    let e = r.resolve_qualified(name).unwrap();
    r.prefix_keywords(e)
}

#[test]
fn enumeration_definition_has_no_variation_prefix() {
    assert_eq!(prefixes("Pk::Colour"), Vec::<&str>::new());
    assert_eq!(prefixes("Pk::c"), Vec::<&str>::new());
}

#[test]
fn written_prefixes_stay() {
    assert_eq!(prefixes("Pk::V"), ["variation"]);
    assert_eq!(prefixes("Pk::A"), ["abstract"]);
}
