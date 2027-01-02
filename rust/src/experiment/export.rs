//! Portable observations, statistics and a common-scale small-multiples figure.
use super::{create, integer, object, string, Report, Result, J};
use crate::{
    fields::csv,
    workflow::{escape, tick},
};
use std::{fmt::Write, fs, path::Path};

fn number(v: Option<f64>) -> J {
    v.map_or(J::Null, J::Real)
}
fn value(v: Option<f64>) -> String {
    v.map_or_else(String::new, |x| x.to_string())
}
const CAUTION:&str="Local central differences are exploratory. Random variation and finite spacing limit interpretation. SEM is not a confidence interval.";

impl Report {
    pub fn json(&self) -> String {
        self.record().to_string()
    }

    pub(super) fn record(&self) -> J {
        let groups = self
            .groups
            .iter()
            .map(|g| {
                let points = g
                    .points
                    .iter()
                    .map(|p| {
                        object([
                            ("mean", J::Real(p.mean)),
                            ("sd", number(p.sd)),
                            ("sem", number(p.sem)),
                            ("difference", number(p.difference)),
                            ("percent", number(p.percent)),
                        ])
                    })
                    .collect();
                let measurements = g
                    .observations
                    .iter()
                    .map(|o| {
                        object([
                            ("task", string(&o.id)),
                            ("seed", J::Int(o.seed.into())),
                            (
                                "counts",
                                J::Array(o.counts.iter().map(|&x| J::Int(x.into())).collect()),
                            ),
                            (
                                "sources",
                                J::Array(
                                    o.sources
                                        .iter()
                                        .map(|p| {
                                            string(
                                                p.to_string_lossy()
                                                    .replace(std::path::MAIN_SEPARATOR, "/"),
                                            )
                                        })
                                        .collect(),
                                ),
                            ),
                        ])
                    })
                    .collect();
                object([
                    ("name", string(&g.name)),
                    ("parameters", string(&g.parameters)),
                    ("planned", integer(g.planned)),
                    ("completed", integer(g.completed)),
                    ("n", integer(g.observations.len())),
                    (
                        "excluded",
                        J::Array(
                            g.excluded
                                .iter()
                                .map(|(task, why)| {
                                    object([("task", string(task)), ("reason", string(why))])
                                })
                                .collect(),
                        ),
                    ),
                    ("observations", J::Array(measurements)),
                    ("points", J::Array(points)),
                ])
            })
            .collect();
        object([
            ("format",string("groove-comparison/1")),("id",string(&self.plan_id)),("column",string(&self.column)),
            ("complete",J::Bool(self.complete)),("baseline",string(&self.groups[self.baseline].name)),
            ("rows",J::Array(self.rows.iter().copied().map(integer).collect())),
            ("times_s",J::Array(self.times.iter().map(string).collect())),
            ("groups",J::Array(groups)),("method",string("Independent replicas. Sample SD, SEM = SD / sqrt(n), difference = mean - baseline, percent = 100 * difference / baseline. Undefined estimates are null.")),
            ("local_slope",object([("values",J::Array(self.slopes.iter().map(|&v|J::Real(v)).collect())),
                ("unit",self.slope_unit.as_ref().map_or(J::Null,string)),("unavailable",self.slope_reason.as_ref().map_or(J::Null,string)),("note",string(CAUTION))]))
        ])
    }

    fn observations_csv(&self) -> String {
        let mut text = String::from("condition,task,seed,row,time_s,column,count\n");
        for g in &self.groups {
            for o in &g.observations {
                for (i, count) in o.counts.iter().enumerate() {
                    writeln!(
                        text,
                        "{},{},{},{},{},{},{}",
                        csv(&g.name),
                        csv(&o.id),
                        o.seed,
                        self.rows[i],
                        self.times[i],
                        csv(&self.column),
                        count
                    )
                    .unwrap();
                }
            }
        }
        text
    }

    fn summary_csv(&self) -> String {
        let mut text=String::from("condition,parameters,baseline,row,time_s,column,planned,completed,n,mean,sd,sem,difference,percent\n");
        let baseline = csv(&self.groups[self.baseline].name);
        for g in &self.groups {
            for (i, p) in g.points.iter().enumerate() {
                writeln!(
                    text,
                    "{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                    csv(&g.name),
                    csv(&g.parameters),
                    baseline,
                    self.rows[i],
                    self.times[i],
                    csv(&self.column),
                    g.planned,
                    g.completed,
                    g.observations.len(),
                    p.mean,
                    value(p.sd),
                    value(p.sem),
                    value(p.difference),
                    value(p.percent)
                )
                .unwrap();
            }
        }
        text
    }

    fn slope_csv(&self) -> String {
        let mut text = String::from("row,time_s,column,local_slope,unit,unavailable_reason\n");
        for (i, time) in self.times.iter().enumerate() {
            writeln!(
                text,
                "{},{},{},{},{},{}",
                self.rows[i],
                time,
                csv(&self.column),
                value(self.slopes.get(i).copied()),
                csv(self.slope_unit.as_deref().unwrap_or("")),
                csv(self.slope_reason.as_deref().unwrap_or(""))
            )
            .unwrap();
        }
        text
    }

    /// Export the same in-process report the user reviewed. Write the summary
    /// JSON last so that an interrupted export is not advertised as complete.
    pub fn export(&self, dest: &Path) -> Result<()> {
        if !self.complete {
            return Err("finish all planned replicas before exporting a final comparison".into());
        }
        super::compare::check_destination(&self.root, dest)?;
        let svg = self.svg()?;
        fs::create_dir(dest)
            .map_err(|e| format!("{}: choose a fresh export folder ({e})", dest.display()))?;
        create(&dest.join("plan.json"), &self.plan)?;
        create(&dest.join("status.json"), &self.status)?;
        self.write_column(dest, &svg, &self.json())
    }

    pub(super) fn write_column(&self, dest: &Path, svg: &str, record: &str) -> Result<()> {
        create(&dest.join("comparison.svg"), svg)?;
        create(&dest.join("observations.csv"), &self.observations_csv())?;
        create(&dest.join("summary.csv"), &self.summary_csv())?;
        create(&dest.join("sensitivity.csv"), &self.slope_csv())?;
        create(&dest.join("comparison.json"), record)
    }

    pub(super) fn svg(&self) -> Result<String> {
        let times = self
            .times
            .iter()
            .map(|t| t.parse::<f64>().map_err(|_| "expected seconds".to_string()))
            .collect::<Result<Vec<_>>>()?;
        let start = *times.first().ok_or("no samples")?;
        let end = *times.last().ok_or("no samples")?;
        let x = |v: f64| {
            if end == start {
                540.
            } else {
                100. + 880. * ((v - start) / (end - start))
            }
        };
        let mut low = 0_f64;
        let mut high = 1_f64;
        for p in self.groups.iter().flat_map(|g| &g.points) {
            low = low.min(p.mean - p.sem.unwrap_or_default());
            high = high.max(p.mean + p.sem.unwrap_or_default());
        }
        let y = |v: f64| 216. - 148. * ((v - low) / (high - low));
        let height = 120 + 280 * self.groups.len();
        let mut svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1040 {height}" width="1040" height="{height}" role="img">
<title>{} · independent trajectories</title>
<desc>Shared scales. Each panel shows the arithmetic mean in copies and standard error where defined. Error bars are not confidence intervals.</desc>
<rect width="1040" height="{height}" fill="white"/>
<g fill="#193246" font-family="DejaVu Sans, sans-serif" font-size="14">
<text x="32" y="36" font-size="23" font-weight="bold">{} · copy numbers</text>
<text x="32" y="65">Mean and ±1 SEM where n ≥ 2 · independent trajectories · common axes · no interpolation of missing rows</text>
"##,
            escape(&self.column),
            escape(&self.column)
        );
        for (k, g) in self.groups.iter().enumerate() {
            let offset = 84 + 280 * k;
            let color = [
                "#006e80", "#c14424", "#665bb4", "#955000", "#118450", "#ab407d",
            ][k % 6];
            let role = if k == self.baseline {
                " · baseline"
            } else {
                ""
            };
            let n = g.observations.len();
            let name = escape(&g.name);
            let parameters = escape(&g.parameters);
            writeln!(
                svg,
                r#"<g transform="translate(0 {offset})">
<path stroke="{color}" stroke-width="4" d="M32 16H64"/>
<text x="78" y="21" font-size="17" font-weight="bold">{name}{role} · n = {n}</text>
<text x="78" y="44">{parameters}</text>
<text transform="translate(21 142) rotate(-90)" text-anchor="middle">Copies</text>
<text x="540" y="260" text-anchor="middle">Time (s)</text>"#
            )
            .unwrap();
            for i in 0..=4 {
                let f = i as f64 / 4.;
                let t = start + (end - start) * f;
                let v = low + (high - low) * f;
                let cy = y(v);
                writeln!(svg,r##"<path d="M100 {cy}H980" stroke="#ced9dc"/><text x="90" y="{}" text-anchor="end">{}</text>"##,cy+5.,tick(v)).unwrap();
                if start != end || i == 0 {
                    writeln!(
                        svg,
                        r#"<text x="{}" y="238" text-anchor="middle">{}</text>"#,
                        x(t),
                        tick(t)
                    )
                    .unwrap()
                }
            }
            let mut line = String::new();
            for (i, p) in g.points.iter().enumerate() {
                let cx = x(times[i]);
                let cy = y(p.mean);
                write!(line, "{}{cx:.5} {cy:.5}", if i == 0 { 'M' } else { 'L' }).unwrap();
                if let Some(sem) = p.sem {
                    writeln!(
                        svg,
                        r#"<path stroke="{color}" data-sem="{sem}" d="M{cx} {}V{}"/>"#,
                        y(p.mean - sem),
                        y(p.mean + sem)
                    )
                    .unwrap()
                }
                writeln!(svg,r#"<circle fill="{color}" r="3" cx="{cx}" cy="{cy}" data-row="{}" data-x="{}" data-y="{}"/>"#,self.rows[i],self.times[i],p.mean).unwrap();
            }
            writeln!(
                svg,
                r#"<path d="{line}" stroke-width="2" stroke="{color}" fill="none"/></g>"#
            )
            .unwrap();
        }
        svg.push_str("</g></svg>\n");
        if svg.contains(['\u{fffe}', '\u{ffff}']) {
            return Err("invalid XML label".into());
        }
        Ok(svg)
    }
}
