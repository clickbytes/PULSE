use super::*;

#[test]
fn a_typed_range_fills_an_empty_scope_and_never_replaces_one() {
    let l = Lang(false);
    let mut draft = Buffer::default();
    draft.narrow("seed", "s ∈ [-0.01, 0.01]", l).unwrap();
    assert_eq!(draft.claim.study, "seed");
    assert!(draft.narrow("seed", "s ∈ [0, 0.01]", l).is_err());
    assert_eq!(draft.claim.scope, "s ∈ [-0.01, 0.01]");

    let mut other = Buffer::default();
    other.claim.study = "synapse".into();
    other.claim.title = "Latency".into();
    assert!(other.narrow("seed", "s ∈ [0, 0.01]", l).is_err());
    assert!(other.claim.scope.is_empty());
}
