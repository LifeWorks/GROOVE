//! Replicated serial oracle for tests only. The domain receives just its shard.
use nerdss_rs::distributed::{
    space::{Domain, Grid, Group, Member},
    Exchange,
};
use std::collections::BTreeSet;
type Result<T> = std::result::Result<T, String>;
const SIZE: [f64; 3] = [24.; 3];
const R: f64 = 0.75;

fn initial() -> Vec<Group> {
    let member = |id, position| Member {
        id,
        kind: id as usize % 3,
        position,
    };
    let mut groups = vec![Group::new(vec![
        member(9, [10., -8., -8.]),
        member(1, [-10., -8., -8.]),
    ])
    .unwrap()];
    for (i, pos) in [
        [-0.25, -5., -5.],
        [0.25, -5., -5.],
        [-0.25, -0.25, 4.],
        [0.25, 0.25, 4.],
        [-0.2; 3],
        [0.2; 3],
        [-10., 8., 8.],
        [10.5, -8., -8.],
        [10.5, 8., 8.],
        [0., 5., -5.],
        [-0.75, 5., -5.],
    ]
    .into_iter()
    .enumerate()
    {
        groups.push(Group::new(vec![member(20 + i as u64, pos)]).unwrap());
    }
    groups
}
fn motion(g: &mut Group, step: u32) -> Result<()> {
    let sign = if step == 1 { 1. } else { -1. };
    if g.id() == 1 {
        return g.transform(
            SIZE,
            [0., -8., -8.],
            [0.; 3],
            [0., 0., sign * std::f64::consts::PI],
        );
    }
    let delta = match g.id() {
        20 => [3., 0., 0.],
        22 => [3., 3., 0.],
        24 => [3.; 3],
        26 => [20., 0., 0.],
        _ => return Ok(()),
    };
    g.transform(SIZE, g.anchor(), delta.map(|x| x * sign), [0.; 3])
}

pub fn contract(team: &mut dyn Exchange) -> Result<String> {
    let (n, rank) = (team.size(), team.rank());
    let shape = match n {
        1 => [1, 1, 1],
        2 => [2, 1, 1],
        4 => [2, 2, 1],
        8 => [2, 2, 2],
        16 => [4, 2, 2],
        _ => return Err("unsupported test size".into()),
    };
    let grid = Grid::new(SIZE, shape)?;
    let mut serial = initial();
    let owner = |p: [f64; 3]| {
        let c: [usize; 3] =
            std::array::from_fn(|d| ((p[d] + 12.) * shape[d] as f64 / 24.).floor() as usize);
        c[0] + shape[0] * (c[1] + shape[1] * c[2])
    };
    let mut domain = Domain::new(
        grid,
        rank,
        R,
        serial.iter().filter(|g| owner(g.anchor()) == rank).cloned(),
    )?;
    assert!(domain.contacts(None).is_err());
    let mut text = String::new();
    for step in 0..3 {
        if step == 0 {
            domain.refresh(team)?;
        } else {
            for g in &mut serial {
                motion(g, step)?;
            }
            domain.advance(team, |g| motion(g, step))?;
        }
        let wanted: Vec<_> = serial
            .iter()
            .filter(|g| owner(g.anchor()) == rank)
            .collect();
        if domain.owned().collect::<Vec<_>>() != wanted {
            return Err(format!("ownership or position mismatch {rank} {step}"));
        }
        let points: Vec<_> = serial
            .iter()
            .flat_map(|g| g.members().iter().map(move |p| (g, p)))
            .collect();
        let mut ghosts = BTreeSet::new();
        let mut pairs = BTreeSet::new();
        for &(g, p) in &points {
            let inside = (0..3).all(|d| {
                let cell = (rank / shape[..d].iter().product::<usize>()) % shape[d];
                let width = 24. / shape[d] as f64;
                let lo = width * cell as f64 - 12.;
                p.position[d] >= lo - R && p.position[d] <= lo + width + R
            });
            if owner(g.anchor()) != rank && inside {
                ghosts.insert(p.id);
            }
            if owner(p.position) != rank {
                continue;
            }
            for &(h, q) in &points {
                let d2: f64 = (0..3)
                    .map(|i| (p.position[i] - q.position[i]).powi(2))
                    .sum();
                if p.id < q.id && g.id() != h.id() && d2 <= R * R {
                    pairs.insert((p.id, q.id));
                }
            }
        }
        let hits = domain.contacts(None)?;
        let actual: Vec<_> = hits
            .iter()
            .map(|c| (c.a.particle.0, c.b.particle.0))
            .collect();
        if actual != pairs.iter().copied().collect::<Vec<_>>()
            || !domain.ghost_ids().eq(ghosts.iter().copied())
        {
            return Err(format!(
                "site halo or contact mismatch {rank} {step}: {actual:?} {pairs:?} {ghosts:?}"
            ));
        }
        let count: usize = wanted.iter().map(|g| g.members().len()).sum();
        text.push_str(&format!(
            "{n}\t{rank}\t{step}\t{count}\t{}\t{}\t{}\n",
            wanted.len(),
            ghosts.len(),
            hits.len()
        ));
    }
    Ok(text)
}
