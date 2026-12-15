#[path = "../examples/inventory.rs"]
mod repository;

#[test]
fn repository_inputs_outside_validation() {
    let actual = repository::inventory().unwrap();
    let expected = include_str!("fixtures/inventory/other.tsv");
    let mut rows = actual.lines();
    for row in expected.lines() {
        assert_eq!(
            rows.next(),
            Some(row),
            "check cargo run --offline --locked -j1 --example inventory"
        );
    }
    assert_eq!(
        rows.next(),
        None,
        "new inputs outside the secondary inventory"
    );
}
