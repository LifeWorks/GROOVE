//! Time the first visible application window on a private Xvfb display.
use std::{
    error::Error,
    process::Command,
    thread::sleep,
    time::{Duration, Instant},
};
use x11rb::{connection::Connection, protocol::xproto::*};

fn main() -> Result<(), Box<dyn Error>> {
    let (conn, screen) = x11rb::connect(None)?;
    let root = conn.setup().roots[screen].root;
    let atom = |name: &[u8]| -> Result<u32, Box<dyn Error>> {
        Ok(conn.intern_atom(false, name)?.reply()?.atom)
    };
    let title = atom(b"_NET_WM_NAME")?;
    let protocols = atom(b"WM_PROTOCOLS")?;
    let close = atom(b"WM_DELETE_WINDOW")?;
    let mut args = std::env::args_os().skip(1);
    let mut cmd = Command::new(args.next().ok_or("Expected a command")?);
    cmd.args(args);
    let start = Instant::now();
    let mut child = cmd.spawn()?;
    let (win, elapsed) = 'wait: loop {
        if let Some(status) = child.try_wait()? {
            return Err(format!("Exited before mapping the Studio window: {status}").into());
        }
        if start.elapsed() > Duration::from_secs(60) {
            child.kill()?;
            child.wait()?;
            return Err("Studio window timeout".into());
        }
        for win in conn.query_tree(root)?.reply()?.children {
            let name = conn
                .get_property(false, win, title, AtomEnum::ANY, 0, 128)?
                .reply()?;
            if name.value.starts_with(b"GROOVE")
                && conn.get_geometry(win)?.reply()?.width > 400
                && conn.get_window_attributes(win)?.reply()?.map_state == MapState::VIEWABLE
            {
                break 'wait (win, start.elapsed().as_nanos());
            }
        }
        sleep(Duration::from_millis(2));
    };
    // The optional response probe regrows the window horizontally. A
    // patterned, repainted strip outside the original bounds is an
    // externally observed event-loop response for all three applications.
    if std::env::var_os("GROOVE_TIMING_RESIZE").is_some() {
        let g = conn.get_geometry(win)?.reply()?;
        let t = Instant::now();
        let width = u32::from(g.width) + 64;
        conn.configure_window(win, &ConfigureWindowAux::new().width(width))?
            .check()?;
        loop {
            if t.elapsed() > Duration::from_secs(10) {
                child.kill()?;
                child.wait()?;
                return Err("No content after the first resize".into());
            }
            if u32::from(conn.get_geometry(win)?.reply()?.width) == width {
                let strip = conn
                    .get_image(
                        ImageFormat::Z_PIXMAP,
                        win,
                        i16::try_from(g.width)? + 8,
                        0,
                        48,
                        g.height,
                        u32::MAX,
                    )?
                    .reply()?;
                let mut colors = std::collections::BTreeSet::new();
                for pixel in strip.data.as_chunks::<4>().0 {
                    if pixel[..3] != [0; 3] {
                        colors.insert(&pixel[..3]);
                        if colors.len() > 5 {
                            break;
                        }
                    }
                }
                if colors.len() > 5 {
                    println!("redraw_ns {}", start.elapsed().as_nanos());
                    println!("resize_ns {}", t.elapsed().as_nanos());
                    break;
                }
            }
            sleep(Duration::from_millis(1));
        }
    }
    sleep(Duration::from_millis(300));
    let event = ClientMessageEvent::new(32, win, protocols, [close, 0, 0, 0, 0]);
    let closing = Instant::now();
    conn.send_event(false, win, EventMask::NO_EVENT, event)?
        .check()?;
    while closing.elapsed() < Duration::from_secs(10) {
        if let Some(status) = child.try_wait()? {
            if !status.success() {
                return Err(format!("Window failed to close: {status}").into());
            }
            println!("close_ns {}", closing.elapsed().as_nanos());
            println!("map_ns {elapsed}");
            return Ok(());
        }
        sleep(Duration::from_millis(1));
    }
    child.kill()?;
    child.wait()?;
    Err("No response to window close".into())
}
