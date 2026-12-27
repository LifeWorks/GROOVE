//! Run the unmodified intrinsic sample only until its first observed release.
use nerdss_rs::{Model, Simulation};
use std::{env, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let [old, current, dst]: [PathBuf; 3] = env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "expected previous directory, current directory and output")?;
    let a = Model::load_with_template(old.join("parms.inp"), "pip2", old.join("macro/pip2.mol"))?;
    let b = Model::load(current.join("parms.inp"))?;
    let mut sim = Simulation::new(&a, 123)?;
    let mut prior: Vec<_> = sim.particle_surface_counts().collect();
    assert_eq!(sim.surface_bound(), 0);
    let mut first = None;
    let cut = dst.join("bound.rsdat");
    for step in 1..=250_000 {
        sim.step()?;
        assert_eq!(sim.iteration(), step);
        assert_eq!(sim.population(), prior.len());
        let mut release = None;
        for (last, (id, count)) in prior.iter_mut().zip(sim.particle_surface_counts()) {
            assert_eq!(last.0, id);
            if last.1 > count {
                release = Some(id);
            }
            last.1 = count;
        }
        let attached: usize = prior.iter().map(|&(_, count)| count).sum();
        assert_eq!(attached, sim.surface_bound());
        if first.is_none() && attached != 0 {
            fs::write(&cut, sim.snapshot())?;
            first = Some(step);
            println!("first binding at step {step}, occupied {attached}");
        }
        if let Some(id) = release {
            println!("release of {id:?} at step {step}, occupied {attached}");
            let mut resumed = Simulation::restore(&b, &cut)?;
            assert_eq!(Some(resumed.iteration()), first);
            assert!(resumed.surface_bound() > 0);
            while resumed.iteration() < step {
                resumed.step()?;
            }
            let expected = sim.snapshot();
            let result = resumed.snapshot();
            fs::write(dst.join("continuous.rsdat"), &expected)?;
            fs::write(dst.join("resumed.rsdat"), &result)?;
            if result != expected {
                return Err("release checkpoint differs after template transition".into());
            }
            println!("passed seed=123 step={step}");
            return Ok(());
        }
        if step % 5000 == 0 {
            println!("step {step}, occupied {attached}");
        }
    }
    Err("no release within 250000 steps".into())
}
