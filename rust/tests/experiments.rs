use nerdss_rs::experiment::Plan;
use std::path::Path;

fn freeze(settings: &str) -> Result<Plan, String> {
    Plan::from_design(
        &format!(
            r#"{{"format":"groove-design/1","input":"model.inp","coordinates":"coords.txt","column":"A(c)","replicas":3,{settings}}}"#
        ),
        Path::new("tests/fixtures/sites/replay"),
    )
}
const SCAN: &str = r#""scan":{"field":"offRatekb","values":[500000000,1000000000,1500000000],"names":["low","baseline","high"]}"#;

#[test]
fn immutable_inputs_and_independent_seeds() {
    let p = freeze(&format!(r#"{SCAN},"seed":123,"jobs":2"#)).unwrap();
    assert_eq!(p.baseline(), 1);
    assert_eq!(p.until(), 4);
    assert_eq!(p.jobs(), 2);
    let g = p.conditions();
    let original = include_str!("fixtures/sites/replay/model.inp");
    assert_eq!(g[1].model.files()["model.inp"], original);
    assert_eq!(
        g[0].model.files()["model.inp"],
        original.replace("1000000000.0", "500000000")
    );
    assert_eq!(
        g[2].model.files()["model.inp"],
        original.replace("1000000000.0", "1500000000")
    );
    assert_eq!(g[2].seeds, [129, 130, 131]);
    assert_eq!(g[0].changes[0].unit, Some("s^-1"));
    assert_eq!(p.json(), Plan::load(&p.json()).unwrap().json());
    assert!(Plan::load(&p.json().replace("500000000", "510000000")).is_err());
    assert!(p.preview(Some(Path::new("."))).is_err());
    let a = freeze(SCAN).unwrap();
    assert_eq!(a.json(), Plan::load(&a.json()).unwrap().json());
    assert!(freeze(&format!(r#"{SCAN},"seeds":[0,1,2,3,4,5,6,7,4357]"#))
        .unwrap_err()
        .contains("effective"));
    assert!(freeze(&format!(r#"{SCAN},"seed":4294967294"#)).is_err());
}

#[test]
fn explicit_edits_are_scoped_and_checked_together() {
    let sets = r#""conditions":[{"name":"base","edits":[]},{"name":"two","edits":[{"section":"reactions","field":"offRatekb","value":500000000},{"reaction":"A(c)+A(q)<->A(c!1).A(q!1)","field":"onRate3Dka","value":20000000}]}]"#;
    let p = freeze(sets).unwrap();
    assert_eq!(p.conditions()[1].changes.len(), 2);
    assert_eq!(p.conditions()[0].changes.len(), 0);
    for invalid in [
        sets.replace("onRate3Dka", "offRatekb"),
        sets.replace("20000000", "-3"),
        sets.replace("20000000", r#""2+2""#),
        sets.replace("two", "base"),
        sets.replace("offRatekb", "missing"),
        sets.replace("A(c)+A(q)", "other"),
        SCAN.replace("1500000000", "500000000.0"),
        SCAN.replace("1000000000", "2"),
        SCAN.replace("500000000", "1e999"),
        SCAN.replace("offRatekb", "timeWrite"),
    ] {
        assert!(freeze(&invalid).is_err(), "{invalid}")
    }
}

#[test]
fn studio_scan_uses_the_cli_snapshot_and_solver_columns() {
    let p = freeze(&format!(r#"{SCAN},"seed":123,"jobs":2"#)).unwrap();
    let base = p.conditions()[p.baseline()].model.clone();
    assert_eq!(base.count_columns(), ["A(c)", "A(q)", "A(c!1).A(q!1)"]);
    assert_eq!(p.headings(), base.count_columns());
    assert_eq!(p.role("A(q)"), "post_hoc");
    assert_eq!(p.role(p.column()), "planned");
    let before = p.json();
    p.check_columns(&["A(q)".into(), "A(c)".into()]).unwrap();
    assert_eq!(p.json(), before);
    let fields = Plan::scan_fields(&base).unwrap();
    let k = fields.iter().find(|v| v.field == "offRatekb").unwrap();
    assert_eq!(k.before, "1000000000.0");
    assert_eq!(k.unit, Some("s^-1"));
    assert_eq!(k.reaction.as_deref(), Some("A(c) + A(q) <-> A(c!1).A(q!1)"));
    let text = format!(r#"{{"column":"A(c)","replicas":3,{SCAN},"seed":123,"jobs":2}}"#);
    assert_eq!(
        Plan::from_model(base.clone(), &text).unwrap().json(),
        p.json()
    );
    assert!(Plan::from_model(base, &text.replace("A(c)", "X"))
        .unwrap_err()
        .contains("column"));
}
