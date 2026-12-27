#[path = "../examples/inventory.rs"]
mod repository;

#[test]
fn repository_inputs_outside_validation() {
    let actual = repository::inventory().unwrap();
    let expected = include_str!("fixtures/inventory/other.tsv");
    let mut rows = actual.lines();
    // Keep the historical inventory intact. Only the two exact old rows
    // affected by #529 have a different result with the restored sibling.
    let mut repaired = 0;
    for row in expected.lines() {
        let row = match row {
            "sample_inputs/clathrin_pioneer/parms.inp\tfresh\t3\t41\tmissing template pip2.mol" => {
                repaired += 1;
                "sample_inputs/clathrin_pioneer/parms.inp\tfresh\t3\t41\tok"
            }
            "sample_inputs/clathrin_pioneer/parmsMacroRate.inp\tfresh\t3\t41\tmissing template pip2.mol" => {
                repaired += 1;
                concat!(
                    "sample_inputs/clathrin_pioneer/parmsMacroRate.inp\tfresh\t3\t41\t",
                    "reaction line 184: inconsistent release rates for one product ",
                    "(10.001708261418417 and 11.018049633069186)"
                )
            }
            _ => row,
        };
        assert_eq!(
            rows.next(),
            Some(row),
            "check cargo run --offline --locked -j1 --example inventory"
        );
    }
    assert_eq!(repaired, 2);
    assert_eq!(
        rows.next(),
        None,
        "new inputs outside the secondary inventory"
    );
}
