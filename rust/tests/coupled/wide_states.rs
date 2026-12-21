use super::*;

const PAIR: &str = "A(c) + A(q) <-> A(c!1).A(q!1)";
const COO: &str = "tests/fixtures/sites/homoTrimer-cycle.txt";

fn inputs() -> (Temp, String) {
    let tmp = Temp::case("homoTrimer");
    let mol = tmp.0.join("A.mol");
    let extra = "x 0.15 0.10 0.05\ny -0.1 0.2 -0.2\nstate = c~U~P\nstate = q~U~P\nstate = x~U~P\nstate = y~U~P\n";
    fs::write(&mol, fs::read_to_string(&mol).unwrap() + "\n" + extra).unwrap();
    let text = fs::read_to_string(Path::new(COO).with_extension("inp")).unwrap();
    (tmp, text)
}

fn pair(first: &str, second: &str) -> String {
    format!("A(c~U{first}) + A(q~U{second}) <-> A(c~U!1{first}).A(q~U!1{second})")
}

fn check(tmp: &Temp, input: &str, bound: bool) {
    fs::write(tmp.input(), input).unwrap();
    let model = Model::load(tmp.input()).unwrap();
    let mut sim = Simulation::with_coordinates(&model, 123, COO).unwrap();
    sim.step().unwrap();
    assert_eq!(sim.links().count(), usize::from(bound), "{input}");
    let path = tmp.0.join("first");
    fs::write(&path, sim.snapshot()).unwrap();
    let mut resumed = Simulation::restore(&model, &path).unwrap();
    for _ in 1..10 {
        resumed.step().unwrap();
        sim.step().unwrap();
        assert_eq!(resumed.snapshot(), sim.snapshot());
    }
}

#[test]
fn both_endpoints_match_each_auxiliary_state_in_any_order() {
    let (tmp, text) = inputs();
    for x in ["U", "P"] {
        for y in ["U", "P"] {
            let header = text.replace("A : 2", &format!("A : 2(c~U,q~U,x~{x},y~{y})"));
            for (a, b) in [(",x~P,y~U", ""), ("", ",y~U,x~P"), (",y~U,x~P", ",x~P,y~U")] {
                check(
                    &tmp,
                    &header.replace(PAIR, &pair(a, b)),
                    x == "P" && y == "U",
                );
            }
        }
    }
}

#[test]
fn independent_rates_distinguish_each_site_and_reject_ambiguous_guards() {
    let (tmp, text) = inputs();
    let (header, body) = text.split_once("start reactions").unwrap();
    let first = body
        .split_once("end reactions")
        .unwrap()
        .0
        .replace(PAIR, &pair(",y~U,x~U", ""));
    let variants = |guard: &str| {
        format!(
            "{header}start reactions\n{first}\n{}\nend reactions\n",
            first
                .replace(",y~U,x~U", guard)
                .replace("onRate3Dka = 10000000.0", "onRate3Dka = 0")
        )
    };
    for guard in [",x~P,y~U", ",y~P,x~U"] {
        check(&tmp, &variants(guard), true);
        check(
            &tmp,
            &variants(guard).replace("A : 2", &format!("A : 2(c~U,q~U{guard})")),
            false,
        );
    }
    for guard in [",x~U,y~U", ",y~U", ",x~U,x~P", ",c~P,x~U"] {
        fs::write(tmp.input(), variants(guard)).unwrap();
        assert!(Model::load(tmp.input()).is_err(), "{guard}");
    }
}

#[test]
fn free_switch_can_enable_multi_site_binding_in_the_same_step() {
    let (tmp, text) = inputs();
    let input = text.replace(PAIR, &pair(",y~U,x~P", ",x~P,y~U")).replace(
        "end reactions",
        "A(x~U,y~U) -> A(y~U,x~P)\n    rate = 1e10\nend reactions",
    );
    check(&tmp, &input, true);
    check(&tmp, &input.replace("rate = 1e10", "rate = 0"), false);
}

#[test]
fn stateful_auxiliaries_and_catalytic_release_round_trip() {
    let (tmp, text) = inputs();
    for site in ["c", "q"] {
        let input = text
            .replace(PAIR, &pair(",x~P,y~U", ",y~U,x~P"))
            .replace("A : 2", "A : 2(c~U,q~U,x~P,y~U)")
            .replace("offRatekb = 1000000000.0",
                "offRatekb = 0\n    kcat = 1e10\n    coupledRxnLabel = change")
            .replace("end reactions", &format!("A({site}~U) -> A({site}~P)\n    rate = 0\n    rxnLabel = change\nend reactions"));
        fs::write(tmp.input(), input).unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::with_coordinates(&model, 123, COO).unwrap();
        let dir = tmp.0.join(site);
        sim.run_to_with_cpp(1, &dir).unwrap();
        let (a, b) = sim.links().next().unwrap();
        let target = usize::from(site == "q");
        let endpoint = if a.site == target { a } else { b };
        let mut copy =
            Simulation::import_cpp_with_rng(&model, dir.join("restart.dat"), dir.join("rng_state"))
                .unwrap();
        for run in [&mut sim, &mut copy] {
            run.step().unwrap();
            assert_eq!(run.links().count(), 0);
            for (id, row) in run.snapshot().lines().skip(3).take(2).enumerate() {
                let mut expected = [0, 0, 1, 0];
                if id as u64 == endpoint.particle.0 {
                    expected[target] = 1;
                }
                let values = row
                    .split_whitespace()
                    .rev()
                    .take(4)
                    .map(|x| x.parse::<usize>().unwrap())
                    .collect::<Vec<_>>();
                assert_eq!(values, expected.into_iter().rev().collect::<Vec<_>>());
            }
        }
    }
}
