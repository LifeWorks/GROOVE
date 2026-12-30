use super::study::{Request, Study};
use nerdss_rs::analysis::motion::Format;
use std::{path::PathBuf, sync::atomic::AtomicBool};
static FLAG: AtomicBool = AtomicBool::new(false);
const RUNNING: &AtomicBool = &FLAG;

#[test]
#[ignore = "uses the actual solver output in the PBS trajectory fixture"]
fn compare_recorded_trajectories() {
    let root = PathBuf::from(std::env::var_os("TRAJECTORY_TEST_DATA").unwrap());
    let open = |name: &str, source, history| {
        Study::open(
            &Request {
                path: root.join(name),
                model: None,
                source: Some(source),
                history,
            },
            RUNNING,
        )
        .unwrap()
    };
    for format in [Format::Pdb, Format::Xyz] {
        let full = open("direct/1", format, false);
        let parts = open("split/1/finish", format, true);
        assert_eq!(parts.items.len(), 5);
        assert_eq!(parts.parts(), 2);
        assert_eq!(full.counts.times, parts.counts.times);
        assert_eq!(full.counts.columns, parts.counts.columns);
        assert_eq!(parts.nearest(0.5), 2);
        assert_eq!(parts.nearest(0.15), 0);
        assert_eq!(parts.nearest(50.), 4);
        for i in [4, 3, 0, 2, 1] {
            let a = full.read(i, RUNNING).unwrap();
            let b = parts.read(i, RUNNING).unwrap();
            assert_eq!(a.frame, b.frame);
            assert_eq!(parts.items[i].us, Some(i as f64 * 0.3));
            assert_eq!(parts.items[i].us, full.items[i].us);
            assert_eq!(b.details.warning, "");
            assert_eq!(b.details.bond_data_recorded, matches!(i, 1 | 2 | 4));
            if i == 1 {
                assert_eq!(b.details.links.len(), 1);
                assert_eq!(b.details.sizes.iter().sum::<usize>(), 5);
                assert!(b.details.ids.iter().all(Option::is_some));
                assert_eq!(b.details.evidence, "COMPLEXES + checkpoint");
            }
            if i == 3 {
                assert!(b.details.links.is_empty());
                assert_eq!(b.details.bond_label(true, 0), "No bond data");
                assert!(b.details.ids.iter().all(Option::is_none));
                assert_eq!(
                    b.details.sizes.iter().sum::<usize>(),
                    if format == Format::Pdb { 5 } else { 0 }
                );
            }
            if i == 2 {
                assert_eq!(b.details.bond_label(true, 0), "0 bonds shown");
                assert_eq!(b.details.bond_label(false, 0), "Bonds hidden");
                assert_eq!(b.details.sizes, [1, 1, 1])
            }
            println!(
                "{format:?} step {i}, {:?} µs, {} members, {} bonds, {}",
                parts.items[i].us,
                b.frame.molecules.len(),
                b.details.links.len(),
                b.details.evidence
            )
        }
        let just_end = open("split/1/finish", format, false);
        assert_eq!(just_end.items[0].us, Some(0.3));
    }
    let p = Study::open(
        &Request {
            path: root.join("split/1/finish/DATA/PDB/3.pdb"),
            ..Request::default()
        },
        RUNNING,
    )
    .unwrap();
    assert_eq!(p.items[p.initial].step, 3);
    let copied = root.join("frames alone");
    std::fs::create_dir(&copied).unwrap();
    let loose = copied.join("3.pdb");
    std::fs::copy(root.join("split/1/finish/DATA/PDB/3.pdb"), &loose).unwrap();
    let only = Study::open(
        &Request {
            path: loose.clone(),
            ..Default::default()
        },
        RUNNING,
    )
    .unwrap();
    assert_eq!(only.items.len(), 1);
    assert_eq!(only.items[0].us, None);
    assert_eq!(
        only.read(0, RUNNING).unwrap().frame,
        p.read(p.initial, RUNNING).unwrap().frame
    );
    let external = Study::open(
        &Request {
            path: loose,
            model: Some(root.join("direct/1/model.inp")),
            ..Default::default()
        },
        RUNNING,
    )
    .unwrap();
    assert_eq!(external.items[0].us, Some(3.0 * 0.3));
    println!("PASS standalone numbered PDB, iteration-only and explicit input clock");
    let xyz = open("states/1", Format::Xyz, false);
    let last = xyz.read(xyz.items.len() - 1, RUNNING).unwrap();
    assert_eq!(last.details.warning, "");
    assert_eq!(last.details.states.len(), 12);
    assert!(
        last.details
            .states
            .iter()
            .all(|row| row == &["ser~P"] || row == &["ser~U"])
    );
    assert!(
        xyz.read(0, RUNNING)
            .unwrap()
            .details
            .states
            .iter()
            .all(|row| row.is_empty())
    );
    println!(
        "PASS both trajectory formats, restart boundary, explicit links and checkpoint states"
    );
}

#[test]
#[ignore = "uses the actual solver output in the PBS trajectory fixture"]
fn filter_pick_and_export() {
    use super::{
        export::{Export, Rows},
        raster::render,
        scene::{Filter, Scene},
    };
    let p = PathBuf::from(std::env::var_os("TRAJECTORY_TEST_DATA").unwrap());
    let study = Study::open(
        &Request {
            path: p.join("split/1/finish"),
            source: Some(Format::Xyz),
            history: true,
            model: None,
        },
        RUNNING,
    )
    .unwrap();
    let obs = study.read(1, RUNNING).unwrap();
    let mut opt = Scene::default();
    opt.camera.fit(&obs.frame);
    opt.include(&obs.frame);
    let selected = obs.details.links[0].a[0];
    opt.selected = Some(selected);
    opt.filter = Filter::Cluster;
    let image = render(&obs, &opt, [700, 440], RUNNING).unwrap();
    assert_eq!(image.count, 2);
    assert_eq!(image.links, 1);
    assert!(image.owners.contains(&(selected as u32)));
    let path = p.join("snapshot");
    let package = Export::new(Rows::Group, 2400, 1.6, &study.items[1]);
    package.write(&path, &obs, &opt, RUNNING).unwrap();
    assert!(package.write(&path, &obs, &opt, RUNNING).is_err());
    assert_eq!(
        std::fs::read_to_string(path.join("coordinates.csv"))
            .unwrap()
            .lines()
            .count(),
        7
    );
    println!("PASS rendered complex, selected 2 members and 4 sites, retained existing folder");
}
