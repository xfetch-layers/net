pub(crate) const USAGE: &str = "xfetch net summary [--json]";

pub(crate) fn help() -> String {
    "Usage: xfetch net summary [--json]\n\nConsolidate local interfaces, routes, DNS, neighbors, sockets, wireless and firewall state into one snapshot.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
