use crate::{
    editor::{edit, Edit, Inventory, Scope},
    fields::json,
    read, Result,
};
use std::{fmt::Write, path::Path};

const HELP: &str = "groove model show [--json] FILE
groove model edit FILE [--section NAME | --reaction EQUATION] --set NAME=VALUE ...
                        [--states SITE=U,P] [--nerdss-1.4] (--out FILE | --in-place)
groove model check FILE [CHECK OPTIONS]

A section or reaction applies to following --set arguments. --unique clears it.
Use a sibling file for --out so the deck can resolve its molecule templates.
For a sphere specify both --set isSphere=true and --set sphereR=30.
Example
  groove model edit parms.inp --set nItr=100 --out longer.inp";

fn inventory(path: &Path) -> Result<String> {
    let data = Inventory::read(path)?;
    let kind = if data.molecule { "mol" } else { "inp" };
    let reactions = data
        .reactions
        .iter()
        .map(|s| json(s))
        .collect::<Vec<_>>()
        .join(",");
    let mut out = format!(r#"{{"kind":"{kind}","reactions":[{reactions}],"fields":["#);
    for (index, field) in data.fields.iter().enumerate() {
        if index != 0 {
            out.push(',');
        }
        let reaction = field
            .reaction
            .as_deref()
            .map(json)
            .unwrap_or_else(|| "null".into());
        write!(
            out,
            r#"{{"line":{},"section":{},"reaction":{reaction},"name":{},"value":{}}}"#,
            field.line,
            json(&field.section),
            json(&field.name),
            json(&field.value)
        )
        .unwrap();
    }
    out.push_str("]}");
    Ok(out)
}

pub(super) fn run(args: &[String]) -> Result<()> {
    if args.is_empty() || args.iter().any(|s| s == "-h" || s == "--help") {
        println!("{HELP}");
        return Ok(());
    }
    let (mode, opts) = args.split_first().unwrap();
    match (mode.as_str(), opts) {
        ("show", [file]) => print!("{}", read(Path::new(file))?),
        ("show", [flag, file]) if flag == "--json" => println!("{}", inventory(Path::new(file))?),
        ("edit", [file, rest @ ..]) => modify(Path::new(file), rest)?,
        ("check", _) => return super::run(args.to_vec()),
        _ => return Err(HELP.into()),
    }
    Ok(())
}

fn modify(file: &Path, args: &[String]) -> Result<()> {
    let mut scope = Scope::Unique;
    let mut edits = Vec::new();
    let mut out = None;
    let mut replace = false;
    let mut optimized = false;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut take = || {
            args.next()
                .ok_or_else(|| format!("missing value for {arg}"))
        };
        match arg.as_str() {
            "--set" => {
                let (name, value) = take()?.split_once('=').ok_or("expected --set NAME=VALUE")?;
                edits.push(Edit::Set {
                    scope: scope.clone(),
                    name: name.into(),
                    value: value.into(),
                });
            }
            "--states" => {
                let (site, values) = take()?
                    .split_once('=')
                    .ok_or("expected --states SITE=U,P")?;
                edits.push(Edit::AddStates {
                    site: site.into(),
                    labels: values.split(',').map(str::to_owned).collect(),
                });
            }
            "--section" => scope = Scope::Section(take()?.to_owned()),
            "--reaction" => scope = Scope::Reaction(take()?.to_owned()),
            "--unique" => scope = Scope::Unique,
            "--out" if out.is_none() => out = Some(Path::new(take()?)),
            "--in-place" if !replace => replace = true,
            "--nerdss-1.4" => optimized = true,
            _ => return Err(format!("unexpected or repeated option {arg}\n{HELP}")),
        }
    }
    if replace == out.is_some() {
        return Err("choose exactly one of --out FILE or --in-place".into());
    }
    edit(file, out, &edits, optimized)
}
