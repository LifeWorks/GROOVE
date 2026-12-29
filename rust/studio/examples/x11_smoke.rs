//! Exercise the actual application window on a fresh Xvfb display.
use std::{error::Error, path::Path, process::Command, thread::sleep, time::Duration};
use x11rb::{
    connection::Connection,
    protocol::{xproto::*, xtest::ConnectionExt as _},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn wait_for_window(conn: &impl Connection, root: Window, expected: &str) -> Result<Window> {
    let atom = conn.intern_atom(false, b"_NET_WM_NAME")?.reply()?.atom;
    for _ in 0..240 {
        for window in conn.query_tree(root)?.reply()?.children {
            let reply = conn
                .get_property(false, window, atom, AtomEnum::ANY, 0, 512)?
                .reply()?;
            let label = String::from_utf8_lossy(&reply.value);
            if label.starts_with("GROOVE Studio | ") && label.ends_with(expected) {
                println!("Displayed {label}");
                sleep(Duration::from_millis(220));
                return Ok(window);
            }
        }
        sleep(Duration::from_millis(50));
    }
    Err(format!("No explorer with field {expected}").into())
}

fn key(conn: &impl Connection, root: Window, keysym: u32) -> Result<()> {
    let setup = conn.setup();
    let n = setup.max_keycode - setup.min_keycode + 1;
    let map = conn.get_keyboard_mapping(setup.min_keycode, n)?.reply()?;
    let index = map
        .keysyms
        .chunks(usize::from(map.keysyms_per_keycode))
        .position(|keys| keys[0] == keysym)
        .ok_or("missing X key")?;
    for event in [KEY_PRESS_EVENT, KEY_RELEASE_EVENT] {
        conn.xtest_fake_input(event, setup.min_keycode + index as u8, 0, root, 0, 0, 0)?
            .check()?;
        sleep(Duration::from_millis(80));
    }
    Ok(())
}

fn main() -> Result<()> {
    let (conn, screen) = x11rb::connect(None)?;
    let root = conn.setup().roots[screen].root;
    let win = wait_for_window(&conn, root, "A(c)")?;
    conn.set_input_focus(InputFocus::PARENT, win, x11rb::CURRENT_TIME)?
        .check()?;
    key(&conn, root, 0xffc3)?; // F6
    wait_for_window(&conn, root, "A(q)")?;
    key(&conn, root, 0xffc3)?;
    wait_for_window(&conn, root, "A(c!1).A(q!1)")?;
    key(&conn, root, 0xffc4)?; // F7
    for _ in 0..80 {
        if Path::new("export/counts.svg").is_file() {
            break;
        }
        sleep(Duration::from_millis(50));
    }
    assert!(Path::new("export/counts.svg").is_file());
    sleep(Duration::from_millis(250));
    assert!(
        Command::new("import")
            .args(["-window", &win.to_string(), "view.png"])
            .status()?
            .success()
    );
    key(&conn, root, 0xffc2)?; // F5 reload
    wait_for_window(&conn, root, "A(c)")?;
    key(&conn, root, 0xff1b)?; // Escape
    Ok(())
}
