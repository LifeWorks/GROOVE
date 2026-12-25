use super::common::Temp;
use std::{fs, path::Path};

pub(super) fn line_edit_case(dir: &str, name: &str, source: &str, files: &[&str]) -> Temp {
    let tmp = Temp::new();
    let folder = Path::new(source).parent().unwrap();
    for file in files {
        fs::copy(folder.join(file), tmp.0.join(file)).unwrap();
    }
    let text = fs::read_to_string(Path::new(dir).join(format!("{name}.case"))).unwrap();
    let (changes, tail) = text.split_once("---\n").unwrap();
    let (coords, obs) = tail.split_once("---\n").unwrap();
    let input = fs::read_to_string(source).unwrap();
    let mut lines: Vec<_> = input.lines().collect();
    for line in changes.lines() {
        let (i, row) = line.split_once(' ').unwrap();
        if let Some(index) = i.strip_prefix('+') {
            lines.insert(index.parse::<usize>().unwrap(), row);
        } else {
            lines[i.parse::<usize>().unwrap()] = row;
        }
    }
    fs::write(tmp.input(), lines.join("\n") + "\n").unwrap();
    fs::write(tmp.0.join("coords"), coords).unwrap();
    fs::write(tmp.0.join("obs"), obs).unwrap();
    tmp
}
