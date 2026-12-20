pub(crate) const USAGE: &str = "xfetch net firewall [--rules] [--json]";

pub(crate) fn help() -> String {
    "Usage: xfetch net firewall [--rules] [--json]\n\nInspect local firewall backend state read-only: nftables, iptables, ufw or firewalld.\n\nOptions:\n  --rules    Include parsed rule lines when readable\n  --json     Print a JSON object\n  -h, --help\n".to_string()
}
