//! Merge rigid records one sample at a time. Endpoint identity includes
//! a site number. Several simultaneous links can share one molecule.
use super::population::{Edits, Live, SUFFIX};
use super::{inputs, Result, Write};
use crate::analysis::Input;
use std::collections::{BTreeMap, BTreeSet};

pub(super) const HEADER: &str = "step\tid\tkind\tx\ty\tz\tcomplex\tsites";
const EVENTS:&str="step\tparticles\tcomplexes\tbonds\tregions\tassociations\tcross\treleases\tmigrated\tmigrated_linked\treplays";
type End = (u64, usize);
type Links = BTreeMap<End, End>;

struct Pose {
    rank: usize,
    kind: usize,
    root: u64,
    sites: Vec<Option<End>>,
    row: String,
}

fn vector(values: &[&str]) -> Result<()> {
    for s in values {
        if !s.parse::<f64>()?.is_finite() {
            return Err("invalid pose coordinate".into());
        }
    }
    Ok(())
}

fn parse(rank: usize, row: String) -> Result<(u64, Pose)> {
    let fields: Vec<_> = row.split('\t').collect();
    let [_, id, kind, x, y, z, root, sites] = fields[..] else {
        return Err("invalid rigid particle record".into());
    };
    vector(&[x, y, z])?;
    let mut partners = vec![];
    for site in sites.split('|') {
        let values: Vec<_> = site.split(',').collect();
        let [dx, dy, dz, state, partner, index] = values[..] else {
            return Err("invalid rigid site record".into());
        };
        vector(&[dx, dy, dz])?;
        state.parse::<usize>()?;
        partners.push(if (partner, index) == ("-", "-") {
            None
        } else {
            Some((partner.parse()?, index.parse()?))
        });
    }
    Ok((
        id.parse()?,
        Pose {
            rank,
            kind: kind.parse()?,
            root: root.parse()?,
            sites: partners,
            row,
        },
    ))
}

struct Sample {
    particles: u64,
    complexes: u64,
    bonds: u64,
    formed: u64,
    broken: u64,
}

#[derive(Clone, Copy, PartialEq)]
enum Schema {
    Fixed,
    Single,
    Mixed,
    Separate,
    Sinks,
    Sources,
}

impl Schema {
    fn read(header: &str) -> Result<Self> {
        if header == EVENTS {
            return Ok(Self::Fixed);
        }
        match header
            .strip_prefix(EVENTS)
            .and_then(|tail| tail.strip_suffix(SUFFIX))
        {
            Some("\tsites") => Ok(Self::Single),
            Some("\tedit_kind\tsites") => Ok(Self::Mixed),
            Some("\tsource_kind\tsource_sites\tsink_kind\tsink_sites") => Ok(Self::Separate),
            Some("\tsource_kind\tsource_sites\tsinks") => Ok(Self::Sinks),
            Some("\tsources\tsinks\tbirth_counts") => Ok(Self::Sources),
            _ => Err("wrong rigid events header".into()),
        }
    }
}

#[derive(PartialEq)]
struct EditKinds {
    sources: Vec<(usize, usize)>,
    // Compare declaration order across rank files as well as the site count.
    sinks: BTreeMap<usize, (usize, usize)>,
}

fn templates(list: &str) -> Result<Vec<(usize, usize)>> {
    let mut seen = BTreeSet::new();
    let mut kinds = vec![];
    if list != "-" {
        for field in list.split(',') {
            let (kind, width) = field
                .split_once(':')
                .ok_or("expected rigid type and site count")?;
            let kind = kind.parse()?;
            let width = width.parse()?;
            if width == 0 || !seen.insert(kind) {
                return Err("repeated rigid template or missing sites".into());
            }
            kinds.push((kind, width));
        }
    }
    Ok(kinds)
}

impl EditKinds {
    fn read<'a>(
        row: &'a str,
        schema: Schema,
        births: &mut Option<Vec<usize>>,
    ) -> Result<(&'a str, Self)> {
        let fields = match schema {
            Schema::Fixed => return Err("unexpected rigid edits".into()),
            Schema::Single => 1,
            Schema::Mixed => 2,
            Schema::Separate => 4,
            Schema::Sources | Schema::Sinks => 3,
        };
        let mut items = row.rsplitn(fields + 1, '\t');
        let mut field = || items.next().ok_or("missing rigid edit field");
        let (sources, sinks) = match schema {
            Schema::Sources => {
                let counts = field()?
                    .split(',')
                    .map(str::parse::<usize>)
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                let sinks = templates(field()?)?;
                let sources = templates(field()?)?;
                if sources.len() < 2
                    || counts.len() != sources.len()
                    || births.as_ref().is_some_and(|old| old != &counts)
                {
                    return Err("inconsistent rigid birth counts".into());
                }
                *births = Some(counts);
                (sources, sinks)
            }
            Schema::Sinks => {
                let sinks = templates(field()?)?;
                if sinks.len() < 2 {
                    return Err("expected multiple rigid sinks".into());
                }
                let width = field()?;
                let kind = field()?;
                let sources = if (kind, width) == ("-", "-") {
                    vec![]
                } else {
                    vec![(kind.parse()?, width.parse()?)]
                };
                (sources, sinks)
            }
            _ => {
                let sites = field()?.parse()?;
                let kind = if schema == Schema::Single {
                    0
                } else {
                    field()?.parse()?
                };
                if sites == 0 {
                    return Err("missing rigid edit sites".into());
                }
                let sink = (kind, sites);
                let source = if schema == Schema::Separate {
                    let width = field()?.parse()?;
                    let source = field()?.parse()?;
                    if source == kind {
                        return Err("expected distinct rigid source and sink".into());
                    }
                    (source, width)
                } else {
                    sink
                };
                (vec![source], vec![sink])
            }
        };
        let sinks = sinks
            .into_iter()
            .enumerate()
            .map(|(pos, (kind, width))| (kind, (pos, width)))
            .collect::<BTreeMap<_, _>>();
        if sources
            .iter()
            .any(|&(kind, width)| width == 0 || sinks.get(&kind).is_some_and(|&(_, n)| n != width))
        {
            return Err("inconsistent source width".into());
        }
        Ok((field()?, Self { sources, sinks }))
    }
}

// A record belongs to the rank committing the region. Movement can
// put the resulting particle on any rank before the next sampled pose.
#[derive(Default)]
struct Passages {
    description: Option<String>,
    directions: BTreeMap<usize, (usize, usize, bool)>,
    changes: BTreeMap<u64, (usize, usize)>,
}

impl Passages {
    fn read<'a>(&mut self, row: &'a str) -> Result<&'a str> {
        let mut fields = row.rsplitn(3, '\t');
        let moves = fields.next().ok_or("missing rigid transfers")?;
        let pairs = fields.next().ok_or("missing compartment passages")?;
        let counts = fields.next().ok_or("missing compartment counters")?;
        if let Some(known) = &self.description {
            if known != pairs {
                return Err("inconsistent compartment passages".into());
            }
        } else {
            for text in pairs.split(',') {
                let fields = text
                    .split(':')
                    .map(str::parse::<usize>)
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                let (a, b, left, right, enter, exit) = match fields[..] {
                    [a, b, n, enter, exit] => (a, b, n, n, enter, exit),
                    [a, b, n, m, enter, exit] => (a, b, n, m, enter, exit),
                    _ => return Err("invalid compartment passage".into()),
                };
                if left == 0
                    || right == 0
                    || enter > 1
                    || exit > 1
                    || self.directions.insert(a, (b, left, enter == 1)).is_some()
                    || self.directions.insert(b, (a, right, exit == 1)).is_some()
                {
                    return Err("ambiguous compartment passage".into());
                }
            }
            self.description = Some(pairs.into());
        }
        if moves != "-" {
            for text in moves.split(',') {
                let mut parts = text.split(':');
                let mut next = || parts.next().ok_or("incomplete rigid transfer");
                let (id, from, to) = (next()?.parse()?, next()?.parse()?, next()?.parse()?);
                if parts.next().is_some() || self.changes.insert(id, (from, to)).is_some() {
                    return Err("duplicate or invalid rigid transfer".into());
                }
            }
        }
        Ok(counts)
    }

    fn apply(
        &mut self,
        first: bool,
        identity: &mut BTreeMap<u64, (usize, usize)>,
        mut log: Option<&mut Changes>,
        frame: &BTreeMap<u64, Pose>,
    ) -> Result<()> {
        if first
            && (!self.changes.is_empty()
                || identity.values().any(|(kind, n)| {
                    self.directions
                        .get(kind)
                        .is_some_and(|(_, width, _)| width != n)
                }))
        {
            return Err("invalid initial compartment population".into());
        }
        for (id, (from, to)) in std::mem::take(&mut self.changes) {
            let (kind, width) = identity
                .get_mut(&id)
                .ok_or("unknown transferred particle")?;
            if *kind != from || self.directions.get(&from) != Some(&(to, *width, true)) {
                return Err("invalid compartment transfer direction or type".into());
            }
            if frame
                .get(&id)
                .is_some_and(|pose| pose.sites.iter().any(Option::is_some))
            {
                return Err("transfer to a bound compartment particle".into());
            }
            if let Some(history) = log.as_deref_mut() {
                if history
                    .links
                    .range((id, 0)..=(id, usize::MAX))
                    .next()
                    .is_some()
                {
                    return Err("transfer of a bound compartment particle".into());
                }
                history.labels.remove(&id);
            }
            *kind = to;
            *width = self.directions[&to].1;
        }
        Ok(())
    }
}

fn read_step(
    files: &mut [Input],
    mut edits: Option<&mut Edits>,
    schema: Schema,
    births: &mut Option<Vec<usize>>,
    target: &mut Option<EditKinds>,
    passages: &mut Option<Passages>,
) -> Result<Option<(u64, Vec<Sample>)>> {
    let mut samples = vec![];
    let mut step = None;
    for file in files.iter_mut() {
        if let Some(row) = file.next()? {
            // Passage information follows any population columns. Read
            // both records before checking the remaining counters.
            let row = match passages {
                Some(wall) => wall.read(&row)?,
                None => row.as_str(),
            };
            let row = if let Some(delta) = edits.as_deref_mut() {
                let (counters, kinds) = EditKinds::read(delta.read(row)?, schema, births)?;
                if target.as_ref().is_some_and(|old| old != &kinds) {
                    return Err("inconsistent editable rigid type or site count".into());
                }
                *target = Some(kinds);
                counters
            } else {
                row
            };
            let v = row
                .split('\t')
                .map(str::parse::<u64>)
                .collect::<std::result::Result<Vec<_>, _>>()?;
            let [t, particles, complexes, bonds, _, formed, cross, broken, moved, linked, _] =
                v[..]
            else {
                return Err("invalid assembly counters".into());
            };
            if step.replace(t).is_some_and(|old| old != t)
                || cross > formed
                || linked > moved
                || complexes > particles
            {
                return Err("inconsistent assembly counters".into());
            }
            samples.push(Sample {
                particles,
                complexes,
                bonds,
                formed,
                broken,
            });
        }
    }
    if !samples.is_empty() && samples.len() != files.len() {
        return Err("missing rigid rank step".into());
    }
    Ok(step.map(|t| (t, samples)))
}

fn check_frame(frame: &BTreeMap<u64, Pose>, counts: &[Sample]) -> Result<Links> {
    let mut totals = vec![[0u64; 3]; counts.len()];
    let mut visited = BTreeSet::new();
    let mut links = Links::new();
    for (&id, p) in frame {
        totals[p.rank][0] += 1;
        if visited.contains(&id) {
            continue;
        }
        totals[p.rank][1] += 1;
        let mut pending = vec![id];
        while let Some(x) = pending.pop() {
            if !visited.insert(x) {
                continue;
            }
            let q = &frame[&x];
            if q.root != id || q.rank != p.rank {
                return Err("incorrect rigid component root or owner".into());
            }
            for (i, end) in q.sites.iter().enumerate() {
                if let Some(&(y, j)) = end.as_ref() {
                    if y == x
                        || frame
                            .get(&y)
                            .and_then(|r| r.sites.get(j))
                            .copied()
                            .flatten()
                            != Some((x, i))
                    {
                        return Err("nonreciprocal rigid bond".into());
                    }
                    pending.push(y);
                    links.insert((x, i), (y, j));
                    totals[p.rank][2] += u64::from(x < y);
                }
            }
        }
    }
    for (local, summary) in totals.iter().zip(counts) {
        if *local != [summary.particles, summary.complexes, summary.bonds] {
            return Err("assembly count disagrees with trajectory".into());
        }
    }
    Ok(links)
}

#[derive(Default)]
struct Changes {
    links: Links,
    labels: BTreeMap<u64, String>,
    files: Vec<Input>,
}

impl Changes {
    fn step(
        &mut self,
        t: u64,
        counts: &[Sample],
        identity: &BTreeMap<u64, (usize, usize)>,
        out: &mut dyn Write,
    ) -> Result<()> {
        let mut ordered = BTreeMap::new();
        for (file, c) in self.files.iter_mut().zip(counts) {
            let mut broken = 0;
            for _ in 0..c.formed + c.broken {
                let line = file.next()?.ok_or("missing rigid bond change")?;
                let f: Vec<_> = line.split(',').collect();
                let [when, action, na, a, sa, nb, b, sb] = f[..] else {
                    return Err("invalid rigid change".into());
                };
                let a: End = (a.parse()?, sa.parse()?);
                let b: End = (b.parse()?, sb.parse()?);
                if when != format!("ITR:{t}") || a.0 == b.0 || !matches!(action, "BOND" | "BREAK") {
                    return Err("invalid rigid action or step".into());
                }
                for ((id, site), name) in [(a, na), (b, nb)] {
                    if name.is_empty()
                        || identity.get(&id).is_none_or(|&(_, n)| site >= n)
                        || self.labels.entry(id).or_insert_with(|| name.to_owned()) != name
                    {
                        return Err("invalid rigid endpoint identity".into());
                    }
                }
                broken += u64::from(action == "BREAK");
                if ordered
                    .insert((action == "BOND", a.min(b), a.max(b)), line)
                    .is_some()
                {
                    return Err("duplicate rigid action".into());
                }
            }
            if broken != c.broken {
                return Err("incorrect release total".into());
            }
        }
        for ((bond, a, b), line) in ordered {
            for (x, y) in [(a, b), (b, a)] {
                if if bond {
                    self.links.insert(x, y).is_some()
                } else {
                    self.links.remove(&x) != Some(y)
                } {
                    return Err("rigid action contradicts current partners".into());
                }
            }
            writeln!(out, "{line}")?;
        }
        Ok(())
    }
}

pub(super) fn run(
    mode: &str,
    folder: &str,
    mut poses: Vec<Input>,
    mut events: Vec<Input>,
    out: &mut dyn Write,
) -> Result<()> {
    let mut common = None;
    for file in &mut events {
        let line = file.next()?.ok_or("missing rigid events header")?;
        let base = line.strip_suffix("\tpassages\ttransfers");
        let schema = (Schema::read(base.unwrap_or(&line))?, base.is_some());
        if common.replace(schema).is_some_and(|old| old != schema) {
            return Err("wrong rigid events header".into());
        }
    }
    let (schema, wall) = common.ok_or("missing rigid events")?;
    let mut live = (schema != Schema::Fixed).then(Live::default);
    let mut passages = wall.then(Passages::default);
    let mut target = None;
    let mut pending = poses
        .iter_mut()
        .map(Input::next)
        .collect::<Result<Vec<_>>>()?;
    let mut changes = if mode == "changes" {
        let paths = (0..poses.len())
            .map(|r| format!("{folder}/DATA/assoc_dissoc_time_{r}.dat"))
            .collect::<Vec<_>>();
        Some(Changes {
            files: inputs(&paths)?,
            ..Default::default()
        })
    } else {
        writeln!(out, "{HEADER}")?;
        None
    };
    let mut previous = None;
    let mut latest = None;
    let mut identity = BTreeMap::new();
    let mut bonds = 0u64;
    loop {
        let mut edits = live.as_ref().map(|_| Edits::default());
        let mut births = None;
        let Some((t, counts)) = read_step(
            &mut events,
            edits.as_mut(),
            schema,
            &mut births,
            &mut target,
            &mut passages,
        )?
        else {
            break;
        };
        if previous.is_some_and(|last| Some(last) != t.checked_sub(1)) {
            return Err("incomplete rigid event sequence".into());
        }
        let mut frame = BTreeMap::new();
        for (rank, file) in poses.iter_mut().enumerate() {
            while let Some(row) = &pending[rank] {
                let at = row.split('\t').next().unwrap().parse::<u64>()?;
                if at > t {
                    break;
                }
                let (id, p) = parse(rank, pending[rank].take().unwrap())?;
                if at < t || frame.insert(id, p).is_some() {
                    return Err("duplicate or out-of-order rigid particle".into());
                }
                pending[rank] = file.next()?;
            }
        }
        let population = counts.iter().map(|r| r.particles).sum::<u64>();
        let current = counts.iter().map(|r| r.bonds).sum::<u64>();
        let formed = counts.iter().map(|r| r.formed).sum::<u64>();
        let broken = counts.iter().map(|r| r.broken).sum::<u64>();
        let sampled = !frame.is_empty() || population == 0;
        if previous.is_none() {
            if !sampled || formed != 0 || broken != 0 {
                return Err("missing rigid starting frame".into());
            }
            if live.is_none() && !frame.keys().copied().eq(0..population) {
                return Err("nonconsecutive rigid IDs".into());
            }
            if schema != Schema::Single {
                identity = frame
                    .iter()
                    .map(|(&id, r)| (id, (r.kind, r.sites.len())))
                    .collect();
            }
        } else if bonds + formed != current + broken {
            return Err("inconsistent rigid bond accounting".into());
        }
        if let (Some(current), Some(delta)) = (&mut live, edits) {
            let expected = counts
                .iter()
                .map(|r| r.particles as usize)
                .collect::<Vec<_>>();
            current.apply(&frame, &expected, delta)?;
            let EditKinds { sources, sinks } =
                target.as_ref().ok_or("missing editable rigid template")?;
            // Across sparse samples only sink IDs may disappear and only
            // source IDs may appear. The two widths need not agree.
            if identity.iter().any(|(id, &entry)| {
                if let Some(&(_, width)) = sinks.get(&entry.0) {
                    entry.1 != width
                } else {
                    !current.ids.contains(id)
                        || sources.iter().any(|&s| entry.0 == s.0 && entry != s)
                }
            }) {
                return Err("fixed rigid partner removed or inconsistent site count".into());
            }
            identity.retain(|id, _| current.ids.contains(id));
            // New IDs form a contiguous interval ordered first by source
            // and then by ID. Retain types even between trajectory samples.
            let mut created = sources
                .iter()
                .copied()
                .zip(births.iter().flatten())
                .flat_map(|(source, &n)| std::iter::repeat_n(source, n));
            for &id in &current.ids {
                if let std::collections::btree_map::Entry::Vacant(slot) = identity.entry(id) {
                    let source = if births.is_some() {
                        created.next()
                    } else {
                        sources.first().copied()
                    };
                    slot.insert(source.ok_or("unexpected rigid creation without a source")?);
                }
            }
            if created.next().is_some() {
                return Err("rigid source counts exceed new IDs".into());
            }
            if let Some(log) = &mut changes {
                if log.links.keys().any(|(id, _)| !current.ids.contains(id)) {
                    return Err("removed a bound rigid member".into());
                }
                log.labels.retain(|id, _| current.ids.contains(id));
            }
        }
        if let Some(wall) = &mut passages {
            wall.apply(previous.is_none(), &mut identity, changes.as_mut(), &frame)?;
        }
        if population != identity.len() as u64 {
            return Err("unexpected rigid population change".into());
        }
        if let Some(log) = &mut changes {
            log.step(t, &counts, &identity, out)?;
        }
        if sampled {
            if !frame
                .iter()
                .map(|(&id, r)| (id, (r.kind, r.sites.len())))
                .eq(identity.iter().map(|(&id, &value)| (id, value)))
            {
                return Err("rigid particle identity changed".into());
            }
            let observed = check_frame(&frame, &counts)?;
            if let Some(log) = &mut changes {
                if previous.is_none() {
                    log.links = observed;
                } else if log.links != observed {
                    return Err("rigid changes disagree with frame".into());
                }
            } else {
                for p in frame.values() {
                    writeln!(out, "{}", p.row)?;
                }
            }
            latest = Some(t);
        }
        previous = Some(t);
        bonds = current;
    }
    if previous.is_none() || latest != previous || pending.iter().any(Option::is_some) {
        return Err("incomplete rigid output".into());
    }
    if let Some(log) = changes {
        for mut file in log.files {
            if file.next()?.is_some() {
                return Err("unexpected final rigid change".into());
            }
        }
    }
    Ok(())
}
