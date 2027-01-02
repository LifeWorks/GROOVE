//! Review choices belong to the reader. They never become design fields.
use super::{integer, object, string, Plan, Result, Selection, J};
use std::{collections::HashSet, path::Path};

impl Plan {
    /// Solver headings in file order. A frozen plan alone supplies no observations.
    pub fn headings(&self) -> &[String] {
        self.groups[self.baseline].model.count_columns()
    }

    /// The one prespecified metric stays planned even if requested last or omitted.
    pub fn role(&self, name: &str) -> &'static str {
        role(self.column(), name)
    }

    /// Validate an explicit selection against this plan, preserving request order.
    pub fn check_columns(&self, names: &[String]) -> Result<()> {
        check_names(self.headings(), names)
    }

    pub(super) fn describe_column(&self, name: &str) -> J {
        object([("column", string(name)), ("role", string(self.role(name)))])
    }

    /// When a study is present, check the actual writer receipts and grid first.
    pub fn columns_json(&self, path: &Path) -> Result<String> {
        let headings = self.headings();
        self.check_columns(headings)?;
        let (kind, verified, complete) = if path.is_file() {
            ("plan", 0, false)
        } else {
            if !path.join("experiment.id").is_file() {
                return Err("Open the original study directory to verify count columns. A review contains only exported data.".into());
            }
            let report = self.compare(path, &Selection::All, true)?;
            let count = report.groups.iter().map(|g| g.completed).sum();
            ("study", count, report.complete)
        };
        Ok(object([
            ("format", string("groove-experiment-columns/1")),
            ("id", string(self.id())),
            ("primary", string(self.column())),
            ("source", string(kind)),
            ("table", string("DATA/copy_numbers_time.dat")),
            ("verified_tasks", integer(verified)),
            ("complete", J::Bool(complete)),
            (
                "columns",
                J::Array(headings.iter().map(|n| self.describe_column(n)).collect()),
            ),
        ])
        .to_string())
    }
}

pub(super) fn role(primary: &str, name: &str) -> &'static str {
    if name == primary {
        "planned"
    } else {
        "post_hoc"
    }
}

fn check_names(headings: &[String], names: &[String]) -> Result<()> {
    if names.is_empty() {
        return Err("choose at least one count column".into());
    }
    let mut available = HashSet::new();
    for name in headings {
        if name.trim().is_empty() || name == "Time (s)" || !available.insert(name) {
            return Err(format!(
                "empty or ambiguous count heading {name:?}. Check the original model and table"
            ));
        }
    }
    let mut seen = HashSet::new();
    for name in names {
        if name.trim().is_empty() || name == "Time (s)" || !available.contains(name) {
            return Err(format!(
                "expected an exact count column, got {name:?}. Choose from {}",
                headings.join(", ")
            ));
        }
        if !seen.insert(name) {
            return Err(format!(
                "repeated count column {name:?}. Select each heading once"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headings_are_literal_unique_and_case_sensitive() {
        let fields = ["A(c!1).A(q!1)".to_owned(), "a(C)".to_owned()];
        assert!(check_names(&fields, &[]).is_err());
        assert!(check_names(&fields, &[fields[1].clone(), fields[0].clone()]).is_ok());
        for name in ["", " ", "Time (s)", "A(c)", "a(C) ", "1"] {
            assert!(check_names(&fields, &[name.into()]).is_err());
        }
        let duplicates = ["a(C)".to_owned(), "a(C)".to_owned()];
        assert!(check_names(&duplicates, &duplicates[..1]).is_err());
        assert!(check_names(&fields, &duplicates).is_err());
    }
}
