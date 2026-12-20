pub(crate) const USAGE: &str = "xfetch net dns hosts [--json]";

pub(crate) fn help() -> String {
    format!("Usage: {USAGE}\n\nRead local host overrides from /etc/hosts.\n\nOptions:\n  --json    Print a JSON array\n  -h, --help\n")
}
