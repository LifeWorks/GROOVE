//! External XTest driver. Uses only window properties, input events and
//! user-visible files. Does not call any Studio code or access app state.
#[cfg(not(target_os = "linux"))]
fn main() {}
#[cfg(target_os = "linux")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    x::run()
}

#[cfg(target_os = "linux")]
mod x {
    use std::{
        error::Error,
        io::{self, BufRead},
        path::Path,
        process::Command,
        thread::sleep,
        time::{Duration, Instant},
    };
    use x11rb::{
        connection::Connection,
        protocol::{xproto::*, xtest::ConnectionExt as _},
    };
    type Result<T> = std::result::Result<T, Box<dyn Error>>;
    fn wait(ms: u64) {
        sleep(Duration::from_millis(ms));
    }
    fn sym(k: &str) -> u32 {
        match k {
            "ctrl" => 0xffe3,
            "alt" => 0xffe9,
            "shift" => 0xffe1,
            "esc" => 0xff1b,
            "enter" => 0xff0d,
            "tab" => 0xff09,
            "back" => 0xff08,
            "left" => 0xff51,
            "right" => 0xff53,
            "up" => 0xff52,
            "down" => 0xff54,
            "home" => 0xff50,
            "end" => 0xff57,
            "space" => 32,
            s if s.starts_with('f') && s.len() > 1 => 0xffbd + s[1..].parse::<u32>().unwrap(),
            _ => k.chars().next().unwrap() as u32,
        }
    }
    fn title(c: &impl Connection, w: Window, property: Atom) -> Result<String> {
        let r = c
            .get_property(false, w, property, AtomEnum::ANY, 0, 1024)?
            .reply()?;
        Ok(String::from_utf8_lossy(&r.value).into_owned())
    }
    fn capture(w: Window, name: &str) -> Result<()> {
        let file = format!("{name}.png");
        if !Command::new("import")
            .args(["-window", &w.to_string(), &file])
            .status()?
            .success()
        {
            return Err("window capture failed".into());
        }
        Ok(())
    }

    pub fn run() -> Result<()> {
        let (c, screen) = x11rb::connect(None)?;
        let root = c.setup().roots[screen].root;
        let property = c.intern_atom(false, b"_NET_WM_NAME")?.reply()?.atom;
        let epoch = Instant::now();
        let win = 'scan: loop {
            for w in c.query_tree(root)?.reply()?.children {
                let label = title(&c, w, property).unwrap_or_default();
                if label.starts_with("GROOVE Studio")
                    && c.get_window_attributes(w)?.reply()?.map_state == MapState::VIEWABLE
                {
                    println!(
                        "Mapped at {:.3} ms {label}",
                        epoch.elapsed().as_secs_f64() * 1e3
                    );
                    break 'scan w;
                }
            }
            if epoch.elapsed().as_secs() > 15 {
                return Err("No mapped GROOVE Studio window".into());
            }
            wait(10);
        };
        c.set_input_focus(InputFocus::PARENT, win, x11rb::CURRENT_TIME)?
            .check()?;
        let setup = c.setup();
        let map = c
            .get_keyboard_mapping(setup.min_keycode, setup.max_keycode - setup.min_keycode + 1)?
            .reply()?;
        let find = |v: u32| -> Result<(u8, bool)> {
            for (i, syms) in map
                .keysyms
                .chunks(usize::from(map.keysyms_per_keycode))
                .enumerate()
            {
                if let Some(j) = syms.iter().take(2).position(|&s| s == v) {
                    return Ok((setup.min_keycode + i as u8, j == 1));
                }
            }
            Err(format!("Cannot type keysym {v}").into())
        };
        let event = |kind, code, x, y| -> Result<()> {
            c.xtest_fake_input(kind, code, 0, root, x, y, 0)?.check()?;
            Ok(())
        };
        let input = |names: &[u32]| -> Result<()> {
            let mut pressed = vec![];
            for name in names {
                let (code, shift) = find(*name)?;
                if shift {
                    pressed.push(find(sym("shift"))?.0);
                }
                pressed.push(code);
            }
            for k in &pressed {
                event(KEY_PRESS_EVENT, *k, 0, 0)?;
            }
            wait(6);
            for k in pressed.into_iter().rev() {
                event(KEY_RELEASE_EVENT, k, 0, 0)?;
            }
            Ok(())
        };
        let mut begin = Instant::now();
        let mut pace = 110;
        for line in io::stdin().lock().lines() {
            let line = line?;
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (cmd, arg) = line.split_once(' ').unwrap_or((&line, ""));
            println!("{:.3}  {line}", epoch.elapsed().as_secs_f64());
            match cmd {
                "time" => {
                    begin = Instant::now();
                    continue;
                }
                "elapsed" => {
                    println!("SAMPLE\t{arg}\t{:.6}", begin.elapsed().as_secs_f64());
                    continue;
                }
                "wait" => {
                    wait(arg.parse()?);
                    continue;
                }
                "pace" => {
                    pace = arg.parse()?;
                    continue;
                }
                "title" => {
                    println!("TITLE {}", title(&c, win, property)?);
                    continue;
                }
                "expect" | "file" | "contains" | "bytes" | "absent" => {
                    let start = Instant::now();
                    loop {
                        let good = match cmd {
                            "expect" => title(&c, win, property)?.contains(arg),
                            "file" => Path::new(arg).is_file(),
                            "absent" => !Path::new(arg).exists(),
                            "bytes" => std::fs::metadata(arg).is_ok_and(|m| m.len() > 0),
                            _ => {
                                let (name, value) =
                                    arg.split_once(' ').ok_or("expected file name and text")?;
                                std::fs::read_to_string(name).is_ok_and(|s| s.contains(value))
                            }
                        };
                        if good {
                            break;
                        }
                        if start.elapsed().as_secs() > 12 {
                            capture(win, "interrupted")?;
                            return Err(format!(
                                "Timeout on {line}, window {}",
                                title(&c, win, property)?
                            )
                            .into());
                        }
                        wait(if pace == 0 { 1 } else { 15 });
                    }
                    continue;
                }
                "shot" => {
                    wait(180);
                    capture(win, arg)?;
                }
                "key" => input(&arg.split('+').map(sym).collect::<Vec<_>>())?,
                "type" => {
                    for ch in arg.chars() {
                        input(&[ch as u32])?;
                    }
                }
                "click" | "right" | "scroll" | "zoom" | "move" | "drag" | "pan" => {
                    let mut parts = arg.split_whitespace();
                    let x = parts.next().ok_or("x")?.parse::<i16>()?;
                    let y = parts.next().ok_or("y")?.parse::<i16>()?;
                    let offset = c.translate_coordinates(win, root, x, y)?.reply()?;
                    event(MOTION_NOTIFY_EVENT, 0, offset.dst_x, offset.dst_y)?;
                    wait(40);
                    if cmd == "zoom" {
                        let ctrl = find(sym("ctrl"))?.0;
                        event(KEY_PRESS_EVENT, ctrl, 0, 0)?;
                        wait(40);
                        for _ in 0..4 {
                            event(BUTTON_PRESS_EVENT, 4, 0, 0)?;
                            event(BUTTON_RELEASE_EVENT, 4, 0, 0)?;
                            wait(55);
                        }
                        event(KEY_RELEASE_EVENT, ctrl, 0, 0)?;
                    } else if matches!(cmd, "drag" | "pan") {
                        let button = if cmd == "pan" { 3 } else { 1 };
                        let dx = parts.next().ok_or("dx")?.parse::<i16>()?;
                        let dy = parts.next().ok_or("dy")?.parse::<i16>()?;
                        event(BUTTON_PRESS_EVENT, button, 0, 0)?;
                        for i in 1..=8 {
                            wait(30);
                            event(
                                MOTION_NOTIFY_EVENT,
                                0,
                                offset.dst_x + i * dx / 8,
                                offset.dst_y + i * dy / 8,
                            )?;
                        }
                        wait(50);
                        event(BUTTON_RELEASE_EVENT, button, 0, 0)?;
                    } else if cmd != "move" {
                        let button = match cmd {
                            "right" => 3,
                            "scroll" => parts.next().ok_or("wheel button 4/5")?.parse()?,
                            _ => 1,
                        };
                        event(BUTTON_PRESS_EVENT, button, 0, 0)?;
                        wait(48);
                        event(BUTTON_RELEASE_EVENT, button, 0, 0)?;
                    }
                }
                "resize" => {
                    let (x, y) = arg.split_once(' ').ok_or("dimensions")?;
                    c.configure_window(
                        win,
                        &ConfigureWindowAux::new()
                            .width(x.parse::<u32>()?)
                            .height(y.parse::<u32>()?),
                    )?
                    .check()?;
                }
                "close" => {
                    let protocols = c.intern_atom(false, b"WM_PROTOCOLS")?.reply()?.atom;
                    let delete = c.intern_atom(false, b"WM_DELETE_WINDOW")?.reply()?.atom;
                    let ev = ClientMessageEvent::new(
                        32,
                        win,
                        protocols,
                        [delete, x11rb::CURRENT_TIME, 0, 0, 0],
                    );
                    c.send_event(false, win, EventMask::NO_EVENT, ev)?.check()?;
                }
                _ => return Err(format!("Unknown event {line}").into()),
            }
            wait(pace);
        }
        Ok(())
    }
}
