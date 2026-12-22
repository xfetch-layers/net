# Security policy

## Reporting a vulnerability

Contact the maintainer privately at <x@xscriptor.com>, or use
[Report a vulnerability](https://github.com/xfetch-layers/net/security/advisories/new)
to reach the repository maintainers through GitHub. Do not open a public issue
for an unpatched vulnerability.

Include the affected version, platform, impact and relevant diagnostics. Remove
credentials, tokens, Wi-Fi SSIDs, private network names, private paths and
other sensitive data that are not required to reproduce the issue.

## Supported versions

Security reports are investigated against the latest published release and the
current `main` branch. Development branches and unreleased builds are intended
for review and testing.

## Trust boundaries

The `net` layer is a native executable with the invoking user's permissions and
is not sandboxed. It reads local network configuration and state through
`netsrs` (procfs/sysfs and bounded system utilities on Linux, native Win32 APIs
on Windows, and bounded read-only macOS utilities). Snapshot, review and report
commands are read-only and local by default and never modify interfaces,
routes, firewall rules, DNS configuration or wireless state.

`dns query` and `probe` are explicit active network operations with bounded
timeouts; they never run from hooks or default collection. Wi-Fi SSIDs are
redacted unless `--show-ssid` is passed. Unreadable sources, including firewall
rules that require privileges, are reported as notes instead of failing
silently or escalating privileges.
