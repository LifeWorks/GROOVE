"""Keyboard check for a specific test window on an isolated Windows Actions desktop."""
import os
from pathlib import Path
import subprocess
import sys
import time

if (sys.platform != "win32" or os.environ.get("GITHUB_ACTIONS") != "true"
        or os.environ.get("RUNNER_OS") != "Windows"):
    raise SystemExit("Requires an isolated Windows Actions runner")

from pywinauto import Application
from pywinauto.keyboard import send_keys
import win32gui
import win32process


def focused(pid, title):
    app = Application(backend="win32").connect(process=pid, timeout=5)
    window = app.window(title_re=title)
    window.wait("visible", timeout=8)
    own = window.wrapper_object()
    if win32gui.GetForegroundWindow() != own.handle:
        own.set_focus()
    time.sleep(0.15)
    hwnd = win32gui.GetForegroundWindow()
    if hwnd != own.handle or win32process.GetWindowThreadProcessId(hwnd)[1] != pid:
        raise RuntimeError("No foreground access to the intended test window")
    return own


def calibrate():
    # Verify the shortcut independently on a disposable control in this job.
    script = r"""
Add-Type -AssemblyName System.Windows.Forms
Write-Output ("UserInteractive=" + [Environment]::UserInteractive)
$window = New-Object Windows.Forms.Form
$window.Text = 'GROOVE input control'
$window.KeyPreview = $true
$window.Add_KeyDown({
    if ($_.Control -and $_.KeyCode -eq 'I') {
        $window.Text = 'GROOVE input confirmed'
    }
})
[Windows.Forms.Application]::Run($window)
"""
    control = subprocess.Popen(["powershell.exe", "-NoProfile", "-STA", "-NonInteractive",
                                "-Command", script], creationflags=subprocess.CREATE_NO_WINDOW)
    try:
        own = focused(control.pid, "^GROOVE input control$")
        send_keys("^i", pause=0.12, vk_packet=False)
        for _ in range(30):
            if own.window_text() == "GROOVE input confirmed":
                print("PASS independent control received Ctrl+I")
                return
            time.sleep(0.1)
        raise RuntimeError("Could not confirm Ctrl+I in an independent Windows control")
    finally:
        control.terminate()
        control.wait(timeout=5)


def interact(pid, mode, item):
    window = focused(pid, r"^GROOVE Studio(?:\s|$)")
    if mode == "shot":
        dest = Path(item)
        if dest.parent != Path("screens") or not dest.name.replace("-", "").isalpha():
            raise ValueError("Invalid capture name")
        window.capture_as_image().save(dest.with_suffix(".png"))
    elif mode == "send" and item in {"^i", "%l", "^a", "{ENTER}", "{F4}", "%3", "%s",
                                    "{F8}", "{F9}", "%5", "{F7}", "{ESC}",
                                    "workspace", "existing", "123"}:
        send_keys(item, pause=0.09, vk_packet=False)
    else:
        raise ValueError("Unexpected input event")


if __name__ == "__main__":
    if sys.argv[1:] == ["calibrate"]:
        calibrate()
    else:
        interact(int(sys.argv[1]), sys.argv[2], sys.argv[3])
