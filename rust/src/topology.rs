//! PSF topology of the particles present at the beginning of this segment.
use crate::{output::decimal, Simulation};
use std::io::{self, Write};
impl Simulation<'_> {
    pub(crate) fn psf(&self, out: &mut impl Write) -> io::Result<()> {
        let n = self.population();
        let remarks = [
            "PSF for entire system".to_owned(),
            format!("total molecules: {n}"),
            format!("total complexes: {}", self.complex_count()),
        ];
        writeln!(out, "PSF CMAP CHEQ\n\n{:8} !NTITLE", remarks.len())?;
        for remark in remarks {
            writeln!(out, "REMARKS {remark}")?;
        }
        let units: usize = self.particles.iter().map(|x| x.offsets.len() + 1).sum();
        writeln!(out, "\n{units:8} !NATOM")?;
        let mut serial = 1;
        let mut bonds = vec![];
        let mut first_site = std::collections::BTreeMap::new();
        for (i, p) in self.particles.iter().enumerate() {
            let t = &self.model.templates[p.kind];
            if self.complexes.linked(p.id) {
                first_site.insert(p.id, serial + 1);
            }
            let name = &t.name[..t.name.len().min(3)];
            let mass = decimal(t.mass);
            for [a, b] in &t.bonds {
                bonds.push((serial + a, serial + b))
            }
            let sites = t.sites.iter().enumerate().map(|(j, s)| {
                let color = match j {
                    0..=2 => "N",
                    3..=5 => "LPA",
                    _ => "O",
                };
                (&s.name[..s.name.len().min(3)], color)
            });
            for (label, color) in std::iter::once(("COM", "O")).chain(sites) {
                writeln!(out,"{serial:8} {name:>4} {i:4} {label:>4} {color:>4}    0          0 {mass:>10}         0")?;
                serial += 1;
            }
        }
        for (a, b) in self.links() {
            bonds.push((
                first_site[&a.particle] + a.site,
                first_site[&b.particle] + b.site,
            ));
        }
        writeln!(out, "\n\n{:8} !NBOND: bonds", bonds.len())?;
        for line in bonds.chunks(4) {
            for (a, b) in line {
                write!(out, "{a:8}{b:8}")?
            }
            if line.len() == 4 {
                writeln!(out)?;
            }
        }
        Ok(())
    }
}
