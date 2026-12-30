// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;

fn c(name: &str, deps: &[(&str, DepKind, bool)]) -> Crate {
    Crate { name: name.into(), deps: deps.iter().map(|(n, k, w)| Dep { name: (*n).into(), kind: *k, workspace: *w }).collect() }
}
use DepKind::*;

#[test]
fn clean_downward_graph_passes() {
    let g = [
        c("thoxmail-time", &[("kurbo", Normal, false)]),
        c("thoxmail-model", &[("thoxmail-time", Normal, true)]),
        c("thoxmail-engine", &[("thoxmail-model", Normal, true), ("thoxmail-testkit", Dev, true)]),
        c("thoxmail-ui-egui", &[("thoxmail-engine", Normal, true), ("egui", Normal, false)]),
        c("thoxmail-cli", &[("thoxmail-ui-egui", Normal, true)]),
    ];
    assert!(check(&g).is_empty(), "{:?}", check(&g));
}

#[test]
fn upward_dependency_flagged() {
    let v = check(&[c("thoxmail-model", &[("thoxmail-engine", Normal, true)])]);
    assert!(matches!(v[..], [Violation::Upward { from: 1, to: 4, .. }]));
}

#[test]
fn sideways_dependency_flagged() {
    let v = check(&[c("thoxmail-mime", &[("thoxmail-ical", Normal, true)])]);
    assert!(matches!(v[..], [Violation::Upward { from: 2, to: 2, .. }]));
}

#[test]
fn l0_foundation_chain_allowed_one_way() {
    assert!(check(&[c("thoxmail-model", &[("thoxmail-time", Normal, true)])]).is_empty());
    let v = check(&[c("thoxmail-time", &[("thoxmail-model", Normal, true)])]);
    assert!(matches!(v[..], [Violation::Upward { from: 0, to: 1, .. }]));
}

#[test]
fn self_dev_dependency_ignored() {
    assert!(check(&[c("thoxmail-model", &[("thoxmail-model", Dev, true)])]).is_empty());
}

#[test]
fn upward_dev_dependency_flagged() {
    let v = check(&[c("thoxmail-time", &[("thoxmail-model", Dev, true)])]);
    assert!(matches!(v[..], [Violation::Upward { kind: Dev, .. }]));
}

#[test]
fn ui_crates_below_l6_flagged() {
    for dep in ["egui", "eframe", "winit", "egui_kittest", "rfd", "bevy_ecs", "bevy"] {
        let v = check(&[c("thoxmail-engine", &[(dep, Normal, false)])]);
        assert!(matches!(v[..], [Violation::UiBelowL6 { layer: 4, .. }]), "{dep}");
    }
    assert!(check(&[c("thoxmail-engine", &[("egui_extras_not", Normal, false)])]).is_empty());
    assert!(!check(&[c("thoxmail-mcp", &[("winit", Normal, false)])]).is_empty());
}

#[test]
fn unregistered_crate_is_error() {
    let v = check(&[c("thoxmail-mystery", &[])]);
    assert!(matches!(&v[..], [Violation::Unregistered { krate }] if krate == "thoxmail-mystery"));
    assert!(v[0].to_string().contains("register"));
}

#[test]
fn testkit_only_as_dev_dependency() {
    let v = check(&[c("thoxmail-proto", &[("thoxmail-testkit", Normal, true)])]);
    assert!(matches!(v[..], [Violation::TestkitAsNormalDep { .. }]));
    assert!(check(&[c("thoxmail-proto", &[("thoxmail-testkit", Dev, true)])]).is_empty());
    // testkit itself may use anything up to L5 but not L6 crates.
    assert!(check(&[c("thoxmail-testkit", &[("thoxmail-engine", Normal, true)])]).is_empty());
    assert!(!check(&[c("thoxmail-testkit", &[("thoxmail-ui-egui", Normal, true)])]).is_empty());
}

#[test]
fn apps_and_xtask_exempt() {
    for app in ["thoxmail", "thoxmail-cli", "thoxmail-web", "xtask"] {
        assert!(check(&[c(app, &[("egui", Normal, false), ("thoxmail-ui-egui", Normal, true)])]).is_empty());
    }
}

#[test]
fn dispatch2_is_for_the_apps_alone() {
    assert!(check(&[c("thoxmail", &[("dispatch2", Normal, false)])]).is_empty());
    for krate in ["thoxmail-ui-egui", "thoxmail-engine", "thoxmail-time"] {
        let v = check(&[c(krate, &[("dispatch2", Normal, false)])]);
        assert!(matches!(&v[..], [Violation::AppOnly { dep, .. }] if dep == "dispatch2"), "{krate}: {v:?}");
    }
}

#[test]
fn the_jmap_client_sits_at_layer_3() {
    assert_eq!(classify("thoxmail-jmap"), Some(Class::Layer(3)));
    // It may use what is below it...
    let below = [("thoxmail-time", Normal, true), ("thoxmail-model", Normal, true), ("thoxmail-mime", Normal, true), ("serde_json", Normal, false)];
    assert!(check(&[c("thoxmail-jmap", &below)]).is_empty());
    // ... and nothing at its own layer or above it, in the code or in the tests.
    for (dep, kind, to) in [("thoxmail-net", Normal, 3), ("thoxmail-proto", Normal, 3), ("thoxmail-engine", Dev, 4), ("thoxmail-ui-egui", Normal, 6)]
    {
        let v = check(&[c("thoxmail-jmap", &[(dep, kind, true)])]);
        assert!(matches!(v[..], [Violation::Upward { from: 3, to: t, .. }] if t == to), "{dep}: {v:?}");
    }
    // The engine and the front end may use it.
    assert!(check(&[c("thoxmail-engine", &[("thoxmail-jmap", Normal, true)])]).is_empty());
    assert!(check(&[c("thoxmail-ui-egui", &[("thoxmail-jmap", Normal, true)])]).is_empty());
}

#[test]
fn the_ews_client_sits_at_layer_3() {
    assert_eq!(classify("thoxmail-ews"), Some(Class::Layer(3)));
    // It may use what is below it...
    let below = [("thoxmail-model", Normal, true), ("thoxmail-mime", Normal, true), ("quick-xml", Normal, false)];
    assert!(check(&[c("thoxmail-ews", &below)]).is_empty());
    // ... and nothing at its own layer or above it, in the code or in the tests.
    for (dep, kind, to) in [("thoxmail-net", Normal, 3), ("thoxmail-jmap", Normal, 3), ("thoxmail-engine", Dev, 4), ("thoxmail-ui-egui", Normal, 6)] {
        let v = check(&[c("thoxmail-ews", &[(dep, kind, true)])]);
        assert!(matches!(v[..], [Violation::Upward { from: 3, to: t, .. }] if t == to), "{dep}: {v:?}");
    }
    // The engine may use it.
    assert!(check(&[c("thoxmail-engine", &[("thoxmail-ews", Normal, true)])]).is_empty());
}

#[test]
fn link_uses_names_and_not_the_other_way() {
    assert_eq!(classify("thoxmail-link"), Some(Class::Layer(0)));
    assert!(check(&[c("thoxmail-link", &[("thoxmail-names", Normal, true)])]).is_empty());
    // `names` stays standalone: it may use no workspace crate.
    let v = check(&[c("thoxmail-names", &[("thoxmail-link", Normal, true)])]);
    assert!(matches!(&v[..], [Violation::StandaloneHasWorkspaceDep { dep, .. }] if dep == "thoxmail-link"), "{v:?}");
    // The order is for these two alone: another crate at layer 0 may not use `link`.
    let v = check(&[c("thoxmail-time", &[("thoxmail-link", Normal, true)])]);
    assert!(matches!(v[..], [Violation::Upward { from: 0, to: 0, .. }]), "{v:?}");
}

#[test]
fn metadata_parsing() {
    let meta: Value = serde_json::from_str(
        r#"{"packages":[
            {"name":"thoxmail-model","dependencies":[
                {"name":"thoxmail-time","kind":null,"path":"/x/crates/time"},
                {"name":"serde","kind":null},
                {"name":"proptest","kind":"dev"}]},
            {"name":"thoxmail-time","dependencies":[]}
        ]}"#,
    )
    .unwrap();
    let g = from_metadata(&meta).unwrap();
    assert_eq!(g.len(), 2);
    let doc = g.iter().find(|c| c.name == "thoxmail-model").unwrap();
    assert!(doc.deps[0].workspace && !doc.deps[1].workspace);
    assert_eq!(doc.deps[2].kind, Dev);
    assert!(check(&g).is_empty());
}

#[test]
fn the_mailbox_adapter_uses_the_reader_and_not_the_other_way() {
    assert_eq!(classify("thoxmail-mime-model"), Some(Class::Layer(2)));
    assert!(check(&[c("thoxmail-mime-model", &[("thoxmail-mime", Normal, true), ("thoxmail-model", Normal, true)])]).is_empty());
    let v = check(&[c("thoxmail-mime", &[("thoxmail-mime-model", Normal, true)])]);
    assert!(matches!(v[..], [Violation::Upward { from: 2, to: 2, .. }]), "{v:?}");
    // `ber` stands on its own.
    let v = check(&[c("thoxmail-ber", &[("thoxmail-time", Normal, true)])]);
    assert!(matches!(&v[..], [Violation::StandaloneHasWorkspaceDep { .. }]), "{v:?}");
}
