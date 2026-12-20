pub(crate) const USAGE: &str = "xfetch net dns [resolvers|hosts|query]";

pub(crate) fn help() -> String {
    "Usage: xfetch net dns [resolvers|hosts|query]\n\nInspect local DNS configuration and optionally run one explicit DNS query.\n\nCommands:\n  resolvers    Parsed /etc/resolv.conf resolvers, search domains and options (default)\n  hosts        Parsed /etc/hosts entries\n  query        Explicit bounded DNS query for a hostname\n\nRun 'xfetch net dns <command> --help' for command options.\n".to_string()
}
