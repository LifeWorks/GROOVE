//! Typed tables for interactive use. File parsing and arithmetic are shared
//! with the streaming commands. The histogram stays sparse for all queries.
use super::{
    add, add_row, count_fields, inputs, read_entries, sizes, Clock, Composition, Result, TIME,
};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct CountTable {
    pub fields: Vec<String>,
    pub times: Vec<f64>,
    /// Preserve integer time tokens for table consumers that infer column types.
    /// None as soon as any timestamp has a decimal point or exponent.
    pub integer_times: Option<Vec<u64>>,
    pub columns: Vec<Vec<u64>>,
}

pub fn copy_numbers(path: &str) -> Result<CountTable> {
    let mut files = inputs(&[path.to_owned()])?;
    let f = &mut files[0];
    let Some(header) = f.next()? else {
        return Ok(CountTable::default());
    };
    let fields = count_fields(&header)?;
    let mut counts = CountTable {
        fields: fields[1..].iter().map(|s| s.to_string()).collect(),
        columns: vec![Vec::new(); fields.len() - 1],
        integer_times: Some(Vec::new()),
        ..Default::default()
    };
    let mut clock = Clock::default();
    let mut totals = vec![0; counts.fields.len()];
    while let Some(line) = f.next()? {
        let stamp = line.split(',').next().unwrap();
        clock.advance(stamp).map_err(|e| f.error(&e.to_string()))?;
        totals.fill(0);
        add_row(f, &line, stamp, &mut totals)?;
        counts.times.push(stamp.parse()?);
        if let Some(integers) = &mut counts.integer_times {
            match stamp.parse() {
                Ok(time) => integers.push(time),
                Err(_) => counts.integer_times = None,
            }
        }
        for (dst, &count) in counts.columns.iter_mut().zip(&totals) {
            dst.push(count);
        }
    }
    Ok(counts)
}

#[derive(Default)]
pub struct Histogram {
    times: Vec<f64>,
    types: Vec<Composition>,
    rows: Vec<Vec<(usize, u64)>>,
}

impl Histogram {
    pub fn read(path: &str) -> Result<Self> {
        let mut files = inputs(&[path.to_owned()])?;
        let f = &mut files[0];
        let mut hist = Self::default();
        let mut clock = Clock::default();
        let mut pending = f.next()?;
        let mut keys = BTreeMap::new();
        while let Some(header) = pending.take() {
            let stamp = header
                .strip_prefix(TIME)
                .ok_or_else(|| f.error("missing histogram time"))?;
            clock.advance(stamp).map_err(|e| f.error(&e.to_string()))?;
            let mut row = BTreeMap::new();
            read_entries(f, &mut pending, |key, n| {
                let index = *keys.entry(key).or_insert_with_key(|key| {
                    hist.types.push(key.clone());
                    hist.types.len() - 1
                });
                add(row.entry(index).or_default(), n)
            })?;
            hist.times.push(stamp.parse()?);
            hist.rows
                .push(row.into_iter().filter(|&(_, n)| n > 0).collect());
        }
        Ok(hist)
    }
    pub fn times(&self) -> &[f64] {
        &self.times
    }
    /// Composition order is the order of first appearance in the file.
    pub fn compositions(&self) -> &[Composition] {
        &self.types
    }
    pub fn entries(&self) -> impl Iterator<Item = (usize, usize, u64)> + '_ {
        self.rows
            .iter()
            .enumerate()
            .flat_map(|(t, row)| row.iter().map(move |&(col, n)| (t, col, n)))
    }
    pub fn series(&self, queries: &[Composition]) -> Vec<Vec<u64>> {
        let mut columns = BTreeMap::new();
        for (i, key) in queries.iter().enumerate() {
            columns.entry(key).or_insert_with(Vec::new).push(i);
        }
        let mut out = vec![vec![0; self.times.len()]; queries.len()];
        let selected: Vec<_> = self.types.iter().map(|key| columns.get(key)).collect();
        for (t, col, n) in self.entries() {
            if let Some(indices) = selected[col] {
                for &i in indices {
                    out[i][t] = n;
                }
            }
        }
        out
    }
    pub fn sizes(
        &self,
        include: &[String],
        exclude: &[String],
        count: Option<&[String]>,
    ) -> Result<(Vec<u64>, Vec<f64>)> {
        let filter = sizes::Sizes::filter(include, exclude, count);
        let sizes = self
            .types
            .iter()
            .map(|key| filter.size(key))
            .collect::<Result<Vec<_>>>()?;
        let matches = sizes.iter().any(Option::is_some);
        let mut largest = Vec::with_capacity(self.times.len());
        let mut mean = Vec::with_capacity(self.times.len());
        for row in &self.rows {
            let mut value = sizes::Moment::default();
            for &(index, n) in row {
                if let Some(size) = sizes[index] {
                    value.push(size, n);
                }
            }
            largest.push(value.largest);
            mean.push(if matches { value.mean() } else { 0. });
        }
        Ok((largest, mean))
    }
}
