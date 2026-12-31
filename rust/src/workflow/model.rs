use crate::{
    editor::{edit, Edit, Inventory, Scope},
    fields::json,
    read, ModelProject, Result,
};
use std::{fmt::Write, path::Path};

const HELP: &str = "groove model example --out NEW_DIR
groove model show [--json] FILE
groove model edit FILE [--section NAME | --reaction EQUATION] --set NAME=VALUE ...
                        [--states SITE=U,P] [--nerdss-1.4] (--out FILE | --in-place)
groove model check FILE [CHECK OPTIONS]
groove model pack FILE.inp --out FILE.json [--coordinates FILE] [--nerdss-1.4]
groove model summary FILE.json
groove model edit FILE.json [--file MEMBER] --set NAME=VALUE ... --out NEW.json
groove model unpack FILE.json --out NEW_DIR

Snapshots contain UTF-8 model files, optional initial coordinates and the input
dialect. Keep template paths relative to the input directory. Use fresh outputs.
A snapshot is for a fresh simulation. Continue an existing one with restart.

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
        ("example", [flag, dir]) if flag == "--out" => {
            let model = super::example_project()?;
            model.export(Path::new(dir))?;
            summary(&model);
        }
        ("show", [file]) => print!("{}", read(Path::new(file))?),
        ("show", [flag, file]) if flag == "--json" => println!("{}", inventory(Path::new(file))?),
        ("pack", [file, rest @ ..]) => pack(Path::new(file), rest)?,
        ("summary", [file]) => summary(&ModelProject::open(Path::new(file))?),
        ("unpack", [file, flag, dir]) if flag == "--out" => {
            let model = ModelProject::open(Path::new(file))?;
            model.export(Path::new(dir))?;
            summary(&model);
        }
        ("edit", [file, rest @ ..]) => modify(Path::new(file), rest)?,
        ("check", _) => return super::run(args.to_vec()),
        _ => return Err(HELP.into()),
    }
    Ok(())
}

fn summary(model: &ModelProject) {
    let names = model
        .files()
        .keys()
        .map(|name| json(name))
        .collect::<Vec<_>>()
        .join(",");
    let coords = model.coordinates().map_or_else(|| "null".to_owned(), json);
    let types = model
        .geometry()
        .iter()
        .map(|t| {
            format!(
                r#"{{"name":{},"copies":{},"sites":{}}}"#,
                json(&t.name),
                t.copies,
                t.sites.len()
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    println!(
        concat!(
            r#"{{"input":{},"coordinates":{},"optimized":{},"files":[{}],"#,
            r#""molecules":[{}],"reactions":{},"last_iteration":{},"step_us":{}}}"#
        ),
        json(model.input()),
        coords,
        model.optimized(),
        names,
        types,
        model.reaction_count(),
        model.last_iteration(),
        model.step_us()
    );
}

fn pack(file: &Path, args: &[String]) -> Result<()> {
    let (mut coords, mut out, mut optimized) = (None, None, false);
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .map(Path::new)
                .ok_or_else(|| format!("missing value for {arg}"))
        };
        match arg.as_str() {
            "--coordinates" | "-c" if coords.is_none() => coords = Some(value()?),
            "--out" if out.is_none() => out = Some(value()?),
            "--nerdss-1.4" if !optimized => optimized = true,
            _ => return Err(format!("unexpected or repeated option {arg}\n{HELP}")),
        }
    }
    let target = out.ok_or("choose a new --out FILE.json")?;
    let model = ModelProject::capture(file, coords, optimized)?;
    model.save(target)?;
    summary(&model);
    Ok(())
}

fn modify(file: &Path, args: &[String]) -> Result<()> {
    let mut scope = Scope::Unique;
    let mut edits = Vec::new();
    let mut out = None;
    let mut member = None;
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
            "--file" if member.is_none() => member = Some(take()?.as_str()),
            "--in-place" if !replace => replace = true,
            "--nerdss-1.4" => optimized = true,
            _ => return Err(format!("unexpected or repeated option {arg}\n{HELP}")),
        }
    }
    if replace == out.is_some() {
        return Err("choose exactly one of --out FILE or --in-place".into());
    }
    if file
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("json"))
    {
        if optimized || replace {
            return Err("keep the stored profile and use --out NEW.json".into());
        }
        let model = ModelProject::open(file)?;
        let edited = model.edited(member.unwrap_or(model.input()), &edits)?;
        edited.save(out.ok_or("choose a new --out FILE.json")?)?;
        summary(&edited);
        Ok(())
    } else if member.is_some() {
        Err("--file selects a member of a model snapshot".into())
    } else {
        edit(file, out, &edits, optimized)
    }
}
