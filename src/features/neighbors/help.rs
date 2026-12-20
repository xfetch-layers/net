pub(crate) const USAGE: &str = "xfetch net neighbors [--family ipv4|ipv6] [--json]";

pub(crate) fn help() -> String {
    "Usage: xfetch net neighbors [--family ipv4|ipv6] [--json]\n\nList ARP and NDP neighbor cache entries with address, interface, MAC and state.\n\nOptions:\n  --family <name>    Filter by ipv4 or ipv6\n  --json             Print a JSON array\n  -h, --help\n".to_string()
}
