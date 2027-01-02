//! These controls use saved receipts on the qualification host. They never run a solver.
use super::{history, trajectory::calls, Plan, Selection};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
};

#[test]
#[ignore = "requires private copies of the frozen PBS controls"]
fn shared_review_receipts() {
    let work = PathBuf::from(std::env::var_os("GROOVE_REVIEW_CONTROLS").unwrap());
    let names = [
        "A(c)".to_owned(),
        "A(q)".to_owned(),
        "A(c!1).A(q!1)".to_owned(),
    ];
    for (case, joins, attempts) in [("study", 0, 9), ("recovery", 1, 13)] {
        let root = work.join(case);
        let plan = Plan::open(&root).unwrap();
        let before = plan.status_json(&root).unwrap();
        let count = || {
            plan.status(&root)
                .unwrap()
                .iter()
                .map(|t| t.history.len())
                .sum::<usize>()
        };
        assert_eq!(count(), attempts);
        calls::CHAINS.set(0);
        calls::JOINS.set(0);
        calls::ENSEMBLES.set(0);
        let review = plan
            .review_columns(&root, &names, &Selection::All, false)
            .unwrap();
        let actual = (
            calls::CHAINS.get(),
            calls::JOINS.get(),
            calls::ENSEMBLES.get(),
            calls::LAUNCHES.load(Ordering::Relaxed),
        );
        println!("{case} attempts={attempts} (chains, joins, ensembles, launches) = {actual:?}");
        assert_eq!(actual, (9, joins, 3, 0));
        assert_eq!(review.traces.len(), 9);
        assert_eq!(review.reports.len(), 3);
        let t = review.trace("c001-r001").unwrap();
        if case == "recovery" {
            assert_eq!(t.selected, 2); // attempt 3 is a replay
            assert_eq!(
                t.origins(3)
                    .map(|(s, r)| (s.attempt, s.parent, r))
                    .collect::<Vec<_>>(),
                [(1, None, 3), (2, Some(1), 1)]
            );
            assert_eq!(
                t.origins(4)
                    .map(|(s, r)| (s.attempt, r))
                    .collect::<Vec<_>>(),
                [(2, 2)]
            );
            assert_eq!(review.trace("c002-r002").unwrap().selected, 2); // failed then retried
            assert_eq!(review.trace("c003-r003").unwrap().selected, 2); // cancelled then retried
            assert_eq!(t.segments[0].revision, None);
            assert_eq!(t.segments[1].job.as_deref(), Some("382137.bcm11"));
        }
        for (i, report) in review.reports.iter().enumerate() {
            assert_eq!(report.status.as_ref(), before);
            assert_eq!(report.column, names[i]);
            assert_eq!(report.rows, [1, 2, 3, 4, 5]);
            assert_eq!(report.times, ["0", "3e-07", "6e-07", "9e-07", "1.2e-06"]);
            let low = &report.groups[0];
            let bond = i == 2;
            assert_eq!(
                low.observations[0].counts,
                if bond {
                    [0, 1, 0, 1, 0]
                } else {
                    [3, 2, 3, 2, 3]
                }
            );
            assert_eq!(low.points[1].percent.is_none(), bond);
            assert!(report
                .groups
                .iter()
                .all(|g| g.observations.len() == 3 && g.points.len() == 5));
            assert_eq!(report.slopes.len(), 5);
            fs::write(work.join(format!("{case}-{i}.json")), report.json()).unwrap();
        }
        assert_eq!(plan.status_json(&root).unwrap(), before);
        assert_eq!(count(), attempts);
        assert!(review.check_destination(&root.join("nested")).is_err());
        let lease = history::lease(&root, &plan).unwrap();
        assert!(plan
            .review_columns(&root, &names, &Selection::All, true)
            .unwrap_err()
            .contains("writer"));
        drop(lease);
        let stopped = AtomicBool::new(true);
        assert!(plan
            .review_until(&root, &names, &Selection::All, true, &stopped)
            .unwrap_err()
            .contains("cancelled"));
        let projected = review.saved_row(2).unwrap();
        assert_eq!(
            projected.json(),
            plan.review_columns(&root, &names, &Selection::Row(2), false)
                .unwrap()
                .json()
        );
        assert!(projected.saved_row(1).is_err());
        let bundle = work.join(format!("portable {case} β"));
        review.export(&bundle).unwrap();
        let moved = work.join(format!("moved {case} β"));
        fs::rename(&bundle, &moved).unwrap();
        assert_eq!(plan.read_review(&moved).unwrap(), review.json());
        if case == "study" {
            // Simulate a rendering error after creating the shared files.
            let mut broken = review;
            broken.reports[1].column.push('\u{ffff}');
            let dst = work.join("interrupted-export");
            assert!(broken
                .export(&dst)
                .unwrap_err()
                .contains("incomplete export"));
            assert!(dst.join("columns/0001/comparison.json").is_file());
            assert!(!dst.join("index.json").exists());
            assert!(plan.read_review(&dst).unwrap_err().contains("incomplete"));
        }
        assert_eq!(calls::LAUNCHES.load(Ordering::Relaxed), 0);
    }
}
