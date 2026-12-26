"""A worker-only slot-order control. Never modify either archived input or output."""
import csv
from pathlib import Path
import sys
from zipfile import ZipFile
from transfer_balance import replay
from transfer_site import root


def change(path, old, new):
    p = Path("rust/src") / path
    text = p.read_text()
    assert text.count(old) == 1, old
    p.write_text(text.replace(old, new))


def patch():
    # This two-template control has no bonds. Record which physical
    # slots become vacant in destruction order. The original solver
    # fills vacancies last-in-first-out, then moves the tail into holes.
    change("assembly.rs", "pub(crate) struct SiteState {", """pub(crate) struct SiteState {
    pub(crate) slots: Vec<u64>,
    pub(crate) vacant: Vec<usize>,""")
    change("assembly/population.rs", "let mut remove = BTreeSet::new();", """
        if self.iteration == 0 {
            self.sites.slots = self.particles.iter().map(|p| p.id.0).collect();
        }
        let mut remove = BTreeSet::new();""")
    change("assembly/population.rs", "remove.insert(slot);", """
                if remove.insert(slot) {
                    let id = self.particles[slot].id.0;
                    let at = self.sites.slots.iter().position(|&x| x == id).unwrap();
                    self.sites.vacant.push(at);
                }""")
    change("assembly/population.rs", "let id = ParticleId(self.next_id);", """
                let id = ParticleId(self.next_id);
                if let Some(at) = self.sites.vacant.pop() {
                    self.sites.slots[at] = id.0;
                } else {
                    self.sites.slots.push(id.0);
                }""")
    change("assembly.rs", "for (i, contacts) in lists.iter_mut().enumerate() {", """
        let mut visits: Vec<_> = lists.iter_mut().enumerate().collect();
        visits.sort_by_key(|(i, _)| {
            let id = trial.particles[*i].id.0;
            trial.sites.slots.iter().position(|&x| x == id).unwrap()
        });
        eprintln!("visit {} {:?}", trial.iteration,
            visits.iter().map(|(i,_)| trial.particles[*i].id.0).collect::<Vec<_>>());
        // Vacancies are removed only after ordering the current step.
        while !trial.sites.vacant.is_empty() {
            let last = trial.sites.slots.len()-1;
            if let Some(at) = trial.sites.vacant.iter().position(|&v| v == last) {
                trial.sites.vacant.swap_remove(at);
                trial.sites.slots.pop();
            } else {
                let at = trial.sites.vacant.pop().unwrap();
                trial.sites.slots.swap_remove(at);
            }
        }
        for (i, contacts) in visits {""")


if sys.argv[1] == "patch":
    patch()
else:
    with ZipFile("rust/reports/9yb/reference.zip") as archive:
        archive.extractall(root)
    with (root / "order.tsv").open("w") as out:
        table = csv.writer(out, delimiter="\t", lineterminator="\n")
        table.writerow("case step cppA cppB A B same_poses same_rng cpp_header cpp_live rust_live".split())
        replay("rates", table)
    print((root / "rates/replay.log").read_text())
    with (root / "order.tsv").open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    assert len(rows) == 11
    for t, row in enumerate(rows):
        assert row["cppA"] == row["A"] and row["cppB"] == row["B"]
        assert row["same_poses"] == "1"
        assert row["same_rng"] == ("1" if t else "-")
