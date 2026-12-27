//! Optional bonded-complex JSON snapshots. All string fields come from
//! validated ASCII identifiers or canonical reaction labels.
use crate::{angles::pose_quaternion, spatial::distance, AssociationAngles, Endpoint, Simulation};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{self, BufWriter, Write},
    path::Path,
};

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn angle(value: Option<f64>) -> String {
    value.map_or_else(|| "null".into(), |v| format!("{v:?}"))
}

impl Simulation<'_> {
    pub(crate) fn write_bonded(&self, dir: &Path) -> io::Result<()> {
        let tmp = dir.join("snapshot.tmp");
        let mut out = BufWriter::new(File::create(&tmp)?);
        self.write_bonded_json(&mut out)?;
        out.flush()?;
        drop(out);
        fs::rename(tmp, dir.join(format!("{}.json", self.iteration)))
    }

    pub(crate) fn write_bonded_json(&self, out: &mut impl Write) -> io::Result<()> {
        write!(out, "[")?;
        for (index, group) in self.complexes.groups.iter().enumerate() {
            if index > 0 {
                write!(out, ",")?;
            }
            self.write_group(out, group)?;
        }
        writeln!(out, "]")
    }

    pub(crate) fn write_group(&self, out: &mut impl Write, group: &[usize]) -> io::Result<()> {
        let templates = &self.model.templates;
        let point = |i: usize| &self.particles[group[i]];
        let mut types = BTreeMap::new();
        let mut edges: Vec<Edge<'_>> = Vec::new();
        let mut names = Vec::with_capacity(group.len());
        let mut coords = Vec::with_capacity(group.len());
        let mut rotations = Vec::with_capacity(group.len());
        for (i, &slot) in group.iter().enumerate() {
            let p = &self.particles[slot];
            let t = &templates[p.kind];
            names.push(t.name.as_str());
            let pos: [f64; 3] = std::array::from_fn(|k| p.center[k] + 0.5 * self.model.size[k]);
            let q = pose_quaternion(t, &p.offsets).map_err(invalid)?;
            if !pos.iter().chain(&q).all(|x| x.is_finite()) {
                return Err(invalid("non-finite bond pose"));
            }
            coords.push(pos);
            rotations.push(q);
            for (site, leg) in t.sites.iter().enumerate() {
                let a = Endpoint {
                    particle: p.id,
                    site,
                };
                let Some(b) = self.partner(a) else { continue };
                if b < a {
                    continue;
                }
                // Component members are in stable ID order, including
                // after physical slots have moved during compaction.
                let j = group
                    .binary_search_by_key(&b.particle, |&s| self.particles[s].id)
                    .map_err(|_| invalid("bond leaves component"))?;
                let other = point(j);
                let opposite = &templates[other.kind].sites[b.site];
                let (label, radius, angles, reversed) = if let Some(rules) = &self.model.rules.pair
                {
                    let rule = rules
                        .lookup(p, other)
                        .ok_or_else(|| invalid("missing point rule"))?;
                    (
                        rule.product.clone(),
                        rule.kernel.radius(),
                        AssociationAngles::default(),
                        !p.matches(rule.reactants[0]),
                    )
                } else if let Some(rules) = &self.model.assembly {
                    let rule = rules
                        .lookup(self, [a, b])
                        .ok_or_else(|| invalid("missing assembly rule"))?;
                    (
                        rule.label.clone(),
                        rule.radius,
                        rule.angles,
                        (p.kind, site) != (rule.kinds[0], rule.sites[0]),
                    )
                } else {
                    // Rust fixed links have no forward reaction. Assign a
                    // local type and record the actual site separation.
                    let position = |m: usize, s: usize| {
                        std::array::from_fn(|k| point(m).center[k] + point(m).offsets[s][k])
                    };
                    let radius = distance(position(i, site), position(j, b.site));
                    (
                        format!("fixed_{i}_{site}_{j}_{}", b.site),
                        radius,
                        AssociationAngles::default(),
                        false,
                    )
                };
                if !radius.is_finite() {
                    return Err(invalid("non-finite bond radius"));
                }
                types.insert(label.clone(), (radius, angles));
                // Keep theta1, phi1 and n1 aligned with the first reactant
                // even when its local member index is larger.
                edges.push(if reversed {
                    (j, i, &opposite.name, &leg.name, label)
                } else {
                    (i, j, &leg.name, &opposite.name, label)
                });
            }
        }
        write_component(out, types, edges, &coords, &names, &rotations)
    }
}

type Edge<'a> = (usize, usize, &'a str, &'a str, String);

pub(crate) fn write_component(
    out: &mut impl Write,
    types: BTreeMap<String, (f64, AssociationAngles)>,
    edges: Vec<Edge<'_>>,
    coords: &[[f64; 3]],
    names: &[&str],
    rotations: &[[f64; 4]],
) -> io::Result<()> {
    write!(out, "{{\"bond_types\":{{")?;
    for (n, (label, (sigma, a))) in types.into_iter().enumerate() {
        if n > 0 {
            write!(out, ",")?;
        }
        let [n1, n2] = a.normals;
        write!(
            out,
            r#"{label:?}:{{"n1":{n1:?},"n2":{n2:?},"omega":{},"phi1":{},"phi2":{},"sigma":{sigma:?},"theta1":{},"theta2":{}}}"#,
            angle(a.omega),
            angle(a.phi[0]),
            angle(a.phi[1]),
            angle(a.theta[0]),
            angle(a.theta[1])
        )?;
    }
    write!(out, "}},\"bonds\":[")?;
    for (n, (i, j, site1, site2, label)) in edges.into_iter().enumerate() {
        if n > 0 {
            write!(out, ",")?;
        }
        write!(
            out,
            r#"{{"molindex1":{i},"molindex2":{j},"site1":{site1:?},"site2":{site2:?},"type":{label:?}}}"#
        )?;
    }
    write!(
        out,
        r#"],"coords":{coords:?},"names":{names:?},"rotations":{rotations:?}}}"#
    )
}
