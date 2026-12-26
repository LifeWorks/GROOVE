#[path = "common/assembly_domains.rs"]
mod assembly_domains;
#[path = "common/assembly_origins.rs"]
mod assembly_origins;
mod common;
#[path = "common/line_edit.rs"]
mod line_edit;
#[path = "common/point_origins.rs"]
mod point_origins;
#[path = "common/space_contract.rs"]
mod space_contract;
use nerdss_rs::distributed::{space::Grid, Exchange};
use std::sync::mpsc::{channel, Receiver, Sender};

struct Team {
    rank: usize,
    send: Vec<Sender<Vec<u8>>>,
    receive: Vec<Receiver<Vec<u8>>>,
}
impl Exchange for Team {
    fn rank(&self) -> usize {
        self.rank
    }
    fn size(&self) -> usize {
        self.send.len()
    }
    fn gather(&mut self, local: &[u8]) -> Result<Vec<Vec<u8>>, String> {
        assert!(
            local.starts_with(b"NRSA\x01")
                || local.strip_prefix(b"NRPO\x01").is_some_and(|fields| {
                    fields.len() == 32
                        || (self.rank == 0 && fields.len() >= 48 && fields.len().is_multiple_of(8))
                })
                || local.strip_prefix(b"NRGI\x03").is_some_and(|fields| {
                    // Model, seed and grid on each rank. Only the root
                    // appends writer, step, next ID and optional clocks.
                    if self.rank == 0 {
                        fields.len() >= 8 * 8 && fields.len().is_multiple_of(8)
                    } else {
                        fields.len() == 5 * 8
                    }
                })
                || local
                    .strip_prefix(b"NRAC\x04")
                    .is_some_and(|v| v.len() == 16)
                || (self.rank == 0 && local.len() == 56 && local[32..].starts_with(b"NRTIME01"))
                || matches!(local.len(), 0 | 1 | 8 | 32 | 12288)
        );
        self.route(vec![local.to_vec(); self.size()])
    }
    fn route(&mut self, data: Vec<Vec<u8>>) -> Result<Vec<Vec<u8>>, String> {
        assert_eq!(data.len(), self.size());
        for (dst, packet) in self.send.iter().zip(data) {
            dst.send(packet).map_err(|e| e.to_string())?;
        }
        self.receive
            .iter()
            .map(|src| src.recv().map_err(|e| e.to_string()))
            .collect()
    }
}
#[test]
fn contact_ownership_and_migration() {
    for n in [1, 2, 4, 8, 16] {
        let teams = make_teams(n);
        std::thread::scope(|s| {
            for mut team in teams {
                s.spawn(move || space_contract::contract(&mut team).unwrap());
            }
        });
    }
}
fn make_teams(n: usize) -> Vec<Team> {
    let mut teams: Vec<_> = (0..n)
        .map(|rank| Team {
            rank,
            send: vec![],
            receive: vec![],
        })
        .collect();
    for i in 0..n {
        for j in 0..n {
            let (tx, rx) = channel();
            teams[i].send.push(tx);
            teams[j].receive.push(rx);
        }
    }
    teams
}
#[test]
fn transitive_rigid_contact_regions() {
    use nerdss_rs::distributed::space::{Envelope, Region};
    // Each consecutive pair just touches. A split body with id 5
    // extends the chain to an otherwise isolated neighbor.
    let mut bounds: Vec<_> = (0..8)
        .map(|i| Envelope {
            id: 12 - i,
            center: [2. * i as f64 - 7., -2., -2.],
            radius: 1.,
        })
        .collect();
    for (id, center, radius) in [
        (5, [2., 2., 2.], 1.),
        (20, [2., 4., 2.], 1.),
        (1, [3.8, 3.8, 3.8], 1.),
        (0, [-5., 4., 4.], 0.),
        (33, [-5., 4., 4.], 0.),
    ] {
        bounds.push(Envelope { id, center, radius });
    }
    for shape in [[1, 1, 1], [2, 1, 1], [8, 1, 1], [4, 2, 2]] {
        let n = shape.iter().product();
        let grid = Grid::new([16., 12., 12.], shape).unwrap();
        let owner = |id: u64| grid.owner(bounds.iter().find(|e| e.id == id).unwrap().center);
        std::thread::scope(|s| {
            for mut team in make_teams(n) {
                let mut local: Vec<_> = bounds
                    .iter()
                    .copied()
                    .filter(|b| owner(b.id) == team.rank())
                    .collect();
                let grid = &grid;
                s.spawn(move || {
                    for _ in 0..2 {
                        let actual = grid.contact_regions(&mut team, &local).unwrap();
                        let expected = local
                            .iter()
                            .map(|e| {
                                let id = match e.id {
                                    0 | 33 => 0,
                                    1 => 1,
                                    _ => 5,
                                };
                                (
                                    e.id,
                                    Region {
                                        id,
                                        owner: owner(id),
                                    },
                                )
                            })
                            .collect();
                        assert_eq!(actual, expected);
                        local.reverse();
                    }
                    assert!(grid.contact_regions(&mut team, &[]).unwrap().is_empty());
                });
            }
        });
    }
}

#[test]
fn boundary_conventions() {
    let grid = Grid::new([20., 12., 6.], [4, 2, 2]).unwrap();
    assert_eq!(grid.owner([-10., -6., -3.]), 0);
    assert_eq!(grid.owner([0.; 3]), 14);
    assert_eq!(grid.owner([10., 6., 3.]), 15);
    assert!(Grid::new([20.; 3], [0, 2, 2]).is_err());
}
fn run_owners(n: usize) -> Vec<Vec<nerdss_rs::distributed::space::Group>> {
    point_frames(n, "distributed", 1, 3)
}

fn point_frames(
    n: usize,
    case: &str,
    seed: u32,
    count: u64,
) -> Vec<Vec<nerdss_rs::distributed::space::Group>> {
    let model = nerdss_rs::Model::load(format!("tests/fixtures/pair/{case}.inp")).unwrap();
    point_frames_model(n, &model, case, seed, count)
}

fn point_frames_model(
    n: usize,
    model: &nerdss_rs::Model,
    case: &str,
    seed: u32,
    count: u64,
) -> Vec<Vec<nerdss_rs::distributed::space::Group>> {
    let path = format!("tests/fixtures/pair/{case}.txt");
    point_frames_file(n, model, path.as_ref(), seed, count)
}

fn point_frames_file(
    n: usize,
    model: &nerdss_rs::Model,
    path: &std::path::Path,
    seed: u32,
    count: u64,
) -> Vec<Vec<nerdss_rs::distributed::space::Group>> {
    use nerdss_rs::distributed::space::Dynamics;
    let last = model.last_iteration().min(16);
    let mut frames = vec![Vec::new(); last as usize + 1];
    std::thread::scope(|s| {
        let jobs: Vec<_> = make_teams(n)
            .into_iter()
            .map(|mut team| {
                s.spawn(move || {
                    let mut state =
                        Dynamics::start(model, seed, Some(path), [n, 1, 1], &mut team).unwrap();
                    let mut rows = vec![];
                    for step in 0..=last {
                        if step > 0 {
                            state.advance(&mut team).unwrap();
                        }
                        rows.push(state.domain().owned().cloned().collect::<Vec<_>>());
                    }
                    rows
                })
            })
            .collect();
        for job in jobs {
            for (step, local) in job.join().unwrap().into_iter().enumerate() {
                frames[step].extend(local);
            }
        }
    });
    for frame in &mut frames {
        frame.sort_by_key(|g| g.id());
        let mut ids: Vec<_> = frame
            .iter()
            .flat_map(|g| g.members().iter().map(|p| p.id))
            .collect();
        ids.sort();
        assert!(ids.into_iter().eq(0..count));
    }
    frames
}
#[test]
fn competing_owners_match_one_rank_with_histories() {
    let reference = run_owners(1);
    assert_eq!(reference[1].len(), 2);
    assert!(reference[2..].iter().any(|f| f.len() == 3));
    for n in [2, 4] {
        assert_eq!(run_owners(n), reference);
    }
}

#[test]
fn competing_rules_select_their_own_radii_and_release_rates() {
    use std::collections::BTreeSet;
    let mut products = BTreeSet::new();
    for seed in [1, 17, 123, 832] {
        let frames = point_frames(1, "distributed_many", seed, 8);
        let mut retained = BTreeSet::new();
        for frame in &frames {
            let mut stable = BTreeSet::new();
            for group in frame {
                if let [a, b] = group.members() {
                    let pair = (a.kind, b.kind);
                    let radius = match pair {
                        (0, 0) => {
                            stable.insert((a.id, b.id));
                            1.
                        }
                        (0, 1) => 2.,
                        (1, 1) => 3.5,
                        _ => unreachable!(),
                    };
                    products.insert(pair);
                    let dsq: f64 = (0..3)
                        .map(|i| (a.position[i] - b.position[i]).powi(2))
                        .sum();
                    assert!((dsq.sqrt() - radius).abs() < 1e-9);
                }
            }
            assert!(retained.is_subset(&stable));
            retained = stable;
        }
        // Isolated R-R contacts always release on the following step.
        let bound = |step: usize| {
            frames[step]
                .iter()
                .any(|g| g.id() == 6 && g.members().len() == 2)
        };
        assert!(bound(1) && !bound(2));
        for n in [2, 4] {
            assert_eq!(point_frames(n, "distributed_many", seed, 8), frames);
        }
    }
    assert_eq!(products, BTreeSet::from([(0, 0), (0, 1), (1, 1)]));
}

#[test]
fn rotating_dimers_keep_bond_vectors_across_owners() {
    let dir = common::Temp::case("pair");
    std::fs::copy("tests/fixtures/pair/distributed_many.inp", dir.input()).unwrap();
    let zero = "Dr      = [0.0,0.0,0.0]";
    dir.replace("A.mol", zero, "Dr = [0.8,0.8,0.8]");
    for mobile_r in [false, true] {
        if mobile_r {
            dir.replace("R.mol", zero, "Dr = [0.1,0.1,0.1]");
        }
        let model = nerdss_rs::Model::load(dir.input()).unwrap();
        let mut seen = [false; 2];
        for seed in [1, 17, 123, 832] {
            let run = |n| point_frames_model(n, &model, "distributed_many", seed, 8);
            let frames = run(1);
            for n in [2, 4] {
                assert_eq!(run(n), frames);
            }
            for steps in frames.windows(2) {
                for group in &steps[0] {
                    let [a, b] = group.members() else { continue };
                    let Some((c, d)) = steps[1].iter().find_map(|g| match g.members() {
                        [c, d] if (a.id, b.id) == (c.id, d.id) => Some((c, d)),
                        _ => None,
                    }) else {
                        continue;
                    };
                    let mut change = 0.;
                    let mut length2 = 0.;
                    for k in 0..3 {
                        let v = c.position[k] - d.position[k];
                        length2 += v * v;
                        change += (v - (a.position[k] - b.position[k])).powi(2);
                    }
                    // R-R always splits. A fixed R removes the rotational
                    // mobility of a heterodimer without pinning its center.
                    assert_eq!(a.kind, 0);
                    assert!((length2.sqrt() - [1., 2.][b.kind]).abs() < 1e-9);
                    assert_eq!(change > 1e-18, mobile_r || b.kind == 0);
                    seen[b.kind] = true;
                }
            }
        }
        assert_eq!(seen, [true; 2]);
    }
}

#[test]
fn migrated_dimer_shards_survive_repartition_and_empty_owners() {
    use nerdss_rs::{distributed::space::Dynamics, Model};
    let root = std::env::temp_dir().join(format!(
        "groove-domains-{}-{:?}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let dir = &root;
    let model = &Model::load("tests/fixtures/pair/distributed.inp").unwrap();
    let reference = run_owners(1);
    std::thread::scope(|s| {
        for mut team in make_teams(2) {
            s.spawn(move || {
                let mut run = Dynamics::start(
                    model,
                    1,
                    Some("tests/fixtures/pair/distributed.txt".as_ref()),
                    [2, 1, 1],
                    &mut team,
                )
                .unwrap();
                for _ in 0..3 {
                    run.advance(&mut team).unwrap();
                }
                run.save(&mut team, dir).unwrap();
            });
        }
    });
    for n in [1, 2, 4] {
        let mut last = std::thread::scope(|s| {
            let jobs: Vec<_> = make_teams(n)
                .into_iter()
                .map(|mut team| {
                    s.spawn(move || {
                        let mut run =
                            Dynamics::resume(model, &dir.join("manifest"), [n, 1, 1], &mut team)
                                .unwrap();
                        assert_eq!(run.iteration(), 3);
                        run.rebalance(&mut team).unwrap();
                        for _ in 3..16 {
                            run.advance(&mut team).unwrap();
                        }
                        run.domain().owned().cloned().collect::<Vec<_>>()
                    })
                })
                .collect();
            jobs.into_iter()
                .flat_map(|j| j.join().unwrap())
                .collect::<Vec<_>>()
        });
        last.sort_by_key(|g| g.id());
        assert_eq!(last, reference[16]);
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn exchange_profile_covers_only_solver_steps() {
    use nerdss_rs::{cli, distributed::ExchangeProfile};
    use std::fs;
    #[derive(Default)]
    struct Local(Option<ExchangeProfile>);
    impl Exchange for Local {
        fn rank(&self) -> usize {
            0
        }
        fn size(&self) -> usize {
            1
        }
        fn begin_exchange_profile(&mut self) -> Result<(), String> {
            assert!(self.0.is_none());
            self.0 = Some(ExchangeProfile::default());
            Ok(())
        }
        fn finish_exchange_profile(&mut self) -> Result<ExchangeProfile, String> {
            Ok(self.0.take().unwrap())
        }
        fn route(&mut self, data: Vec<Vec<u8>>) -> Result<Vec<Vec<u8>>, String> {
            if let Some(profile) = &mut self.0 {
                profile.alltoall_calls += 2;
                profile.idle_routes += 1;
                assert_eq!(data, [Vec::<u8>::new()]);
            }
            Ok(data)
        }
        fn gather(&mut self, local: &[u8]) -> Result<Vec<Vec<u8>>, String> {
            if let Some(profile) = &mut self.0 {
                assert_eq!(local.len(), 1);
                profile.allgather_calls += 2;
            }
            Ok(vec![local.to_vec()])
        }
    }
    let root = std::env::temp_dir().join(format!("groove-exchange-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let run = |name: &str, mode: &[&str]| {
        let mut team = Local::default();
        let out = root.join(name);
        let args = [
            "-f",
            "tests/fixtures/pair/distributed.inp",
            "-c",
            "tests/fixtures/pair/distributed.txt",
            "--until",
            "3",
            "--out",
            out.to_str().unwrap(),
        ];
        let result = cli::run(
            args.into_iter()
                .chain(mode.iter().copied())
                .map(str::to_owned),
            Some(&mut team),
        );
        assert!(team.0.is_none());
        result
    };
    assert!(run("invalid", &["--profile-exchange"])
        .unwrap_err()
        .contains("requires --distributed"));
    assert!(!root.join("invalid").exists());
    let mut mode = vec!["--distributed", "1x1x1", "--rebalance", "1"];
    run("base", &mode).unwrap();
    assert!(!root.join("base/exchange-0.tsv").exists());
    mode.push("--profile-exchange");
    run("timed", &mode).unwrap();
    assert!(!root.join("timed/startup-0.tsv").exists());
    let only = ["--distributed", "1x1x1", "--profile-startup", "sync"];
    assert!(run("only", &only)
        .unwrap_err()
        .contains("requires --profile-exchange"));
    let mut bad = mode.clone();
    bad.extend(["--profile-startup", "invalid"]);
    assert!(run("bad", &bad).unwrap_err().contains("observe or sync"));
    for label in ["observe", "sync"] {
        let mut flags = mode.clone();
        flags.extend(["--profile-startup", label]);
        run(label, &flags).unwrap();
        let path = root.join(label);
        let record = fs::read_to_string(path.join("startup-0.tsv")).unwrap();
        let row: Vec<_> = record.lines().nth(1).unwrap().split_whitespace().collect();
        assert_eq!(record.lines().count(), 2);
        assert_eq!(row.len(), 7);
        assert_eq!(row[..3], ["0", "0", label]);
        if label == "observe" {
            assert_eq!([row[3], row[6]], ["0", "0"]);
        }
        for file in [
            "particles-0.tsv",
            "events-0.tsv",
            "restart-3/manifest",
            "restart-3/rank-0.bin",
            "exchange-0.tsv",
        ] {
            assert_eq!(
                fs::read(root.join("timed").join(file)).unwrap(),
                fs::read(path.join(file)).unwrap()
            );
        }
    }
    mode.push("--profile-exchange");
    assert!(run("twice", &mode).unwrap_err().contains("repeated"));
    assert!(!root.join("twice").exists());
    for name in [
        "particles-0.tsv",
        "events-0.tsv",
        "restart-3/manifest",
        "restart-3/rank-0.bin",
    ] {
        assert_eq!(
            fs::read(root.join("base").join(name)).unwrap(),
            fs::read(root.join("timed").join(name)).unwrap()
        );
    }
    let read = |file| fs::read_to_string(root.join("timed").join(file)).unwrap();
    let timings = read("exchange-0.tsv");
    let traffic = read("traffic-0.tsv");
    assert_eq!(timings.lines().count(), 4);
    assert_eq!(traffic.lines().count(), 4);
    for (line, original) in timings.lines().zip(traffic.lines()).skip(1) {
        let stats: Vec<_> = line
            .split('\t')
            .map(|s| s.parse::<u64>().unwrap())
            .collect();
        let totals: Vec<_> = original
            .split('\t')
            .map(|s| s.parse::<u64>().unwrap())
            .collect();
        assert_eq!(
            stats,
            [
                totals[0],
                totals[1] * 2,
                totals[4] * 2,
                totals[1],
                0,
                0,
                0,
                0
            ]
        );
    }
    fs::remove_dir_all(root).unwrap();
}

fn run_owner_output(dir: &common::Temp, name: &str, n: usize, extra: bool) {
    use nerdss_rs::cli;
    let coords = "tests/fixtures/pair/distributed_many.txt";
    let input = dir.input();
    let out = dir.0.join(name);
    let grid = format!("{n}x1x1");
    let mut args = vec![
        "--distributed",
        &grid,
        "-f",
        input.to_str().unwrap(),
        "-c",
        coords,
        "-s",
        "17",
        "--until",
        "5",
        "--out",
        out.to_str().unwrap(),
    ];
    if extra {
        args.push("--rank-output");
    }
    std::thread::scope(|s| {
        for mut team in make_teams(n) {
            let args = &args;
            s.spawn(move || cli::run(args.iter().map(|a| a.to_string()), Some(&mut team)).unwrap());
        }
    });
}

#[test]
fn local_output_logs_only_committed_changes_in_reactant_order() {
    use std::fs;
    let dir = common::Temp::case("pair");
    fs::copy("tests/fixtures/pair/distributed_many.inp", dir.input()).unwrap();
    dir.replace(
        "short.inp",
        "timeWrite = 1",
        "timeWrite = 4\n    assocDissocWrite = true",
    );
    run_owner_output(&dir, "logs", 4, false);
    let mut changes = vec![];
    for r in 0..4 {
        let file = dir.0.join(format!("logs/DATA/assoc_dissoc_time_{r}.dat"));
        assert!(file.is_file(), "missing log on rank {r}");
        changes.extend(fs::read_to_string(file).unwrap().lines().map(str::to_owned));
    }
    changes.sort();
    assert_eq!(
        changes,
        [
            "ITR:1,BOND,A,2,0,A,3,0",
            "ITR:1,BOND,R,4,0,A,0,0",
            "ITR:1,BOND,R,6,0,R,7,0",
            "ITR:2,BREAK,R,6,0,R,7,0",
            "ITR:3,BOND,R,6,0,R,7,0",
            "ITR:4,BREAK,R,6,0,R,7,0",
            "ITR:5,BOND,R,6,0,R,7,0",
        ]
    );
}

#[test]
fn local_output_counts_only_owned_points_including_empty_partitions() {
    use std::{fs, process::Command};

    let dir = common::Temp::case("pair");
    fs::copy("tests/fixtures/pair/distributed_many.inp", dir.input()).unwrap();
    for (sigma, label) in [("1.0", "like"), ("2.0", "different"), ("3.5", "like")] {
        let raw = format!("sigma = {sigma}");
        dir.replace(
            "short.inp",
            &raw,
            &format!("{raw}\n    observeLabel = {label}"),
        );
    }
    dir.replace(
        "short.inp",
        "timeWrite = 1",
        "timeWrite = 2\n    pdbWrite = 3",
    );
    let result = dir
        .cmd()
        .args(["-f", "short.inp", "--until", "0", "--out", "control"])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let run = |name, n, extra| run_owner_output(&dir, name, n, extra);
    run("one", 1, true);
    run("four", 4, true);
    run("labels", 1, false);
    let bytes = |path: &str| fs::read(dir.0.join(path)).unwrap();
    let read = |path: &str| String::from_utf8(bytes(path)).unwrap();
    for file in [
        "particles-0.tsv",
        "events-0.tsv",
        "restart-5/rank-0.bin",
        "DATA/observables_time_0.dat",
    ] {
        assert_eq!(
            bytes(&format!("one/{file}")),
            bytes(&format!("labels/{file}"))
        );
    }
    assert!(!dir.0.join("labels/DATA/copy_numbers_time_0.dat").exists());
    for (name, mode) in [
        ("copy_numbers", "counts"),
        ("histogram_complexes", "histogram"),
        ("observables", "counts"),
    ] {
        let merged = |folder: &str, n| {
            let result = Command::new(env!("CARGO_BIN_EXE_nerdss-data"))
                .current_dir(&dir.0)
                .arg(mode)
                .args((0..n).map(|i| format!("{folder}/DATA/{name}_time_{i}.dat")))
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
            result.stdout
        };
        assert_eq!(merged("one", 1), merged("four", 4));
    }
    let counts = read("one/DATA/copy_numbers_time_0.dat");
    assert!(counts.starts_with(&read("control/copy_numbers_time.dat")));
    let labels = read("one/DATA/observables_time_0.dat");
    assert_eq!(labels.lines().next(), Some("Time (s),different,like"));
    assert_eq!(labels.lines().count(), 4);
    for (row, obs) in counts.lines().skip(2).zip(labels.lines().skip(1)) {
        let f: Vec<_> = row.split(',').collect();
        let like = f[3].parse::<usize>().unwrap() + f[5].parse::<usize>().unwrap();
        assert_eq!(obs, format!("{},{},{like}", f[0], f[4]));
    }
    for t in [0, 3, 5] {
        let atoms = (0..4)
            .map(|r| {
                read(&format!("four/PDB/{r}_{t}.cif"))
                    .matches("ATOM ")
                    .count()
            })
            .sum::<usize>();
        assert_eq!(atoms, 16);
    }
    assert_eq!(read("four/PDB/0_0.cif").matches("ATOM ").count(), 0);
    assert!(!dir.0.join("four/PDB/0_2.cif").exists());
}

#[test]
fn local_output_archives_keyed_streams_on_the_default_schedule() {
    use std::fs;
    let dir = common::Temp::case("pair");
    fs::copy("tests/fixtures/pair/distributed_many.inp", dir.input()).unwrap();
    dir.replace(
        "short.inp",
        "timeWrite = 1",
        "timeWrite = 4\n    RNGwrite = true",
    );
    run_owner_output(&dir, "keys", 4, false);
    let folder = dir.0.join("keys");
    for t in [3, 5] {
        let path = folder.join(format!("restart-{t}/manifest"));
        assert!(path.is_file(), "missing stream archive at step {t}");
        let data = fs::read_to_string(path).unwrap();
        assert!(data
            .lines()
            .next()
            .unwrap()
            .ends_with(&format!(" {t} 17 4")));
        assert_eq!(data.lines().count(), 5);
    }
}

#[test]
fn local_output_schedules_bonded_groups_without_rank_tables() {
    use std::fs;
    let dir = common::Temp::case("pair");
    fs::copy("tests/fixtures/pair/distributed_many.inp", dir.input()).unwrap();
    dir.replace(
        "short.inp",
        "timeWrite = 1",
        "timeWrite = 4\n    bondedComplexWrite = 3",
    );
    run_owner_output(&dir, "groups", 4, false);
    let folder = dir.0.join("groups/COMPLEXES");
    assert!(folder.is_dir(), "no requested bonded groups");
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 8);
    for t in [3, 5] {
        let groups = (0..4)
            .map(|r| fs::read_to_string(folder.join(format!("{r}_{t}.json"))).unwrap())
            .collect::<String>();
        assert_eq!(groups.matches("\"bond_types\"").count(), 3);
        assert_eq!(groups.matches("\"molindex1\"").count(), 3);
        assert!(groups.contains(r#""molindex1":1,"molindex2":0,"site1":"r","site2":"a""#));
        assert!(groups.contains("[]\n"));
    }
    let input = fs::read_to_string(dir.input()).unwrap();
    let (before, _) = input.split_once("start reactions").unwrap();
    fs::write(
        dir.input(),
        format!("{before}start reactions\nend reactions\n"),
    )
    .unwrap();
    run_owner_output(&dir, "free", 1, false);
    for t in [3, 5] {
        assert_eq!(
            fs::read_to_string(dir.0.join(format!("free/COMPLEXES/0_{t}.json"))).unwrap(),
            "[]\n"
        );
    }
}

fn run_states(dir: &common::Temp, n: usize, name: &str, start: Option<&str>) {
    run_edited(dir, n, name, start, 5, &[]);
}

fn run_edited(
    dir: &common::Temp,
    n: usize,
    name: &str,
    start: Option<&str>,
    end: u64,
    edits: &[&str],
) {
    let mut args = vec![
        "--distributed".to_owned(),
        format!("{n}x1x1"),
        "-f".into(),
        dir.input().display().to_string(),
        "--out".into(),
        dir.0.join(name).display().to_string(),
        "--rank-output".into(),
        "--rebalance".into(),
        "2".into(),
        "--until".into(),
        end.to_string(),
    ];
    if let Some(source) = start {
        args.extend(["-r".into(), dir.0.join(source).display().to_string()]);
    } else {
        args.extend(["-s".into(), "17".into()]);
        let coords = dir.0.join("start.txt");
        if coords.exists() {
            args.extend(["-c".into(), coords.display().to_string()]);
        }
    }
    for file in edits {
        args.extend(["-a".into(), dir.0.join(file).display().to_string()]);
    }
    std::thread::scope(|s| {
        for mut team in make_teams(n) {
            let args = &args;
            s.spawn(move || nerdss_rs::cli::run(args.iter().cloned(), Some(&mut team)).unwrap());
        }
    });
}

fn state_table(dir: &common::Temp, name: &str, n: usize, table: &str) -> String {
    use std::process::Command;
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_nerdss-data"));
    cmd.current_dir(&dir.0);
    if matches!(table, "domains" | "changes" | "dimer-events") {
        cmd.args([table, "--ranks", &n.to_string(), name]);
    } else {
        cmd.arg(if table == "observables" {
            "observables"
        } else {
            "counts"
        })
        .args((0..n).map(|i| format!("{name}/DATA/{table}_time_{i}.dat")));
    }
    let result = cmd.output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap()
}

#[test]
fn independent_states_keep_shared_observations_across_a_rank_change() {
    use std::fs;
    let dir = common::Temp::new();
    for file in ["A.mol", "B.mol", "C.mol"] {
        fs::copy(
            format!("tests/fixtures/point_types/{file}"),
            dir.0.join(file),
        )
        .unwrap();
    }
    let text = include_str!("fixtures/point_types/states.inp");
    let mut config = String::new();
    for line in text.lines() {
        if line.trim_start().starts_with("rate") {
            config.push_str("    rate = 1e12\n    observeLabel = switches\n");
        } else {
            config.push_str(line);
            config.push('\n');
        }
    }
    fs::write(dir.input(), config).unwrap();
    let run = |n, name, start| run_states(&dir, n, name, start);
    run(1, "one", None);
    run(4, "four", None);
    run(2, "last", Some("four/restart-3/manifest"));
    let merge = |name, n, table| state_table(&dir, name, n, table);
    for table in ["copy_numbers", "observables", "domains"] {
        let all = merge("one", 1, table);
        assert_eq!(all, merge("four", 4, table));
        let resumed = merge("last", 2, table);
        assert_eq!(resumed.lines().next(), all.lines().next());
        assert!(all.ends_with(resumed.split_once('\n').unwrap().1));
    }
    let obs = merge("four", 4, "observables");
    assert_eq!(
        obs.lines()
            .skip(1)
            .map(|l| l.split_once(',').unwrap().1)
            .collect::<Vec<_>>(),
        ["0", "9", "18", "27", "36", "45"]
    );
    let counts = merge("four", 4, "copy_numbers");
    assert!(counts
        .starts_with("Time (s),A(x~L),A(x~H),B(x),C(x~P),C(x~Q)\n0,4,0,3,5,0\n1e-07,0,4,3,0,5\n"));
    let poses = merge("one", 1, "domains");
    assert!(poses.lines().next().unwrap().ends_with("\tstate"));
    let rows = poses
        .lines()
        .skip(1)
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let (frames, trailing) = rows.as_chunks::<12>();
    assert!(trailing.is_empty());
    assert_eq!(frames.len(), 6);
    for (t, frame) in frames.iter().enumerate() {
        for (i, p) in frame.iter().enumerate() {
            if p[2] != "1" {
                assert_eq!(p[7], (t % 2).to_string());
                assert_eq!(p[3..6], rows[i][3..6]);
            }
        }
    }
    assert!(fs::read_to_string(dir.0.join("four/restart-3/manifest"))
        .unwrap()
        .starts_with("NRDM2 "));
}

fn spatial_state_pair() -> common::Temp {
    use std::fs;
    let dir = common::Temp::new();
    fs::copy("tests/fixtures/point_types/A.mol", dir.0.join("A.mol")).unwrap();
    fs::write(
        dir.input(),
        "start parameters
nItr=6
timeStep=0.1
timeWrite=1
trajWrite=1
restartWrite=1
assocDissocWrite=true
bondedComplexWrite=1
end parameters
start boundaries
WaterBox=[20,20,20]
end boundaries
start molecules
A:1(x~L),1(x~H)
end molecules
start reactions
A(x~H) + A(x~L) <-> A(x~H!1).A(x~L!1)
onRate3Dka=1e7
offRatekb=1e10
sigma=1
observeLabel=pair
end reactions
",
    )
    .unwrap();
    fs::write(
        dir.0.join("start.txt"),
        "ATOM      1 COM    A     1      -0.500   0.000   0.000
ATOM      2 COM    A     2       0.500   0.000   0.000
",
    )
    .unwrap();
    dir
}

#[test]
fn same_type_different_states_keep_reactant_order_after_migration() {
    use std::fs;
    let dir = spatial_state_pair();
    run_states(&dir, 4, "four", None);
    run_states(&dir, 2, "last", Some("four/restart-1/manifest"));
    let log = state_table(&dir, "four", 4, "changes");
    assert!(log.starts_with("ITR:1,BOND,A,1,0,A,0,0\nITR:2,BREAK,A,1,0,A,0,0\n"));
    assert_eq!(
        log.split_once('\n').unwrap().1,
        state_table(&dir, "last", 2, "changes")
    );
    let rows = state_table(&dir, "four", 4, "copy_numbers");
    assert!(rows.contains("\n0,1,1,0\n1e-07,0,0,1\n2e-07,1,1,0\n"));
    let groups = (0..4)
        .map(|i| fs::read_to_string(dir.0.join(format!("four/COMPLEXES/{i}_1.json"))).unwrap())
        .collect::<String>();
    assert!(groups.contains(r#""molindex1":1,"molindex2":0"#));
    let poses = state_table(&dir, "four", 4, "domains");
    let resumed = state_table(&dir, "last", 2, "domains");
    assert!(poses.ends_with(resumed.split_once('\n').unwrap().1));
}

#[test]
fn activated_point_binds_across_owners_with_one_count_on_either_endpoint() {
    for first in [false, true] {
        let dir = spatial_state_pair();
        dir.replace("A.mol", "state = x~L~H", "state = x~L~H~P");
        let start = if first {
            "A:1(x~P),1(x~H)"
        } else {
            "A:1(x~H),1(x~P)"
        };
        dir.replace("short.inp", "A:1(x~L),1(x~H)", start);
        dir.replace(
            "short.inp",
            "end reactions",
            "A(x~P) -> A(x~L)\nrate=1e10\nobserveLabel=activated\nend reactions",
        );
        run_states(&dir, 1, "one", None);
        run_states(&dir, 4, "four", None);
        run_states(&dir, 2, "rest", Some("four/restart-1/manifest"));
        for name in ["domains", "observables", "copy_numbers", "changes"] {
            let one = state_table(&dir, "one", 1, name);
            let four = state_table(&dir, "four", 4, name);
            assert_eq!(one, four);
            let rest = state_table(&dir, "rest", 2, name);
            if name == "changes" {
                assert!(four.starts_with("ITR:1,BOND,"));
                assert_eq!(four.split_once('\n').unwrap().1, rest);
            } else {
                assert!(one.ends_with(rest.split_once('\n').unwrap().1), "{name}");
            }
        }
        let observed = state_table(&dir, "one", 1, "observables");
        let mut rows = observed.lines();
        assert_eq!(rows.next(), Some("Time (s),activated,pair"));
        // A change back to the default state starts from the copy count.
        assert!(rows.next().unwrap().ends_with(",3,1"), "{observed}");
        assert!(rows.all(|line| line.split(',').nth(1) == Some("3")));
    }
}

#[test]
fn reverted_switch_drops_trials_with_a_different_encounter_radius() {
    for first in [true, false] {
        let dir = spatial_state_pair();
        let groups = if first {
            "A:1(x~L),2(x~H)"
        } else {
            "A:2(x~H),1(x~L)"
        };
        dir.replace("short.inp", "A:1(x~L),1(x~H)", groups);
        dir.replace(
            "short.inp",
            "end reactions",
            "A(x~L) -> A(x~H)
rate=1e10
observeLabel=edits
A(x~H) + A(x~H) <-> A(x~H!1).A(x~H!1)
onRate3Dka=1e-8
offRatekb=0
sigma=8
end reactions",
        );
        // The near H cancels the change. The remote H is in the trial
        // reaction zone but outside the radius-one channel's cutoff.
        let starts = if first {
            [-4.5, -3.5, 8.]
        } else {
            [-3.5, 8., -4.5]
        };
        let coords: String = starts
            .into_iter()
            .enumerate()
            .map(|(i, x)| {
                let n = i + 1;
                format!("ATOM  {n:5} COM    A {n:5}    {x:8.3}   0.000   0.000\n")
            })
            .collect();
        std::fs::write(dir.0.join("start.txt"), coords).unwrap();
        run_edited(&dir, 1, "one", None, 2, &[]);
        run_edited(&dir, 4, "split", None, 1, &[]);
        run_edited(&dir, 2, "next", Some("split/restart-1/manifest"), 2, &[]);
        let obs = state_table(&dir, "split", 4, "observables");
        assert!(obs.lines().last().unwrap().ends_with(",0,0"), "{obs}");
        for name in ["domains", "copy_numbers", "observables"] {
            let one = state_table(&dir, "one", 1, name);
            let next = state_table(&dir, "next", 2, name);
            assert!(one.ends_with(next.split_once('\n').unwrap().1), "{name}");
        }
    }
}

#[test]
fn free_and_release_coupled_switches_only_count_committed_changes() {
    for free in [false, true] {
        for canceled in [false, true] {
            let dir = spatial_state_pair();
            let rate = if free { "1e10" } else { "0" };
            let block = if canceled {
                "A(x~H) + A(x~H) <-> A(x~H!1).A(x~H!1)\nonRate3Dka=1e7\noffRatekb=0\nsigma=8\n"
            } else {
                ""
            };
            dir.replace(
                "short.inp",
                "offRatekb=1e10",
                "offRatekb=0\nkcat=1e10\ncoupledRxnLabel=flip",
            );
            dir.replace("short.inp","end reactions",&format!(
                "A(x~L) -> A(x~H)\nrate={rate}\nrxnLabel=flip\nobserveLabel=edits\n{block}end reactions"));
            run_states(&dir, 4, "four", None);
            run_states(&dir, 2, "last", Some("four/restart-1/manifest"));
            let obs = state_table(&dir, "four", 4, "observables");
            assert_eq!(obs, state_table(&dir, "last", 2, "observables"));
            let mut expected = vec!["1,0"; 5];
            if !free {
                expected[0] = "0,1";
            }
            if canceled {
                expected.fill(if free { "0,0" } else { "0,1" });
            }
            assert_eq!(obs.lines().next(), Some("Time (s),edits,pair"));
            assert_eq!(
                obs.lines()
                    .skip(1)
                    .map(|line| line.split_once(',').unwrap().1)
                    .collect::<Vec<_>>(),
                expected,
                "free={free} canceled={canceled}"
            );
            let events = state_table(&dir, "four", 4, "changes");
            assert_eq!(
                events.lines().count(),
                if free {
                    0
                } else if canceled {
                    1
                } else {
                    2
                }
            );
            let poses = state_table(&dir, "four", 4, "domains");
            let resumed = state_table(&dir, "last", 2, "domains");
            assert!(poses.ends_with(resumed.split_once('\n').unwrap().1));
        }
    }
}

fn spatial_contact(initial: char, expression: &str) -> common::Temp {
    use std::fs;
    let dir = spatial_state_pair();
    fs::copy("tests/fixtures/point_types/B.mol", dir.0.join("B.mol")).unwrap();
    dir.replace("A.mol", "Name = A", "Name = A\nmass=2");
    dir.replace("B.mol", "Name = B", "Name = B\nmass=1");
    dir.replace(
        "short.inp",
        "A:1(x~L),1(x~H)",
        &format!("A:1(x~{initial})\nB:1"),
    );
    dir.replace("short.inp","A(x~H) + A(x~L) <-> A(x~H!1).A(x~L!1)\nonRate3Dka=1e7\noffRatekb=1e10\nsigma=1\nobserveLabel=pair", expression);
    dir.replace("start.txt", "COM    A     2", "COM    B     2");
    dir
}

#[test]
fn contact_directions_and_signed_history_resume_on_different_owners() {
    for initial in ['H', 'L'] {
        let dir = spatial_contact(initial, "B(x) + A(x~L) <-> B(x) + A(x~H)\nonRate3Dka=988.19\noffRatekb=700\nsigma=1\nobserveLabel=net");
        run_states(&dir, 4, "four", None);
        run_states(&dir, 1, "one", None);
        run_states(&dir, 2, "last", Some("four/restart-1/manifest"));
        let obs = state_table(&dir, "four", 4, "observables");
        let delta = if initial == 'H' { -1 } else { 1 };
        assert!(
            obs.starts_with(&format!("Time (s),net\n0,0\n1e-07,{delta}\n")),
            "{obs}"
        );
        let counts = state_table(&dir, "four", 4, "copy_numbers");
        assert!(counts.starts_with("Time (s),A(x~L),A(x~H),B(x)\n"));
        for (row, total) in counts.lines().skip(1).zip(obs.lines().skip(1)) {
            let n = total.split_once(',').unwrap().1.parse::<i64>().unwrap();
            let high = n + i64::from(initial == 'H');
            assert_eq!(
                row.split_once(',').unwrap().1,
                format!("{},{high},1", 1 - high)
            );
        }
        assert!(state_table(&dir, "four", 4, "changes").is_empty());
        assert!(
            std::fs::read_to_string(dir.0.join("four/restart-1/manifest"))
                .unwrap()
                .starts_with("NRDM3 ")
        );
        for name in ["domains", "observables", "copy_numbers"] {
            let full = state_table(&dir, "four", 4, name);
            assert_eq!(full, state_table(&dir, "one", 1, name));
            let last = state_table(&dir, "last", 2, name);
            assert!(full.ends_with(last.split_once('\n').unwrap().1));
        }
    }
}

#[test]
fn free_recovery_and_contact_on_the_same_site_commit_or_cancel_together() {
    for blocked in [false, true] {
        let dir = spatial_contact('H', "A(x~H) -> A(x~L)\nrate=1e11\nobserveLabel=net\nB(x) + A(x~L) -> B(x) + A(x~H)\nonRate3Dka=988.19\nsigma=1\nobserveLabel=net");
        if blocked {
            // The initial H site fits. The contact at radius 1 would
            // restore H inside the exclusion distance of its partner.
            dir.replace("start.txt", "0.500", "0.505");
            dir.replace("short.inp","end reactions","A(x~H) + B(x) <-> A(x~H!1).B(x!1)\nonRate3Dka=1e5\noffRatekb=0\nsigma=1.005\nend reactions");
        }
        run_states(&dir, 4, "four", None);
        run_states(&dir, 1, "one", None);
        run_states(&dir, 2, "last", Some("four/restart-1/manifest"));
        // A free label contributes the initial A count. Both actions
        // return the same state whether committed or rejected.
        let total = if blocked { 1 } else { 3 };
        let obs = state_table(&dir, "four", 4, "observables");
        assert!(
            obs.starts_with(&format!("Time (s),net\n0,0\n1e-07,{total}\n")),
            "{blocked} {obs}"
        );
        let counts = state_table(&dir, "four", 4, "copy_numbers");
        assert!(
            counts.lines().nth(2).unwrap().starts_with("1e-07,0,1,1"),
            "{counts}"
        );
        for name in ["domains", "observables", "copy_numbers"] {
            let full = state_table(&dir, "four", 4, name);
            assert_eq!(full, state_table(&dir, "one", 1, name));
            let last = state_table(&dir, "last", 2, name);
            assert!(full.ends_with(last.split_once('\n').unwrap().1));
        }
    }
}

#[test]
fn contact_conflict_restores_both_positions_and_discards_the_label() {
    let dir=spatial_contact('L',"A(x~L) + B(x) -> A(x~H) + B(x)\nonRate3Dka=1e6\nsigma=1\nobserveLabel=net\nA(x~H) + B(x) <-> A(x~H!1).B(x!1)\nonRate3Dka=1e5\noffRatekb=0\nsigma=2");
    dir.replace("start.txt", "0.500", "0.505");
    run_states(&dir, 4, "four", None);
    let obs = state_table(&dir, "four", 4, "observables");
    let positions = state_table(&dir, "four", 4, "domains");
    let rows: Vec<_> = positions
        .lines()
        .skip(1)
        .map(|r| r.split_once('\t').unwrap().1)
        .collect();
    assert_eq!(rows[..2], rows[2..4], "{positions}");
    assert!(obs.starts_with("Time (s),net\n0,0\n1e-07,0\n"));
    assert!(state_table(&dir, "four", 4, "changes").is_empty());
}

fn population_case(copies: &str, rules: &str) -> common::Temp {
    use std::fs;
    let dir = common::Temp::new();
    for name in ["A.mol", "B.mol"] {
        fs::copy(
            format!("tests/fixtures/point_types/{name}"),
            dir.0.join(name),
        )
        .unwrap();
    }
    fs::write(
        dir.input(),
        format!(
            "start parameters
nItr=6
timeStep=0.1
timeWrite=1
trajWrite=1
restartWrite=1
assocDissocWrite=true
end parameters
start boundaries
WaterBox=[20,20,20]
end boundaries
start molecules
{copies}
end molecules
start reactions
{rules}
end reactions
"
        ),
    )
    .unwrap();
    dir
}

#[test]
fn population_parent_ids_are_stable_after_removal_and_redistribution() {
    let dir = population_case(
        "A:4(x~L),4(x~H)\nB:12",
        "A(x~H) -> NULL
rate=1e10
observeLabel=a
B(x) -> NULL
rate=1e10
observeLabel=b
A(x~L) -> A(x~L) + B(x)
rate=1e10
creationRadius=1.75
observeLabel=b",
    );
    run_states(&dir, 4, "four", None);
    run_states(&dir, 1, "one", None);
    run_states(&dir, 2, "after", Some("four/restart-3/manifest"));
    run_states(&dir, 3, "three", None);
    run_states(&dir, 5, "five", None);
    for column in ["domains", "copy_numbers", "observables"] {
        let full = state_table(&dir, "four", 4, column);
        assert_eq!(full, state_table(&dir, "three", 3, column));
        assert_eq!(full, state_table(&dir, "five", 5, column));
        assert_eq!(full, state_table(&dir, "one", 1, column));
        let restart = state_table(&dir, "after", 2, column);
        assert!(full.ends_with(restart.split_once('\n').unwrap().1));
    }
    let obs = state_table(&dir, "four", 4, "observables");
    assert_eq!(obs.lines().next(), Some("Time (s),a,b"));
    assert!(obs.lines().skip(1).all(|s| s.ends_with(",4,4")), "{obs}");
    assert!(state_table(&dir, "four", 4, "changes").is_empty());
    let poses = state_table(&dir, "four", 4, "domains");
    for t in 1..=5 {
        let mut frame = std::collections::BTreeMap::new();
        for line in poses.lines().skip(1) {
            let words: Vec<_> = line.split('\t').collect();
            if words[0].parse::<u64>().unwrap() == t {
                let xyz: Vec<_> = words[3..6]
                    .iter()
                    .map(|s| s.parse::<f64>().unwrap())
                    .collect();
                frame.insert(words[1].parse::<u64>().unwrap(), xyz);
            }
        }
        assert_eq!(frame.len(), 8);
        for id in 0..4 {
            let d = frame[&id]
                .iter()
                .zip(&frame[&(16 + 4 * t + id)])
                .map(|(x, y)| (x - y).powi(2))
                .sum::<f64>()
                .sqrt();
            assert!((d - 1.75).abs() < 1e-10);
        }
    }
    let manifest = std::fs::read_to_string(dir.0.join("four/restart-5/manifest")).unwrap();
    assert!(manifest.starts_with("NRDM4 ") && manifest.lines().next().unwrap().ends_with(" 40 8"));
}

#[test]
fn population_sparse_trajectories_allow_empty_owners_and_repeated_sources() {
    for rate in [0, 5000] {
        let dir=population_case("B:3",&format!("B(x) -> NULL\nrate=1e10\nobserveLabel=b\nNULL -> B(x)\nrate={rate}\nobserveLabel=b"));
        dir.replace("short.inp", "trajWrite=1", "trajWrite=3");
        run_states(&dir, 1, "one", None);
        run_states(&dir, 4, "four", None);
        run_states(&dir, 2, "after", Some("four/restart-3/manifest"));
        for name in ["domains", "copy_numbers", "observables", "changes"] {
            let full = state_table(&dir, "four", 4, name);
            assert_eq!(full, state_table(&dir, "one", 1, name));
            let last = state_table(&dir, "after", 2, name);
            if name == "changes" {
                assert!(full.is_empty() && last.is_empty());
            } else {
                assert!(full.ends_with(last.split_once('\n').unwrap().1));
            }
        }
        let obs = state_table(&dir, "four", 4, "observables");
        let counts = state_table(&dir, "four", 4, "copy_numbers");
        assert_eq!(
            obs.split_once('\n').unwrap().1,
            counts.split_once('\n').unwrap().1
        );
        if rate == 0 {
            assert!(obs.lines().skip(2).all(|s| s.ends_with(",0")));
            assert_eq!(state_table(&dir, "four", 4, "domains").lines().count(), 4);
        }
    }
}

#[test]
fn population_free_and_coupled_deaths_preserve_the_other_endpoint() {
    for remove in ["A(x~L)", "B(x)"] {
        for sink in [true, false] {
            let rate = if sink { 1e10 } else { 0. };
            let rules = format!(
                "B(x) + A(x~L) <-> B(x!1).A(x~L!1)
onRate3Dka=1e7
offRatekb=0
kcat=1e10
coupledRxnLabel=death
sigma=1
observeLabel=pairs

{remove} -> NULL
rate={rate}
rxnLabel=death
observeLabel=remaining"
            );
            let dir = spatial_contact('L', &rules);
            run_states(&dir, 4, "four", None);
            run_states(&dir, 1, "one", None);
            run_states(&dir, 3, "last", Some("four/restart-1/manifest"));
            run_states(&dir, 2, "after", Some("last/restart-2/manifest"));
            for name in ["domains", "copy_numbers", "observables", "changes"] {
                let full = state_table(&dir, "four", 4, name);
                assert_eq!(full, state_table(&dir, "one", 1, name));
                for (label, n) in [("last", 3), ("after", 2)] {
                    let resumed = state_table(&dir, label, n, name);
                    assert!(full.ends_with(if name == "changes" {
                        &resumed
                    } else {
                        resumed.split_once('\n').unwrap().1
                    }));
                }
            }
            let obs = state_table(&dir, "one", 1, "observables");
            assert_eq!(obs.lines().next(), Some("Time (s),pairs,remaining"));
            let mut rows = obs.lines().skip(1);
            assert!(rows
                .next()
                .unwrap()
                .ends_with(if sink { ",0,0" } else { ",1,1" }));
            assert!(rows.all(|row| row.ends_with(",0,0")));
            let events = state_table(&dir, "four", 4, "changes");
            if sink {
                assert!(events.is_empty());
            } else {
                assert_eq!(events, "ITR:1,BOND,B,1,0,A,0,0\nITR:2,BREAK,B,1,0,A,0,0\n");
            }
            let result = state_table(&dir, "after", 2, "domains");
            let survivor = if remove == "B(x)" { "0" } else { "1" };
            assert_eq!(result.lines().count(), 5);
            assert!(result
                .lines()
                .skip(1)
                .all(|row| row.split('\t').nth(1) == Some(survivor)));
        }
    }
}

#[test]
fn population_conflicting_release_restores_pending_removal_and_pair() {
    use std::fs;
    let dir = spatial_contact(
        'L',
        "B(x) + A(x~L) <-> B(x!1).A(x~L!1)
onRate3Dka=1e7
offRatekb=0
kcat=1e10
coupledRxnLabel=death
sigma=1
observeLabel=pairs

A(x~L) -> NULL
rate=0
rxnLabel=death
observeLabel=remaining

C(x~P) + A(x~H) <-> C(x~P!1).A(x~H!1)
onRate3Dka=200
offRatekb=0
kcat=1e10
coupledRxnLabel=activate
sigma=1

C(x~P) -> C(x~Q)
rate=1e10
rxnLabel=activate

B(x) + C(x~Q) <-> B(x!1).C(x~Q!1)
onRate3Dka=20
offRatekb=0
sigma=8",
    );
    fs::copy("tests/fixtures/point_types/C.mol", dir.0.join("C.mol")).unwrap();
    dir.replace(
        "short.inp",
        "B:1\nend molecules",
        "B:1\nC:1(x~P)\nend molecules",
    );
    let path = dir.0.join("start.txt");
    let mut text = fs::read_to_string(&path).unwrap();
    text.push_str("ATOM      3 COM    C     3       0.750   0.000   0.000\n");
    fs::write(path, text).unwrap();
    run_states(&dir, 4, "four", None);
    run_states(&dir, 3, "last", Some("four/restart-1/manifest"));
    let full = state_table(&dir, "four", 4, "domains");
    assert!(full.ends_with(
        state_table(&dir, "last", 3, "domains")
            .split_once('\n')
            .unwrap()
            .1
    ));
    let obs = state_table(&dir, "four", 4, "observables");
    assert!(
        obs.starts_with("Time (s),pairs,remaining\n1e-07,1,1\n2e-07,1,1\n"),
        "{obs}"
    );
    assert!(!state_table(&dir, "four", 4, "changes").contains("ITR:2,BREAK"));
    let data = fs::read_to_string(dir.0.join("four/restart-2/manifest")).unwrap();
    assert!(data.lines().next().unwrap().ends_with(" 3 3"));
}

#[test]
fn population_children_of_free_and_bound_parents_restore_their_encounters() {
    for bound in [false, true] {
        let parent = if bound { "B(x!*).A(x~L!*)" } else { "A(x~L)" };
        let dir = spatial_contact(
            'L',
            &format!(
                "B(x) + A(x~L) <-> B(x!1).A(x~L!1)
onRate3Dka=1e7
offRatekb=0
sigma=1
observeLabel=pairs

A(x~H) + A(x~H) <-> A(x~H!1).A(x~H!1)
onRate3Dka=0.0001
offRatekb=0
sigma=1

{parent} -> {parent} + A(x~H)
rate=1e10
creationRadius=1.25
observeLabel=children"
            ),
        );
        run_states(&dir, 4, "four", None);
        run_states(&dir, 1, "one", None);
        run_states(&dir, 3, "after", Some("four/restart-4/manifest"));
        for name in ["domains", "copy_numbers", "observables", "changes"] {
            let full = state_table(&dir, "four", 4, name);
            assert_eq!(full, state_table(&dir, "one", 1, name));
            let suffix = state_table(&dir, "after", 3, name);
            if name == "changes" {
                assert_eq!(full.lines().count(), usize::from(bound));
                assert!(suffix.is_empty());
            } else {
                assert!(full.ends_with(suffix.split_once('\n').unwrap().1));
            }
        }
        let obs = state_table(&dir, "one", 1, "observables");
        assert_eq!(obs.lines().next(), Some("Time (s),children,pairs"));
        for (i, row) in obs.lines().skip(1).enumerate() {
            assert!(
                row.ends_with(&format!(
                    ",{},{}",
                    i + 2 - usize::from(bound),
                    usize::from(bound)
                )),
                "{obs}"
            );
        }
        let rows = state_table(&dir, "one", 1, "domains");
        let mut frame = std::collections::BTreeMap::new();
        for row in rows.lines().skip(1) {
            let fields: Vec<_> = row.split('\t').collect();
            let t = fields[0].parse::<usize>().unwrap();
            let i = fields[1].parse::<usize>().unwrap();
            let position = fields[3..6]
                .iter()
                .map(|x| x.parse::<f64>().unwrap())
                .collect::<Vec<_>>();
            assert_eq!(fields[7], if i >= 2 { "1" } else { "0" });
            frame.insert((t, i), position);
        }
        assert_eq!(frame[&(0, 0)] == frame[&(5, 0)], !bound);
        for t in 1 + usize::from(bound)..=5 {
            let center = &frame[&(t - 1, 0)];
            let point = &frame[&(t, t + 1 - usize::from(bound))];
            let d = center
                .iter()
                .zip(point)
                .map(|(a, b)| (a - b).powi(2))
                .sum::<f64>()
                .sqrt();
            assert!((d - 1.25).abs() < 1e-10);
        }
    }
}

#[test]
fn population_impossible_placement_preserves_removed_ids_and_step() {
    use nerdss_rs::{distributed::space::Dynamics, Model};
    for (radius, n, x) in [
        (0.25, 1, "-0.500"),
        (0.25, 3, "-0.500"),
        (100., 3, "-0.500"),
        (0.25, 5, "-9.500"),
        (100., 8, " 9.500"),
        (100., 9, "-9.500"),
    ] {
        let dir = spatial_contact(
            'L',
            &format!(
                "B(x) + A(x~L) <-> B(x!1).A(x~L!1)
onRate3Dka=10
offRatekb=0
sigma=1

B(x) -> NULL
rate=1e10
observeLabel=live

A(x~L) -> A(x~L) + B(x)
rate=1e10
creationRadius={radius}
observeLabel=live"
            ),
        );
        dir.replace("start.txt", "-0.500", x);
        let model = Model::load(dir.input()).unwrap();
        let coords = dir.0.join("start.txt");
        std::thread::scope(|scope| {
            for mut team in make_teams(n) {
                let model = &model;
                let coords = &coords;
                scope.spawn(move || {
                    let mut sim =
                        Dynamics::start(model, 17, Some(coords), [n, 1, 1], &mut team).unwrap();
                    let initial = sim.domain().owned().cloned().collect::<Vec<_>>();
                    for _ in 0..2 {
                        assert!(sim
                            .advance(&mut team)
                            .unwrap_err()
                            .contains("place a child"));
                        assert_eq!(sim.iteration(), 0);
                        assert_eq!(sim.domain().owned().cloned().collect::<Vec<_>>(), initial);
                    }
                });
            }
        });
    }
}

#[test]
fn ordered_rate_restarts_keep_old_contact_survival_and_retire_disabled_channels() {
    use std::fs;
    let expr = "B(x) + A(x~L) <-> B(x) + A(x~H)";
    let dir = spatial_contact(
        'L',
        &format!("{expr}\nonRate3Dka=988.19\noffRatekb=700\nsigma=1\nobserveLabel=net"),
    );
    for (name, on, off) in [
        ("first", 100., 199.),
        ("second", 988.19, 700.),
        ("stop", 988.19, 0.),
    ] {
        fs::write(
            dir.0.join(name),
            format!("start reactions\n{expr}\nonRate3Dka={on}\noffRatekb={off}\nend reactions\n"),
        )
        .unwrap();
    }
    run_states(&dir, 4, "base", None);
    let base = Some("base/restart-1/manifest");
    run_edited(&dir, 2, "prefix", base, 1, &["first"]);
    run_edited(&dir, 3, "changed", base, 5, &["first"]);
    let prefix = Some("prefix/restart-1/manifest");
    run_edited(&dir, 1, "split", prefix, 5, &["first"]);
    run_edited(&dir, 2, "rolled", prefix, 5, &["first", "second"]);
    run_edited(&dir, 4, "both", base, 5, &["first", "second"]);
    let header = |name: &str| {
        let file = fs::read_to_string(dir.0.join(name).join("manifest")).unwrap();
        file.lines()
            .next()
            .unwrap()
            .split_whitespace()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let old = header("base/restart-1");
    let before = header("prefix/restart-1");
    let after = header("changed/restart-2");
    assert_eq!(before[0], "NRDM5");
    assert_ne!(before[1], old[1]);
    assert_eq!(before[5], old[1]);
    assert_eq!(after[5], before[1]);
    for table in ["domains", "observables", "copy_numbers"] {
        let control = state_table(&dir, "base", 4, table);
        let restored = state_table(&dir, "rolled", 2, table);
        assert!(control.ends_with(restored.split_once('\n').unwrap().1));
        assert_eq!(restored, state_table(&dir, "both", 4, table));
        assert_eq!(
            state_table(&dir, "changed", 3, table),
            state_table(&dir, "split", 1, table)
        );
    }
    run_edited(&dir, 3, "disabled", base, 1, &["stop"]);
    run_edited(
        &dir,
        1,
        "remain",
        Some("disabled/restart-1/manifest"),
        5,
        &["stop"],
    );
    let obs = state_table(&dir, "remain", 1, "observables");
    assert_eq!(obs.lines().count(), 6);
    assert!(obs.lines().skip(1).all(|line| line.ends_with(",1")));
}

#[test]
fn distributed_schedule_edit_extends_duration_without_changing_identity() {
    use std::fs;
    let dir = population_case("B:4", "B(x) -> NULL\nrate=1e6\nobserveLabel=live");
    fs::write(
        dir.0.join("later"),
        "start parameters\nnItr=12\ntrajWrite=3\nrestartWrite=2\nend parameters\n",
    )
    .unwrap();
    run_states(&dir, 2, "base", None);
    run_edited(
        &dir,
        3,
        "extra",
        Some("base/restart-5/manifest"),
        11,
        &["later"],
    );
    let text = fs::read_to_string(dir.0.join("extra/restart-11/manifest")).unwrap();
    assert!(text.starts_with("NRDM4 "));
    let old = fs::read_to_string(dir.0.join("base/restart-5/manifest")).unwrap();
    assert_eq!(
        text.split_whitespace().nth(1),
        old.split_whitespace().nth(1)
    );
    let obs = state_table(&dir, "extra", 3, "observables");
    assert_eq!(obs.lines().count(), 8);
    assert!(obs.lines().last().unwrap().starts_with("1.1e-06,"));
}

fn added_template(dir: &common::Temp, name: &str) {
    let text = std::fs::read_to_string(dir.0.join("B.mol")).unwrap();
    std::fs::write(
        dir.0.join(format!("{name}.mol")),
        text.replace("Name = B", &format!("Name = {name}")),
    )
    .unwrap();
}

#[test]
fn distributed_additions_use_each_rate_prefix_and_inherit_observations() {
    check_addition_prefixes(false);
}

#[test]
fn distributed_additions_in_a_sphere_repartition_at_every_edit() {
    check_addition_prefixes(true);
}

fn check_addition_prefixes(sphere: bool) {
    use std::fs;
    let base = "A(x~L) + B(x) <-> A(x~H) + B(x)";
    let extra = "C(x~P) + B(x) <-> C(x~Q) + B(x)";
    let rates = |expression: &str, on: u32, off: u32| {
        format!("{expression}\nonRate3Dka={on}\noffRatekb={off}\n")
    };
    let dir = spatial_contact(
        'L',
        &format!("{}sigma=1\nobserveLabel=net", rates(base, 988, 700)),
    );
    fs::copy("tests/fixtures/point_types/C.mol", dir.0.join("C.mol")).unwrap();
    added_template(&dir, "D");
    if sphere {
        dir.replace(
            "short.inp",
            "WaterBox=[20,20,20]",
            "isSphere=true\nsphereR=4",
        );
    }
    for (file, expr, on, off) in [
        ("before", base, 25, 77),
        ("middle", extra, 180, 23),
        ("last", base, 200, 300),
    ] {
        fs::write(
            dir.0.join(file),
            format!("start reactions\n{}end reactions\n", rates(expr, on, off)),
        )
        .unwrap();
    }
    fs::write(dir.0.join("c"),format!("start molecules\nC:3(x~P),2(x~Q)\nend molecules\nstart reactions\n{}sigma=2\nobserveLabel=added\nend reactions\n",rates(extra,190,250))).unwrap();
    fs::write(dir.0.join("d"),"start molecules\nD:4\nend molecules\nstart reactions\nC(x~P) + D(x) <-> C(x~P!1).D(x!1)\nonRate3Dka=200\noffRatekb=1e6\nsigma=1.25\nobserveLabel=pairs\nend reactions\n").unwrap();
    run_states(&dir, 2, "base", None);
    let edits = ["before", "c", "middle", "d", "last"];
    let original = Some("base/restart-1/manifest");
    run_edited(&dir, 1, "direct", original, 5, &edits);
    let mut prefix = String::from("base/restart-1/manifest");
    for (i, n) in [2, 4, 1, 3, 2].into_iter().enumerate() {
        let name = format!("prefix{i}");
        run_edited(&dir, n, &name, Some(&prefix), 1, &edits[..=i]);
        prefix = format!("{name}/restart-1/manifest");
    }
    run_edited(&dir, 4, "staged", Some(&prefix), 5, &edits);
    run_edited(
        &dir,
        3,
        "again",
        Some("staged/restart-3/manifest"),
        5,
        &edits,
    );
    let text = fs::read_to_string(dir.0.join(prefix)).unwrap();
    assert!(text.starts_with("NRDM6 ") && text.lines().next().unwrap().ends_with(" 2 2 7"));
    for table in ["domains", "copy_numbers", "observables", "changes"] {
        let full = state_table(&dir, "direct", 1, table);
        if sphere && table == "domains" {
            assert_eq!(full.lines().count(), 1 + 11 * 5);
            for row in full.lines().skip(1) {
                let mut fields = row.split('\t').skip(3).map(|x| x.parse::<f64>().unwrap());
                let [x, y, z] = std::array::from_fn(|_| fields.next().unwrap());
                assert!(x.hypot(y).hypot(z) <= 4. + 1e-12);
            }
        }
        assert_eq!(full, state_table(&dir, "staged", 4, table));
        if table != "changes" {
            let last = state_table(&dir, "again", 3, table);
            assert!(full.ends_with(last.split_once('\n').unwrap().1));
        }
    }
    let obs = state_table(&dir, "direct", 1, "observables");
    assert!(
        obs.starts_with("Time (s),added,net,pairs\n1e-07,0,1,0\n"),
        "{obs}"
    );
}

#[test]
fn distributed_additions_keep_creation_gaps_before_and_between_new_templates() {
    use std::fs;
    let dir = population_case(
        "B:1\nD:1\nE:1",
        "B(x) + D(x) <-> B(x!1).D(x!1)
onRate3Dka=1e7
offRatekb=0
sigma=1
observeLabel=pairs
B(x!*).D(x!*) -> B(x!*).D(x!*) + E(x)
rate=1e10
creationRadius=1.75
E(x) -> NULL
rate=1e10",
    );
    for name in ["D", "E", "F", "G"] {
        added_template(&dir, name);
    }
    fs::write(
        dir.0.join("start.txt"),
        "ATOM      1 COM    B     1      -0.500   0.000   0.000
ATOM      2 COM    D     2       0.500   0.000   0.000
ATOM      3 COM    E     3       7.000   0.000   0.000
",
    )
    .unwrap();
    for (name, n) in [("F", 3), ("G", 2)] {
        fs::write(dir.0.join(name),format!("start parameters\nnItr=10\nend parameters\nstart molecules\n{name}:{n}\nend molecules\nstart reactions\n{name}(x) + E(x) <-> {name}(x!1).E(x!1)\nonRate3Dka=100\noffRatekb=1e6\nsigma=1.4\nend reactions\n")).unwrap();
    }
    run_states(&dir, 3, "base", None);
    run_edited(&dir, 2, "first", Some("base/restart-3/manifest"), 5, &["F"]);
    run_edited(
        &dir,
        4,
        "next",
        Some("first/restart-5/manifest"),
        9,
        &["F", "G"],
    );
    let text = fs::read_to_string(dir.0.join("next/restart-7/manifest")).unwrap();
    assert!(
        text.lines().next().unwrap().ends_with(" 2 5 10 14 8"),
        "{text}"
    );
    run_edited(
        &dir,
        1,
        "resume",
        Some("next/restart-7/manifest"),
        9,
        &["F", "G"],
    );
    for table in ["domains", "copy_numbers", "observables"] {
        let full = state_table(&dir, "next", 4, table);
        let after = state_table(&dir, "resume", 1, table);
        assert!(full.ends_with(after.split_once('\n').unwrap().1));
    }
}

#[test]
fn distributed_add_then_disable_reverse_preserves_only_active_histories() {
    use std::fs;
    let dir=spatial_contact('L',"B(x) + A(x~L) <-> B(x) + A(x~H)\nonRate3Dka=988.19\noffRatekb=700\nsigma=1\nobserveLabel=net");
    added_template(&dir, "D");
    fs::write(dir.0.join("more"),"start molecules\nD:1\nend molecules\nstart reactions\nD(x) + B(x) <-> D(x!1).B(x!1)\nonRate3Dka=20\noffRatekb=5\nsigma=1\nend reactions\n").unwrap();
    fs::write(dir.0.join("zero"),"start reactions\nB(x) + A(x~L) <-> B(x) + A(x~H)\nonRate3Dka=988.19\noffRatekb=0\nend reactions\n").unwrap();
    run_states(&dir, 1, "base", None);
    let original = Some("base/restart-1/manifest");
    let edits = ["more", "zero"];
    run_edited(&dir, 1, "now", original, 1, &edits);
    run_edited(&dir, 1, "again", Some("now/restart-1/manifest"), 5, &edits);
    run_edited(&dir, 2, "direct", original, 5, &edits);
    for table in ["domains", "observables", "copy_numbers"] {
        assert_eq!(
            state_table(&dir, "again", 1, table),
            state_table(&dir, "direct", 2, table)
        );
    }
}

#[test]
fn disabling_then_reenabling_does_not_revive_a_retired_contact() {
    use std::fs;
    let expr = "B(x) + A(x~L) <-> B(x) + A(x~H)";
    let dir = spatial_contact(
        'L',
        &format!("{expr}\nonRate3Dka=988.19\noffRatekb=700\nsigma=1\nobserveLabel=net"),
    );
    for (file, off) in [("off", 0), ("on", 700)] {
        fs::write(
            dir.0.join(file),
            format!("start reactions\n{expr}\nonRate3Dka=988.19\noffRatekb={off}\nend reactions\n"),
        )
        .unwrap();
    }
    run_states(&dir, 1, "base", None);
    let original = Some("base/restart-1/manifest");
    run_edited(&dir, 2, "pause", original, 1, &["off"]);
    run_edited(
        &dir,
        1,
        "staged",
        Some("pause/restart-1/manifest"),
        1,
        &["off", "on"],
    );
    run_edited(&dir, 1, "direct", original, 1, &["off", "on"]);
    let shard = |name: &str| fs::read(dir.0.join(name).join("restart-1/rank-0.bin")).unwrap();
    assert!(
        shard("direct") == shard("staged"),
        "a zero-step save changed the retained history"
    );
    run_edited(&dir, 3, "live", original, 5, &["off", "on"]);
    run_edited(
        &dir,
        1,
        "later",
        Some("live/restart-2/manifest"),
        5,
        &["off", "on", "on"],
    );
    for table in ["domains", "observables", "copy_numbers"] {
        let full = state_table(&dir, "live", 3, table);
        let split = state_table(&dir, "later", 1, table);
        assert!(full.ends_with(split.split_once('\n').unwrap().1));
    }
}

#[test]
fn distributed_points_capture_move_and_release_on_the_lower_plane() {
    use std::collections::BTreeSet;
    for flat in [true, false] {
        let dir = common::Temp::case("pair");
        let original = "D       = [20.0,20.0,20.0]";
        dir.replace("R.mol", original, "D = [0.778,0.778,0]\nisLipid = true");
        let case = if flat {
            dir.replace("A.mol", original, "D = [1.331,1.331,0]\nisLipid = true");
            "distributed_flat"
        } else {
            dir.replace("A.mol", original, "D = [1.331,1.331,1.331]");
            "distributed_combined"
        };
        std::fs::copy(format!("tests/fixtures/pair/{case}.inp"), dir.input()).unwrap();
        let model = nerdss_rs::Model::load(dir.input()).unwrap();
        let mut pairs = BTreeSet::new();
        let mut released = false;
        let mut held = false;
        for seed in [1, 17, 123, 832] {
            let run = |n| point_frames_model(n, &model, case, seed, 8);
            let frames = run(1);
            for n in [2, 4] {
                assert_eq!(run(n), frames);
            }
            let mut previous: Option<[f64; 3]> = None;
            for frame in &frames {
                let mut current = None;
                for g in frame {
                    for p in g.members() {
                        if p.kind == 1 || flat {
                            assert_eq!(p.position[2], -20.);
                        }
                    }
                    if let [a, b] = g.members() {
                        pairs.insert((a.kind, b.kind));
                        let v: [f64; 3] = std::array::from_fn(|k| b.position[k] - a.position[k]);
                        let r = v.iter().map(|u| u * u).sum::<f64>().sqrt();
                        assert!((r - [1., 2., 3.5][a.kind + b.kind]).abs() < 1e-9);
                        if a.id == 0 && b.id == 4 {
                            current = Some(v);
                        }
                    }
                }
                if let Some(old) = previous {
                    if let Some(new) = current {
                        let diff: [f64; 3] = std::array::from_fn(|k| new[k] - old[k]);
                        assert!(diff.iter().all(|x| x.abs() < 1e-12));
                        held = true;
                    } else {
                        released = true;
                    }
                }
                previous = current;
            }
        }
        let expected = if flat {
            BTreeSet::from([(0, 0), (0, 1), (1, 1)])
        } else {
            BTreeSet::from([(0, 1)])
        };
        assert_eq!(pairs, expected);
        assert!(held && released);
    }
}

#[test]
fn mixed_repeated_contact_selects_a_finite_threshold_above_one() {
    use nerdss_rs::distributed::space::Dynamics;
    use nerdss_rs::{Model, PairKernel3D};
    let dir = common::Temp::case("pair");
    dir.replace("short.inp", "939.993,939.993,939.993", "200,200,200");
    dir.replace("short.inp", "988.19", "400");
    dir.replace("short.inp", "99.15", "2e6");
    let d = "D       = [20.0,20.0,20.0]";
    dir.replace("A.mol", d, "D = [1.331,1.331,1.331]");
    dir.replace("R.mol", d, "D = [0.778,0.778,0]\nisLipid = true");
    let path = dir.0.join("contact.txt");
    std::fs::write(&path, "ATOM      1 COM    A     1      -0.600   0.000 -98.400\nATOM      2 COM    R     2       0.600   0.000-100.000\n").unwrap();
    let model = Model::load(dir.input()).unwrap();
    let mut team = make_teams(1).pop().unwrap();
    let mut run = Dynamics::start(&model, 20067, Some(&path), [1; 3], &mut team).unwrap();
    let k = PairKernel3D::new(1.331 + 2. * 0.778 / 3., 0.1, 2., 800.).unwrap();
    let mut previous = None;
    let mut certain = vec![];
    for step in 1..=10 {
        let positions = run.domain().owned().map(|g| g.anchor()).collect::<Vec<_>>();
        let mut threshold = 0.;
        if let [a, b] = positions.as_slice() {
            let r = (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2]).max(2.);
            let w = if let Some((old, prior, prob)) = previous {
                prior * k.density_ratio(old, r, 1. - prob).unwrap()
            } else {
                1.
            };
            threshold = w * k.association(r).unwrap();
            previous = if r < k.cutoff() {
                Some((r, w, threshold))
            } else {
                None
            };
        } else {
            previous = None;
        }
        let events = run.advance(&mut team).unwrap();
        if threshold > 1. {
            assert!((threshold - 1.1859062237867308).abs() < 1e-11);
            assert_eq!(events.associations, 1);
            certain.push(step);
        }
    }
    assert_eq!(certain, [8]);
}

#[test]
fn axial_domains_keep_close_tracks_separate_and_match_far_tracks() {
    use nerdss_rs::Model;
    let dir = common::Temp::new();
    let model = Model::load("tests/fixtures/fiber/chain.inp").unwrap();
    let far = std::path::Path::new("tests/fixtures/fiber/parallel.txt");
    let near = dir.0.join("near.txt");
    let text = std::fs::read_to_string(far)
        .unwrap()
        .replace("-20.000", " -0.125")
        .replace(" 20.000", "  0.125");
    std::fs::write(&near, text).unwrap();
    assert!(nerdss_rs::Simulation::with_coordinates(&model, 1, &near).is_err());
    let separate = Model::load("tests/fixtures/fiber/chain.inp")
        .unwrap()
        .with_independent_fibers()
        .unwrap();
    let mut bonds = 0;
    let mut breaks = 0;
    for seed in [1, 17, 123, 832] {
        let reference = point_frames_file(1, &model, far, seed, 4);
        let close = point_frames_file(1, &separate, &near, seed, 4);
        for n in [2, 4] {
            assert_eq!(point_frames_file(n, &model, far, seed, 4), reference);
            assert_eq!(point_frames_file(n, &separate, &near, seed, 4), close);
        }
        for (old, new) in reference.iter().zip(&close) {
            assert_eq!(old.len(), new.len());
            for (g, h) in old.iter().zip(new) {
                assert_eq!(g.members().len(), h.members().len());
                for (p, q) in g.members().iter().zip(h.members()) {
                    assert_eq!((p.id, p.position[0]), (q.id, q.position[0]));
                    assert_eq!(q.position[1], if q.id % 2 == 0 { -0.125 } else { 0.125 });
                    assert_eq!(q.position[2], 0.);
                    assert_eq!(q.id % 2, h.id() % 2);
                }
            }
        }
        for pair in close.windows(2) {
            bonds += usize::from(pair[1].len() < pair[0].len());
            breaks += usize::from(pair[1].len() > pair[0].len());
        }
    }
    assert!(bonds > 0 && breaks > 0);
}

#[test]
fn axial_domains_keep_a_soluble_partner_on_the_track_only_while_bound() {
    use std::path::Path;
    for (case, axial) in [("bulk-A", 0), ("bulk-R", 1)] {
        let path = Path::new("tests/fixtures/fiber").join(case);
        let model = nerdss_rs::Model::load(path.join("release.inp")).unwrap();
        let mut joined = false;
        let mut mobile = false;
        for seed in [1, 17, 123, 832] {
            let run = |n| point_frames_file(n, &model, &path.join("contact.txt"), seed, 2);
            let poses = run(1);
            for n in [2, 4] {
                assert_eq!(run(n), poses);
            }
            let mut released = false;
            for pair in poses.windows(2) {
                let now = &pair[1];
                let before = &pair[0];
                let track = now
                    .iter()
                    .flat_map(|g| g.members())
                    .find(|p| p.id == axial)
                    .unwrap();
                assert_eq!(track.position[1..], [0., 0.]);
                if now.len() == 1 {
                    joined = true;
                    if before.len() == 1 {
                        for (a, b) in now[0].members().iter().zip(before[0].members()) {
                            assert_eq!(a.position[1..], b.position[1..]);
                        }
                    }
                } else if before.len() == 1 {
                    released = true;
                } else if released {
                    let bulk = 1 - axial as usize;
                    mobile |= now[bulk].anchor()[1..] != before[bulk].anchor()[1..];
                }
            }
        }
        assert!(joined && mobile, "{case}");
    }
}

#[test]
fn axial_live_selection_survives_a_restart_before_a_certain_capture() {
    use nerdss_rs::{distributed::space::Dynamics, Model, PairKernel1D};
    let dir = common::Temp::new();
    let base = std::path::Path::new("tests/fixtures/fiber");
    for name in ["A.mol", "R.mol", "release.inp"] {
        std::fs::copy(base.join(name), dir.0.join(name)).unwrap();
    }
    dir.replace("release.inp", "939.993,939.993,939.993", "200,200,200");
    dir.replace("release.inp", "offRatekb = 10000000", "offRatekb = 2e6");
    dir.replace("release.inp", "nItr = 65", "nItr = 11");
    let model = Model::load(dir.0.join("release.inp")).unwrap();
    let path = base.join("contact.txt");
    let mut team = make_teams(1).pop().unwrap();
    let mut run = Dynamics::start(&model, 30110, Some(&path), [1; 3], &mut team).unwrap();
    let k = PairKernel1D::new(40., 0.1, 2., 988.19 / (16. * std::f64::consts::PI)).unwrap();
    let mut prior = None;
    for step in 1..=10 {
        let positions: Vec<_> = run.domain().owned().map(|g| g.anchor()[0]).collect();
        assert_eq!(positions.len(), 2);
        let r = (positions[1] - positions[0]).abs();
        if step < 10 {
            prior = k.encounter(r, prior).unwrap();
        } else {
            let e = prior.unwrap();
            let weight = e.weight()
                * k.density_ratio(e.distance(), r, 1. - e.probability())
                    .unwrap();
            assert!((k.association(r).unwrap() * weight - 1.2938056437819945).abs() < 1e-11);
            assert!(k.encounter(r, prior).is_err());
            let restart = dir.0.join("before-capture");
            run.save(&mut team, &restart).unwrap();
            run = Dynamics::resume(&model, &restart.join("manifest"), [1; 3], &mut team).unwrap();
        }
        let events = run.advance(&mut team).unwrap();
        assert_eq!(events.associations, u64::from(step == 10));
    }
    let expected = point_frames_file(1, &model, &path, 30110, 2);
    assert_eq!(expected.last().unwrap().len(), 1);
    assert_eq!(expected.last().unwrap()[0].members().len(), 2);
    for ranks in [2, 4] {
        assert_eq!(point_frames_file(ranks, &model, &path, 30110, 2), expected);
    }
}

#[test]
fn spherical_points_keep_rotating_dimers_within_the_wall_and_change_grid() {
    use nerdss_rs::Model;
    let dir = common::Temp::case("pair");
    let base = std::path::Path::new("tests/fixtures/sphere_pair");
    std::fs::copy(base.join("edge.inp"), dir.input()).unwrap();
    for name in ["A.mol", "R.mol"] {
        dir.replace(name, "Dr      = [0.0,0.0,0.0]", "Dr = [1,1,1]");
    }
    let model = Model::load(dir.input()).unwrap();
    let path = base.join("edge.txt");
    let one = point_frames_file(1, &model, &path, 17, 2);
    for n in [2, 4] {
        assert_eq!(one, point_frames_file(n, &model, &path, 17, 2));
    }
    assert_eq!(one[1].len(), 1);
    let mut rotated = false;
    for frame in &one[1..] {
        let [a, b] = frame[0].members() else {
            panic!("expected retained dimer")
        };
        for p in [a, b] {
            assert!(p.position[0].hypot(p.position[1]).hypot(p.position[2]) <= 25. + 1e-12);
        }
        let [x, y, z]: [f64; 3] = std::array::from_fn(|i| a.position[i] - b.position[i]);
        assert!((x.hypot(y).hypot(z) - 2.).abs() < 1e-11);
        rotated |= z.abs() > 0.05;
    }
    assert!(rotated);
    std::fs::copy(path, dir.0.join("start.txt")).unwrap();
    run_states(&dir, 4, "full", None);
    run_states(&dir, 2, "restarted", Some("full/restart-3/manifest"));
    let full = state_table(&dir, "full", 4, "domains");
    let tail = state_table(&dir, "restarted", 2, "domains");
    assert!(full.ends_with(tail.split_once('\n').unwrap().1));
}

#[test]
fn spherical_sources_use_the_inscribed_volume_on_each_owner() {
    let dir = population_case(
        "B:3",
        "B(x) -> NULL\nrate=1e10\nobserveLabel=b\nNULL -> B(x)\nrate=50000\nobserveLabel=b",
    );
    dir.replace(
        "short.inp",
        "WaterBox=[20,20,20]",
        "isSphere=true\nsphereR=10",
    );
    run_states(&dir, 1, "one", None);
    run_states(&dir, 4, "four", None);
    run_states(&dir, 2, "after", Some("four/restart-3/manifest"));
    let full = state_table(&dir, "one", 1, "domains");
    assert_eq!(full, state_table(&dir, "four", 4, "domains"));
    let tail = state_table(&dir, "after", 2, "domains");
    assert!(full.ends_with(tail.split_once('\n').unwrap().1));
    assert!(full.lines().count() > 30);
    for row in full.lines().skip(1) {
        let mut fields = row.split('\t').skip(3).map(|x| x.parse::<f64>().unwrap());
        let [x, y, z] = std::array::from_fn(|_| fields.next().unwrap());
        assert!(x.hypot(y).hypot(z) <= 10. + 1e-12);
    }
}

fn point_edit_batches(dir: &common::Temp) {
    use std::fs;
    for (old, new) in [("R", "C"), ("A", "D")] {
        let text = fs::read_to_string(dir.0.join(format!("{old}.mol"))).unwrap();
        fs::write(
            dir.0.join(format!("{new}.mol")),
            text.replace(&format!("Name    = {old}"), &format!("Name    = {new}")),
        )
        .unwrap();
    }
    for (file, l, r, add, on) in [
        ("before", "A", "R", "", 230),
        ("first", "A", "C", "C", 400),
        ("between", "A", "C", "", 180),
        ("second", "D", "C", "D", 320),
    ] {
        let mut s = String::new();
        if !add.is_empty() {
            s.push_str(&format!("start molecules\n{add} : 6\nend molecules\n"));
        }
        s.push_str(&format!("start reactions\n{l}(a) + {r}(r) <-> {l}(a!1).{r}(r!1)\nonRate3Dka={on}\noffRatekb=2e6\n"));
        if !add.is_empty() {
            s.push_str("sigma=2\n");
        }
        s.push_str("end reactions\n");
        fs::write(dir.0.join(file), s).unwrap();
    }
}

fn compare_point_edits(dir: &common::Temp, check: impl Fn(usize, [f64; 3])) {
    use nerdss_rs::{Model, Simulation};
    use std::fs;
    let edits = ["before", "first", "between", "second"];
    let files = edits.map(|name| dir.0.join(name));
    let base = Model::load(dir.input()).unwrap();
    let model = Model::load_with_additions(dir.input(), &files).unwrap();
    let mut start = Simulation::with_coordinates(&base, 17, dir.0.join("start.txt")).unwrap();
    start.step().unwrap();
    let path = dir.0.join("native");
    fs::write(&path, start.snapshot()).unwrap();
    let mut direct = Simulation::restore(&model, &path).unwrap();
    assert_eq!(direct.population(), 14);
    assert!(direct
        .particle_centers()
        .take(2)
        .eq(start.particle_centers()));
    for i in 1..=edits.len() {
        let prefix = Model::load_with_additions(dir.input(), &files[..i]).unwrap();
        let state = Simulation::restore(&prefix, &path).unwrap();
        fs::write(&path, state.snapshot()).unwrap();
    }
    let mut staged = Simulation::restore(&model, &path).unwrap();
    let out = dir.0.join("legacy");
    direct.run_to_with_cpp(1, &out).unwrap();
    let mut back =
        Simulation::import_cpp_with_rng(&model, out.join("restart.dat"), out.join("rng_state"))
            .unwrap();
    for _ in 1..=5 {
        assert_eq!(direct.snapshot(), staged.snapshot());
        assert_eq!(direct.snapshot(), back.snapshot());
        for (id, point) in direct.particle_centers() {
            let kind = match id.0 {
                0 => 0,
                1 => 1,
                2..=7 => 2,
                _ => 3,
            };
            check(kind, point);
        }
        direct.step().unwrap();
        staged.step().unwrap();
        back.step().unwrap();
    }
    run_states(dir, 2, "base", None);
    let start = Some("base/restart-1/manifest");
    run_edited(dir, 1, "direct", start, 5, &edits);
    run_edited(dir, 3, "prefix", start, 1, &edits[..2]);
    run_edited(
        dir,
        4,
        "staged",
        Some("prefix/restart-1/manifest"),
        5,
        &edits,
    );
    run_edited(dir, 2, "tail", Some("staged/restart-3/manifest"), 5, &edits);
    for name in ["domains", "copy_numbers", "changes"] {
        let full = state_table(dir, "direct", 1, name);
        assert_eq!(full, state_table(dir, "staged", 4, name));
        if name == "domains" {
            assert_eq!(full.lines().count(), 71);
            for row in full.lines().skip(1) {
                let mut fields = row.split('\t').skip(2);
                let kind = fields.next().unwrap().parse().unwrap();
                check(
                    kind,
                    std::array::from_fn(|_| fields.next().unwrap().parse().unwrap()),
                );
            }
        }
        if name != "changes" {
            let tail = state_table(dir, "tail", 2, name);
            assert!(full.ends_with(tail.split_once('\n').unwrap().1));
        }
    }
}

#[test]
fn planar_point_batches_use_lower_face_for_new_and_retried_centers() {
    for flat in [true, false] {
        let dir = common::Temp::case("pair");
        std::fs::copy("tests/fixtures/rate_restart/pair-history.inp", dir.input()).unwrap();
        dir.replace("short.inp", "[939.993,939.993,939.993]", "[16,16,10]");
        dir.replace(
            "short.inp",
            "restartWrite = 1000000",
            "restartWrite = 1\nassocDissocWrite=true",
        );
        std::fs::copy("tests/fixtures/plane/contact.txt", dir.0.join("start.txt")).unwrap();
        for name in ["A.mol", "R.mol"] {
            let d = if flat || name == "R.mol" {
                "D = [0.778,0.778,0]\nisLipid=true"
            } else {
                "D = [1.331,1.331,1.331]"
            };
            dir.replace(name, "D       = [20.0,20.0,20.0]", d);
        }
        point_edit_batches(&dir);
        compare_point_edits(&dir, |kind, point| {
            if flat || matches!(kind, 1 | 2) {
                assert_eq!(point[2], -5.);
            } else {
                assert!(point[2].abs() <= 5.);
            }
        });
    }
}

fn axial_batches(mode: &str) -> common::Temp {
    let dir = common::Temp::case("pair");
    let root = std::path::Path::new("tests/fixtures/fiber").join(mode);
    for name in ["A.mol", "R.mol"] {
        std::fs::copy(root.join(name), dir.0.join(name)).unwrap();
    }
    std::fs::copy(root.join("contact.txt"), dir.0.join("start.txt")).unwrap();
    std::fs::copy("tests/fixtures/rate_restart/pair-history.inp", dir.input()).unwrap();
    dir.replace("short.inp", "[939.993,939.993,939.993]", "[64,24,24]");
    dir.replace(
        "short.inp",
        "restartWrite = 1000000",
        "restartWrite = 1\nassocDissocWrite=true",
    );
    point_edit_batches(&dir);
    dir
}

#[test]
fn axial_point_batches_cover_both_soluble_partner_orders() {
    for mode in ["", "bulk-A", "bulk-R"] {
        let dir = axial_batches(mode);
        compare_point_edits(&dir, |kind, xyz| {
            let axial = if matches!(kind, 0 | 3) {
                mode != "bulk-R"
            } else {
                mode != "bulk-A"
            };
            if axial {
                assert_eq!(xyz[1..], [0., 0.]);
            }
        });
    }
}

#[test]
fn axial_point_batches_inherit_track_mode_at_all_restart_prefixes() {
    use nerdss_rs::{distributed::space::Dynamics, Model, Simulation};
    use std::fs;
    let dir = axial_batches("");
    dir.replace("start.txt", "   0.000   0.000", "   0.125   0.000");
    let path = dir.0.join("start.txt");
    let files = ["before", "first", "between", "second"].map(|name| dir.0.join(name));
    for separate in [false, true] {
        let load = |n| {
            let m = Model::load_with_additions(dir.input(), &files[..n]).unwrap();
            if separate {
                m.with_independent_fibers().unwrap()
            } else {
                m
            }
        };
        let base = load(0);
        let first = load(2);
        let model = load(4);
        let parent = dir.0.join("parent");
        let original = Simulation::with_coordinates(&base, 17, &path).unwrap();
        fs::write(&parent, original.snapshot()).unwrap();
        let result = Simulation::restore(&model, &parent);
        if separate {
            let all = result.unwrap();
            let staged = Simulation::restore(&first, &parent).unwrap();
            fs::write(&parent, staged.snapshot()).unwrap();
            assert_eq!(
                all.snapshot(),
                Simulation::restore(&model, &parent).unwrap().snapshot()
            );
            for (id, p) in all.particle_centers() {
                assert_eq!(p[1], if id.0 < 2 { 0.125 } else { 0. });
            }
        } else {
            assert!(result.err().unwrap().contains("distinct fiber lines"));
        }

        let mut team = make_teams(1).pop().unwrap();
        let start = dir.0.join(format!("domains-{separate}"));
        let run = Dynamics::start(&base, 17, Some(&path), [1; 3], &mut team).unwrap();
        run.save(&mut team, &start).unwrap();
        let manifest = &start.join("manifest");
        let model = &model;
        let n = std::thread::scope(|s| {
            let tasks = make_teams(4)
                .into_iter()
                .map(|mut team| {
                    s.spawn(move || {
                        let resumed = Dynamics::resume(model, manifest, [4, 1, 1], &mut team);
                        if !separate {
                            assert!(resumed.err().unwrap().contains("distinct fiber lines"));
                            return 0;
                        }
                        let mut state = resumed.unwrap();
                        state.advance(&mut team).unwrap();
                        let mut n = 0;
                        for p in state.domain().owned().flat_map(|g| g.members()) {
                            assert_eq!(p.position[1], if p.id < 2 { 0.125 } else { 0. });
                            n += 1;
                        }
                        n
                    })
                })
                .collect::<Vec<_>>();
            tasks.into_iter().map(|t| t.join().unwrap()).sum::<usize>()
        });
        assert_eq!(n, if separate { 14 } else { 0 });
    }
}

#[test]
fn hierarchical_diagonal_load_and_motion_match_one_owner() {
    use nerdss_rs::{distributed::space::Dynamics, Model};
    let dir = spatial_state_pair();
    dir.replace("short.inp", "[20,20,20]", "[128,128,128]");
    dir.replace("short.inp", "A:1(x~L),1(x~H)", "A:16(x~L),16(x~H)");
    let path = dir.0.join("start.txt");
    let coords: String = (1..=32)
        .map(|n| {
            let x = (n as f64 - 16.5) * 3.5;
            format!("ATOM  {n:5} COM    A {n:5}    {x:8.3}{x:8.3}{x:8.3}\n")
        })
        .collect();
    std::fs::write(&path, coords).unwrap();
    let path = &path;
    let model = &Model::load(dir.input()).unwrap();
    let run = |shape: [usize; 3]| {
        let ranks = shape.iter().product();
        let mut parts = std::thread::scope(|scope| {
            let jobs: Vec<_> = make_teams(ranks)
                .into_iter()
                .map(|mut team| {
                    scope.spawn(move || {
                        let mut engine =
                            Dynamics::start(model, 17, Some(path), shape, &mut team).unwrap();
                        engine.rebalance(&mut team).unwrap();
                        let before = engine.domain().owned().count();
                        engine.rebalance_hierarchical(&mut team).unwrap();
                        let after = engine.domain().owned().count();
                        for step in 1..=4 {
                            engine.advance(&mut team).unwrap();
                            if step == 2 {
                                engine.rebalance_hierarchical(&mut team).unwrap();
                            }
                            if step == 3 {
                                engine.rebalance(&mut team).unwrap();
                            }
                        }
                        (
                            before,
                            after,
                            engine.domain().owned().cloned().collect::<Vec<_>>(),
                        )
                    })
                })
                .collect();
            jobs.into_iter()
                .map(|job| job.join().unwrap())
                .collect::<Vec<_>>()
        });
        if ranks == 8 {
            assert_eq!(
                parts.iter().map(|p| p.0).collect::<Vec<_>>(),
                [16, 0, 0, 0, 0, 0, 0, 16]
            );
            assert!(parts.iter().all(|p| p.1 == 4));
        }
        let mut all: Vec<_> = parts.drain(..).flat_map(|p| p.2).collect();
        all.sort_by_key(|g| g.id());
        all
    };
    let oracle = run([1; 3]);
    for shape in [[2; 3], [1, 2, 2], [2, 1, 2], [2, 2, 1], [2, 1, 1]] {
        assert_eq!(run(shape), oracle, "{shape:?}");
    }
}

#[test]
fn imported_point_lifetimes_survive_a_rate_edit_release_and_repartition() {
    use nerdss_rs::{distributed::space::Dynamics, Model, Simulation};
    use std::{fs, path::Path};
    let dir = common::Temp::new();
    let gui = Path::new("tests/fixtures/gui");
    for f in ["A.mol", "B.mol"] {
        fs::copy(gui.join(f), dir.0.join(f)).unwrap();
    }
    fs::copy(gui.join("bind.inp"), dir.input()).unwrap();
    dir.replace("short.inp", "A : 12", "A : 1");
    dir.replace("short.inp", "B : 4", "B : 1");
    let coords = dir.0.join("coords");
    fs::write(
        &coords,
        include_str!("fixtures/pair/contact.txt").replace("COM    R", "COM    B"),
    )
    .unwrap();
    let base = Model::load(dir.input()).unwrap();
    let mut source = Simulation::with_coordinates(&base, 1, &coords).unwrap();
    source.step().unwrap();
    assert_eq!(source.links().count(), 1);
    let rates = dir.0.join("fast.inp");
    fs::write(&rates,"start reactions\nA(s)+B(s)<->A(s!1).B(s!1)\nonRate3Dka = 988.19\noffRatekb = 1e9\nend reactions\n").unwrap();
    let edited = Model::load_with_add(dir.input(), rates).unwrap();
    let path = dir.0.join("bound");
    fs::write(&path, source.snapshot()).unwrap();
    let mut serial = Simulation::restore(&edited, path).unwrap();
    serial.run_to(2, dir.0.join("serial")).unwrap();
    assert_eq!(serial.links().count(), 0);
    let expected = fs::read(dir.0.join("serial/transition_matrix_time.dat")).unwrap();
    let save = dir.0.join("shards");
    for n in [2, 4, 1] {
        let source = &source;
        let model = &edited;
        let save = &save;
        let expected = &expected;
        std::thread::scope(|scope| {
            for mut team in make_teams(n) {
                scope.spawn(move || {
                    let shape = [n, 1, 1];
                    let root = team.rank() == 0;
                    let mut run = if n == 2 {
                        let first = root.then_some(source);
                        let state =
                            Dynamics::from_simulation(model, shape, &mut team, 1, first).unwrap();
                        state.save(&mut team, save).unwrap();
                        state
                    } else {
                        Dynamics::resume(model, &save.join("manifest"), shape, &mut team).unwrap()
                    };
                    let mut data = run.transition_report(&mut team).unwrap();
                    run.advance(&mut team).unwrap();
                    let next = run.transition_report(&mut team).unwrap();
                    if root {
                        let mut both = data.take().unwrap();
                        both.extend(next.unwrap());
                        assert_eq!(&both, expected);
                    } else {
                        assert!(data.is_none() && next.is_none());
                    }
                });
            }
        });
    }
    assert!(fs::read_to_string(save.join("manifest"))
        .unwrap()
        .starts_with("NRDM7 "));
}

#[test]
fn shared_point_switch_baseline_is_hidden_only_in_the_initial_row() {
    let dir = spatial_contact('L', "A(x~H) -> A(x~L)\nrate=1000000\nobserveLabel=net\nB(x) + A(x~L) <-> B(x) + A(x~H)\nonRate3Dka=988.19\noffRatekb=700\nsigma=1\nobserveLabel=net");
    run_states(&dir, 4, "four", None);
    run_states(&dir, 1, "one", None);
    run_states(&dir, 2, "last", Some("four/restart-1/manifest"));
    let obs = state_table(&dir, "four", 4, "observables");
    assert!(obs.starts_with("Time (s),net\n0,0\n1e-07,2\n"), "{obs}");
    assert_eq!(state_table(&dir, "one", 1, "observables"), obs);
    let resumed = state_table(&dir, "last", 2, "observables");
    assert!(resumed.lines().skip(1).eq(obs.lines().skip(2)));
}

#[test]
fn rejected_release_does_not_increment_the_bond_class() {
    use std::fs;
    for blocked in [false, true] {
        let dir = spatial_state_pair();
        let membrane = fs::read_to_string("tests/fixtures/point_types/B.mol")
            .unwrap()
            .replace("D = [5.0,5.0,5.0]", "isLipid=true\nD = [5.0,5.0,0]");
        fs::write(dir.0.join("B.mol"), membrane).unwrap();
        dir.replace("short.inp", "end molecules", "B:1\nend molecules");
        dir.replace(
            "start.txt",
            "   0.500   0.000   0.000\n",
            "   0.500   0.000   0.000\nATOM      3 COM    B     3       8.000   0.000 -10.000\n",
        );
        dir.replace(
            "short.inp",
            "offRatekb=1e10",
            "offRatekb=0\nkcat=1e10\ncoupledRxnLabel=flip",
        );
        let block = if blocked {
            "A(x~H) + A(x~H) <-> A(x~H!1).A(x~H!1)\nonRate3Dka=1e7\noffRatekb=0\nsigma=8\n"
        } else {
            ""
        };
        dir.replace("short.inp", "end reactions", &format!(
            "A(x~L) -> A(x~H)\nrate=0\nrxnLabel=flip\n{block}A(x~L)+B(x)<->A(x~L!1).B(x!1)\nonRate3Dka=100\noffRatekb=0\nsigma=1\nend reactions"));
        run_states(&dir, 4, "four", None);
        run_states(&dir, 2, "two", Some("four/restart-1/manifest"));
        for (name, ranks) in [("four", 4), ("two", 2)] {
            let report = state_table(&dir, name, ranks, "dimer-events");
            let rows: Vec<_> = report.lines().skip(1).collect();
            assert_eq!(rows.len(), if ranks == 4 { 6 } else { 5 });
            let release = u64::from(!blocked);
            for (i, row) in rows.iter().rev().take(4).rev().enumerate() {
                let count = if i == 0 { release } else { 0 };
                assert_eq!(
                    *row,
                    format!(
                        "{}\t{}\t0\t{count}\t0\t0\t0\t{count}\t0\t0",
                        i + 2,
                        1 - release
                    )
                );
            }
        }
    }
}

#[test]
fn point_owner_considers_the_blocker_beside_its_remote_partner() {
    use common::Temp;
    use std::fs;
    let dir = Temp::case("pair");
    dir.replace("short.inp", "988.19", "1e9");
    dir.replace("short.inp", "R : 1", "R : 2");
    dir.replace(
        "short.inp",
        "end parameters",
        "overlapSepLimit=1.5\nend parameters",
    );
    for k in ["A", "R"] {
        dir.replace(
            &format!("{k}.mol"),
            &format!("Name    = {k}"),
            &format!("Name = {k}\ncheckOverlap=true"),
        );
    }
    let model = nerdss_rs::Model::load(dir.input()).unwrap();
    let path = dir.0.join("coords");
    // Mirror the serial system control so the first A owns the proposal
    // and a second R is on the other side of the split.
    for (x, groups) in [("-2.000", 3), ("-50.00", 2)] {
        fs::write(&path,format!("ATOM      1 COM    A     1       1.002   0.000   0.000\nATOM      2 COM    R     2      {x}   0.000   0.000\nATOM      3 COM    R     3      -1.000   0.000   0.000\n")).unwrap();
        let one = point_frames_file(1, &model, &path, 1, 3);
        let two = point_frames_file(2, &model, &path, 1, 3);
        assert_eq!(one, two);
        assert_eq!(one[1].len(), groups);
    }
}
