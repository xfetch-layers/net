pub(crate) const USAGE: &str = "xfetch net review listeners [--json]";

pub(crate) fn help() -> String {
    format!("Usage: {USAGE}\n\nReview listening sockets for public binds, privileged ports and multi-address listeners.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n")
}
