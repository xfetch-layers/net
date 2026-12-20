pub(crate) const USAGE: &str = "xfetch net routes [--family ipv4|ipv6] [--json]";

pub(crate) fn help() -> String {
    "Usage: xfetch net routes [--family ipv4|ipv6] [--json]\n\nShow the local IPv4 and IPv6 routing tables, default gateways and metrics.\n\nOptions:\n  --family <name>    Filter by ipv4 or ipv6\n  --json             Print a JSON array\n  -h, --help\n".to_string()
}
