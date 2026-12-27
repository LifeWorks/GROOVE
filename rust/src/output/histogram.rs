//! A complex is keyed by template order, then by state identities, never
//! by the orientation of a bond or the order in which owners were visited.
use crate::Model;
use std::{
    collections::BTreeMap,
    io::{self, Write},
};

type Identity<'m> = (usize, Vec<&'m str>);
type Composition<'m> = BTreeMap<Identity<'m>, usize>;

#[derive(Default)]
pub(crate) struct Histogram<'m>(BTreeMap<Composition<'m>, usize>);

impl<'m> Histogram<'m> {
    pub(crate) fn add<'s>(
        &mut self,
        model: &'m Model,
        members: impl IntoIterator<Item = (usize, &'s [usize])>,
        anchors: usize,
    ) {
        let mut group = Composition::new();
        if anchors > 0 {
            group.insert((0, Vec::new()), anchors);
        }
        for (kind, states) in members {
            let template = &model.templates[kind];
            let mut labels = Vec::new();
            if model.histogram_mol_states && !template.implicit {
                for (i, site) in template.sites.iter().enumerate() {
                    if site.states.len() > 1 {
                        labels.push(site.states[states[i]].as_str());
                    }
                }
            }
            *group.entry((kind, labels)).or_default() += 1;
        }
        *self.0.entry(group).or_default() += 1;
    }

    pub(crate) fn write(self, model: &Model, out: &mut impl Write) -> io::Result<()> {
        for (composition, n) in self.0 {
            write!(out, "{n}\t")?;
            for ((kind, states), count) in composition {
                let template = &model.templates[kind];
                write!(out, "{}", template.name)?;
                if !states.is_empty() {
                    write!(out, "(")?;
                    let sites = template.sites.iter().filter(|s| s.states.len() > 1);
                    for (i, (site, state)) in sites.zip(states).enumerate() {
                        if i > 0 {
                            write!(out, ",")?;
                        }
                        write!(out, "{}~{state}", site.name)?;
                    }
                    write!(out, ")")?;
                }
                write!(out, ": {count}. ")?;
            }
            writeln!(out)?;
        }
        Ok(())
    }
}
