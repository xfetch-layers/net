pub(crate) const USAGE: &str = "xfetch net interfaces [--all] [--json]";

pub(crate) fn help() -> String {
    "Usage: xfetch net interfaces [--all] [--json]\n\nList network interfaces with kind, state, MAC, MTU, speed, addresses and flags. Loopback is hidden unless --all is given.\n\nOptions:\n  --all     Include loopback and all interfaces\n  --json    Print a JSON array\n  -h, --help\n".to_string()
}
