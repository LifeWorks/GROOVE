"""Read a live serial rejection from either generation of the CLI."""


def serial_diagnostic(line):
    """Return the unmodified reason, or None for a different program."""
    name, separator, reason = line.partition(": ")
    if name in ("groove", "nerdss-rs") and separator and reason.strip():
        return reason
    return None
