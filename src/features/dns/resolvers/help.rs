pub(crate) const USAGE: &str = "xfetch net dns resolvers [--json]";

pub(crate) fn help() -> String {
    format!("Usage: {USAGE}\n\nRead resolvers, search domains and options from /etc/resolv.conf.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n")
}
