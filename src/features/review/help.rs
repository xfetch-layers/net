pub(crate) const USAGE: &str = "xfetch net review [listeners|config|hygiene|all] [--json]";

pub(crate) fn help() -> String {
    "Usage: xfetch net review [listeners|config|hygiene|all] [--json]\n\nRun local rule-based review checks over a network snapshot. Findings exit with code 2.\n\nCommands:\n  listeners    Public binds, privileged ports and multi-address listeners\n  config       Default routes, DNS resolvers, addressless interfaces and promiscuous links\n  hygiene      Neighbor conflicts and failed entries\n  all          Run every check and include collector/firewall notes (default)\n\nRun 'xfetch net review <command> --help' for command options.\n".to_string()
}
