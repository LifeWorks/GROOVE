//! Thin command adapter. Plans are self-contained after creation.
use crate::{experiment::Plan, read, Result};
use std::{collections::BTreeMap, path::Path};

const HELP: &str = "groove experiment create DESIGN.json --out PLAN.json
groove experiment inspect PLAN_OR_DIR [--check-source DESIGN.json]
groove experiment preview PLAN.json [--out NEW_DIR] [--check-source DESIGN.json]

Create freezes the input, edits and streams. Inspect and preview only read.
Every command returns JSON. Source files are used only at creation or when
you explicitly check the design. Use new paths for plans and results.";

struct Options<'a>(BTreeMap<&'a str, &'a str>);
impl<'a> Options<'a> {
    fn parse(args: &'a [String]) -> Result<Self> {
        let mut options = BTreeMap::new();
        let mut it = args.iter();
        while let Some(flag) = it.next() {
            let value = it
                .next()
                .filter(|v| !v.is_empty() && !v.starts_with("--"))
                .ok_or_else(|| format!("expected a value after {flag}"))?;
            if !flag.starts_with("--") || options.insert(flag.as_str(), value.as_str()).is_some() {
                return Err(format!("unknown or repeated argument {flag}"));
            }
        }
        Ok(Self(options))
    }
    fn take(&mut self, name: &str) -> Option<&'a str> {
        self.0.remove(name)
    }
    fn required(&mut self, name: &str) -> Result<&'a str> {
        self.take(name).ok_or_else(|| format!("missing {name}"))
    }
    fn end(self) -> Result<()> {
        if let Some(flag) = self.0.keys().next() {
            return Err(format!("unexpected option {flag}"));
        }
        Ok(())
    }
}
pub(super) fn run(args: &[String]) -> Result<()> {
    if args.is_empty() || args.iter().any(|x| matches!(x.as_str(), "-h" | "--help")) {
        println!("{HELP}");
        return Ok(());
    }
    let [action, root, rest @ ..] = args else {
        return Err(HELP.into());
    };
    let path = Path::new(root);
    let mut opt = Options::parse(rest)?;
    let out = match action.as_str() {
        "create" => {
            let dest = opt.required("--out")?;
            opt.end()?;
            let plan = Plan::from_design(&read(path)?, path.parent().unwrap_or(Path::new(".")))?;
            plan.save(Path::new(dest))?;
            plan.preview(None)?
        }
        "inspect" | "preview" => {
            let plan = Plan::open(path)?;
            if let Some(source) = opt.take("--check-source") {
                plan.verify_design(Path::new(source))?
            }
            let dest = if action == "preview" {
                opt.take("--out").map(Path::new)
            } else {
                None
            };
            opt.end()?;
            if action == "preview" {
                plan.preview(dest)?
            } else {
                plan.json()
            }
        }
        _ => return Err(format!("unknown experiment command {action}\n{HELP}")),
    };
    println!("{out}");
    Ok(())
}
