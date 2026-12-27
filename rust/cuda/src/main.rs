//! Bounded G2 evaluation. Run from the exported PBS job directory.
mod device;
use device::{Device, Stats};
use nerdss_rs::{
    batch::{contacts, cpu_contacts, CandidateSearch, Reference, Site},
    workers::Workers,
    ComplexId, Contact, Endpoint, Model, ParticleId, Simulation,
};
use nerdss_rs_rayon::Pool;
use std::{fs::File, io::Write, path::Path, sync::Arc, time::Instant};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const SEED: u32 = 123;
const RADIUS: f64 = 5.;
const MODES: [&str; 5] = ["serial", "rayon4", "rayon16", "rayon32", "cuda"];

fn site(id: usize, position: [f64; 3]) -> Site {
    Site {
        key: Endpoint::new(id as u64, 0),
        owner: ComplexId(ParticleId(id as u64)),
        position,
    }
}

fn population(n: usize, occupancy: f64) -> Vec<Site> {
    // Seeded SplitMix64 for isolated uniform coordinates only. The real
    // trajectory below uses the solver's own initialization and stream.
    let mut state = u64::from(SEED);
    let mut random = || {
        state = state.wrapping_add(0x9e3779b97f4a7c15);
        let mut value = state;
        value = (value ^ (value >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((value ^ (value >> 31)) >> 11) as f64 / (1_u64 << 53) as f64
    };
    let side = 2. * RADIUS * (n as f64 / occupancy).cbrt();
    (0..n)
        .map(|i| site(i, std::array::from_fn(|_| (random() - 0.5) * side)))
        .collect()
}

fn validate(device: &Device, sites: &[Site], radius: f64) -> Result<Vec<Contact>> {
    let mut reference = Reference.candidates(sites, radius)?;
    let mut actual = device.candidates(sites, radius)?;
    reference.sort_unstable();
    actual.sort_unstable();
    assert!(actual.windows(2).all(|w| w[0] != w[1]));
    assert_eq!(actual.len(), reference.len());
    assert!(actual == reference, "candidate membership differs");
    let oracle = cpu_contacts(sites, radius, None)?;
    assert!(
        contacts(sites, radius, device)? == oracle,
        "ordered contacts differ"
    );
    println!(
        "verified sites={} candidates={} contacts={}",
        sites.len(),
        actual.len(),
        oracle.len()
    );
    device.take_stats();
    Ok(oracle)
}

fn edge_cases(device: &Device) -> Result<()> {
    let mut sites = vec![
        site(0, [-2., 0., 0.]),
        site(1, [0.; 3]),
        site(2, [2., 0., 0.]),
        site(3, [2.0_f64.next_up(), 0., 0.]),
        site(4, [0., 0., 8.]),
        site(5, [0.; 3]),
    ];
    sites[5].owner = sites[1].owner;
    for planar in [false, true] {
        if planar {
            for p in &mut sites {
                p.position[2] = 0.;
            }
        }
        let oracle = validate(device, &sites, 2.)?;
        let found = |a, b| {
            oracle
                .iter()
                .any(|c| (c.a.particle.0, c.b.particle.0) == (a, b))
        };
        assert!(found(0, 1) && found(1, 2) && !found(1, 3) && !found(1, 5));
        assert_eq!(found(1, 4), planar);
    }
    // Coincident sites force a second pass for the complete list.
    let dense: Vec<_> = (0..48).map(|id| site(id, [0.; 3])).collect();
    assert_eq!(validate(device, &dense, RADIUS)?.len(), 48 * 47 / 2);
    Ok(())
}

fn record(
    out: &mut File,
    case: &str,
    n: usize,
    mode: &str,
    rep: usize,
    wall: u128,
    stats: Stats,
) -> Result<()> {
    writeln!(
        out,
        "{case}\t{n}\t{mode}\t{rep}\t{wall}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        stats.calls,
        stats.candidates,
        stats.prepare_ns,
        stats.upload_ns,
        stats.sort_ns,
        stats.enumerate_ns,
        stats.download_ns
    )?;
    Ok(())
}

fn worker(mode: &str, device: &Arc<Device>) -> Result<Option<Arc<dyn Workers>>> {
    match mode {
        "serial" => Ok(None),
        "cuda" => Ok(Some(device.clone())),
        _ => Ok(Some(Arc::new(Pool::new(
            mode.strip_prefix("rayon").unwrap().parse()?,
        )?))),
    }
}

fn isolated(device: &Arc<Device>, out: &mut File) -> Result<()> {
    for (label, density) in [("sparse", 0.125), ("dense", 1.)] {
        for n in [10_000, 100_000, 1_000_000] {
            let sites = population(n, density);
            let oracle = validate(device, &sites, RADIUS)?;
            for mode in MODES {
                let pool = worker(mode, device)?;
                for rep in 0..=3 {
                    let start = Instant::now();
                    let computed = if mode == "cuda" {
                        contacts(&sites, RADIUS, device.as_ref())?
                    } else {
                        cpu_contacts(&sites, RADIUS, pool.as_deref())?
                    };
                    let wall = start.elapsed().as_nanos();
                    assert!(computed == oracle, "mismatched {label} {n} {mode}");
                    let stats = device.take_stats();
                    assert_eq!(stats.calls, u64::from(mode == "cuda"));
                    record(out, label, n, mode, rep, wall, stats)?;
                }
            }
        }
    }
    Ok(())
}

fn trajectory(device: &Arc<Device>, out: &mut File, large: bool) -> Result<()> {
    let (size, end) = if large { (100_000, 64) } else { (2000, 1999) };
    let mut reference = None;
    for rep in 0..=3 {
        for index in 0..MODES.len() {
            let mode = MODES[(index + rep) % MODES.len()];
            let path = format!("runs/{mode}-{rep}");
            let start = Instant::now();
            let mut model = Model::load("inputs/pair/model.inp")?;
            if let Some(pool) = worker(mode, device)? {
                model = model.with_workers(pool);
            }
            let mut sim = Simulation::new(&model, SEED)?;
            sim.run_to(end, &path)?;
            let wall = start.elapsed().as_nanos();
            let snapshot = sim.snapshot();
            assert!(
                reference.get_or_insert_with(|| snapshot.clone()) == &snapshot,
                "restart differs in {path}"
            );
            let stats = device.take_stats();
            assert_eq!(stats.calls, if mode == "cuda" { 2 * end } else { 0 });
            record(out, "binding", size, mode, rep, wall, stats)?;
            println!("trajectory {path} wall_ns={wall} batches={}", stats.calls);
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let mut out = File::create("runs.tsv")?;
    writeln!(out, "case\tsites\tmode\trep\twall_ns\tbatches\tcandidates\tprepare_ns\tupload_ns\tsort_ns\tenumerate_ns\tdownload_ns")?;
    let start = Instant::now();
    let device = Arc::new(Device::new(Path::new("search.ptx"))?);
    let setup = start.elapsed().as_nanos();
    println!("CUDA context and PTX setup_ns={setup}");
    edge_cases(&device)?;
    let large = std::env::var("G2_LARGE").as_deref() == Ok("1");
    if large {
        let wide = [-1731., -16., -14., 0., 14., 16., 1731.]
            .into_iter()
            .enumerate()
            .map(|(i, x)| site(i, [x, 0., 0.]))
            .collect::<Vec<_>>();
        assert_eq!(validate(&device, &wide, 2.)?.len(), 2);
    } else {
        isolated(&device, &mut out)?;
    }
    trajectory(&device, &mut out, large)
}
