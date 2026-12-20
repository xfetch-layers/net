pub(crate) const USAGE: &str = "xfetch net ports [--listening] [--tcp|--udp] [--process] [--json]";

pub(crate) fn help() -> String {
    "Usage: xfetch net ports [--listening] [--tcp|--udp] [--process] [--json]\n\nList local TCP/UDP listening sockets and established connections.\n\nOptions:\n  --listening   Only show listening sockets\n  --tcp         Only show TCP sockets\n  --udp         Only show UDP sockets\n  --process     Resolve owning process from /proc (best effort)\n  --json        Print a JSON array\n  -h, --help\n".to_string()
}
