use super::{compact, Field, Inventory, Result};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone)]
pub enum Scope {
    Unique,
    Section(String),
    Reaction(String),
}

#[derive(Debug, Clone)]
pub enum Edit {
    Set {
        scope: Scope,
        name: String,
        value: String,
    },
    AddStates {
        site: String,
        labels: Vec<String>,
    },
}

impl Edit {
    pub fn set(name: &str, value: &str) -> Self {
        Self::Set {
            scope: Scope::Unique,
            name: name.to_owned(),
            value: value.to_owned(),
        }
    }
}

impl Scope {
    fn matches(&self, field: &Field) -> bool {
        match self {
            Self::Unique => true,
            Self::Section(section) => field.section.eq_ignore_ascii_case(section),
            Self::Reaction(equation) => field
                .reaction
                .as_ref()
                .is_some_and(|r| compact(equation) == compact(r)),
        }
    }
    fn geometry(&self) -> bool {
        matches!(self, Self::Unique)
            || matches!(self,Self::Section(s) if s.eq_ignore_ascii_case("boundaries"))
    }
}

impl Inventory {
    pub(crate) fn matching(&self, scope: &Scope, name: &str) -> Result<&Field> {
        let mut fields = self
            .fields
            .iter()
            .filter(|f| f.name.eq_ignore_ascii_case(name) && scope.matches(f));
        let field = fields
            .next()
            .ok_or_else(|| format!("unknown field {name} in {scope:?}"))?;
        if fields.next().is_some() {
            return Err(format!(
                "ambiguous field {name}, select a unique section or reaction"
            ));
        }
        Ok(field)
    }

    pub(super) fn changed(&self, text: &str, edits: &[Edit]) -> Result<String> {
        if edits.is_empty() {
            return Err("no edits requested".into());
        }
        let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
        let mut lines = text
            .split_inclusive('\n')
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let mut changed = BTreeSet::new();
        let mut sites = BTreeSet::new();
        let mut geometry = BTreeMap::new();
        let mut states = String::new();
        for edit in edits {
            match edit {
                Edit::Set { scope, name, value } => {
                    let value = value.trim();
                    if value.is_empty() || value.contains(['\r', '\n', '#']) {
                        return Err(format!("invalid single-line value for {name}"));
                    }
                    let key = name.to_ascii_lowercase();
                    if !self.molecule
                        && scope.geometry()
                        && matches!(key.as_str(), "waterbox" | "issphere" | "spherer")
                    {
                        if geometry.insert(key, value).is_some() {
                            return Err(format!("duplicate edit for {name}"));
                        }
                        continue;
                    }
                    let field = self.matching(scope, name)?;
                    if !changed.insert(field.line) {
                        return Err(format!("duplicate edit for {name}"));
                    }
                    field.replace(&mut lines, value);
                }
                Edit::AddStates { site, labels } => {
                    if !self.molecule
                        || !sites.insert(site)
                        || labels.is_empty()
                        || !self.fields.iter().any(|f| {
                            f.section == "sites"
                                && f.name == *site
                                && !site.eq_ignore_ascii_case("COM")
                        })
                    {
                        return Err(format!(
                            "expected an existing site and new states once for {site}"
                        ));
                    }
                    let existing = self.fields.iter().find(|f| {
                        f.name.eq_ignore_ascii_case("state")
                            && f.value.split('~').next().is_some_and(|s| s.trim() == site)
                    });
                    let mut value = existing.map_or_else(|| site.to_owned(), |f| f.value.clone());
                    for label in labels {
                        if label.len() != 1
                            || !label.as_bytes()[0].is_ascii_alphanumeric()
                            || value.split('~').skip(1).any(|s| s.trim() == label)
                        {
                            return Err(format!(
                                "expected a new single-character state for site {site}"
                            ));
                        }
                        value.push('~');
                        value.push_str(label);
                    }
                    if let Some(field) = existing {
                        if !changed.insert(field.line) {
                            return Err(format!("duplicate state edit for {site}"));
                        }
                        field.replace(&mut lines, &value);
                    } else {
                        states.push_str(&format!("state = {value}{newline}"));
                    }
                }
            }
        }
        if !geometry.is_empty() {
            self.geometry(&mut lines, &geometry, newline)?;
        }
        let mut result = lines.concat();
        if !states.is_empty() && !result.ends_with('\n') {
            result.push_str(newline);
        }
        result.push_str(&states);
        Ok(result)
    }

    fn geometry(
        &self,
        lines: &mut [String],
        values: &BTreeMap<String, &str>,
        newline: &str,
    ) -> Result<()> {
        let fields = self
            .fields
            .iter()
            .filter(|f| {
                f.section == "boundaries"
                    && matches!(
                        f.name.to_ascii_lowercase().as_str(),
                        "waterbox" | "issphere" | "spherer"
                    )
            })
            .collect::<Vec<_>>();
        let first = fields.first().ok_or("no boundary geometry to replace")?;
        let has_box = fields
            .iter()
            .any(|f| f.name.eq_ignore_ascii_case("waterbox"));
        let has_sphere = fields
            .iter()
            .any(|f| f.name.eq_ignore_ascii_case("spherer"));
        let water = values.get("waterbox");
        let radius = values.get("spherer");
        let flag = values.get("issphere");
        if water.is_some() && (radius.is_some() || flag.is_some()) {
            return Err("specify WaterBox or a sphere, never both".into());
        }
        if let Some(enabled) = flag {
            if !matches!(enabled.to_ascii_lowercase().as_str(), "true" | "1") {
                return Err("to disable a sphere supply WaterBox".into());
            }
        }
        if radius.is_some_and(|v| !v.parse::<f64>().is_ok_and(|r| r.is_finite() && r > 0.)) {
            return Err("sphereR must be finite and positive".into());
        }
        // An existing sphere may have only sphereR. Do not require a flag to
        // change its radius. A box-to-sphere switch requires both fields.
        let inserted = if let Some(water) = water {
            if has_box && !has_sphere {
                let field = self.matching(&Scope::Section("boundaries".into()), "waterbox")?;
                field.replace(lines, water);
                return Ok(());
            }
            vec![format!("WaterBox = {water}")]
        } else if has_box || !has_sphere {
            let (Some(enabled), Some(r)) = (flag, radius) else {
                return Err("replacing WaterBox requires isSphere=true and sphereR".into());
            };
            vec![format!("isSphere = {enabled}"), format!("sphereR = {r}")]
        } else {
            // Replace values on existing lines before prefixing an implicit sphere.
            for (key, value) in values.iter().rev() {
                if key == "issphere" && !fields.iter().any(|f| f.name.eq_ignore_ascii_case(key)) {
                    let line = &mut lines[first.line - 1];
                    let prefix = &line[..line.len() - line.trim_start().len()];
                    *line = format!("{prefix}isSphere = {value}{newline}{line}");
                } else {
                    self.matching(&Scope::Section("boundaries".into()), key)?
                        .replace(lines, value);
                }
            }
            return Ok(());
        };
        let line = &mut lines[first.line - 1];
        let prefix = &line[..line.len() - line.trim_start().len()];
        let suffix = &line[first.start + first.value.len()..];
        *line = format!(
            "{prefix}{}{suffix}",
            inserted.join(&format!("{newline}{prefix}"))
        );
        for field in fields.into_iter().skip(1) {
            let line = &mut lines[field.line - 1];
            if let Some(pos) = line.find('#') {
                let indent = line.len() - line.trim_start().len();
                line.replace_range(indent..pos, "");
            } else {
                line.clear();
            }
        }
        Ok(())
    }
}

impl Field {
    pub(super) fn replace(&self, lines: &mut [String], value: &str) {
        lines[self.line - 1].replace_range(self.start..self.start + self.value.len(), value);
    }
}
