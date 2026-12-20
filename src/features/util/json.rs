use serde_json::{Value, json};

use netsrs::model::{
    Diagnostic, DnsConfig, DnsQueryResult, FirewallStatus, HostEntry, Interface, Neighbor, Route,
    Snapshot, SocketEntry, TrafficCounter, TrafficRate, WirelessLink,
};
use netsrs::{Report, Summary};

pub(crate) fn interface(item: &Interface) -> Value {
    json!({
        "name": item.name,
        "index": item.index,
        "kind": item.kind.as_str(),
        "state": item.state,
        "mac": item.mac,
        "mtu": item.mtu,
        "flags": item.flags,
        "speed_mbps": item.speed_mbps,
        "addresses": item.addresses.iter().map(ToString::to_string).collect::<Vec<_>>(),
    })
}

pub(crate) fn interfaces(items: &[Interface]) -> Value {
    Value::Array(items.iter().map(interface).collect())
}

pub(crate) fn route(item: &Route) -> Value {
    json!({
        "family": item.family.as_str(),
        "destination": item.destination.to_string(),
        "gateway": item.gateway.map(|gateway| gateway.to_string()),
        "interface": item.interface,
        "metric": item.metric,
        "scope": item.scope,
        "default": item.is_default(),
    })
}

pub(crate) fn routes(items: &[Route]) -> Value {
    Value::Array(items.iter().map(route).collect())
}

pub(crate) fn neighbor(item: &Neighbor) -> Value {
    json!({
        "family": item.family.as_str(),
        "address": item.address.to_string(),
        "mac": item.mac,
        "interface": item.interface,
        "state": item.state,
    })
}

pub(crate) fn neighbors(items: &[Neighbor]) -> Value {
    Value::Array(items.iter().map(neighbor).collect())
}

pub(crate) fn socket(item: &SocketEntry) -> Value {
    json!({
        "transport": item.transport.as_str(),
        "family": item.family.as_str(),
        "local": item.local.to_string(),
        "remote": item.remote.to_string(),
        "state": item.display_state(),
        "listening": item.listening,
        "uid": item.uid,
        "inode": item.inode,
        "pid": item.pid,
        "process": item.process,
    })
}

pub(crate) fn sockets(items: &[SocketEntry]) -> Value {
    Value::Array(items.iter().map(socket).collect())
}

pub(crate) fn dns_config(config: &DnsConfig) -> Value {
    json!({
        "resolvers": config.resolvers.iter().map(ToString::to_string).collect::<Vec<_>>(),
        "search": config.search,
        "options": config.options,
    })
}

pub(crate) fn hosts(items: &[HostEntry]) -> Value {
    Value::Array(
        items
            .iter()
            .map(|entry| {
                json!({
                    "address": entry.address.to_string(),
                    "names": entry.names,
                })
            })
            .collect(),
    )
}

pub(crate) fn dns_query(result: &DnsQueryResult) -> Value {
    json!({
        "name": result.name,
        "resolver": result.resolver.to_string(),
        "record_type": result.record_type.as_str(),
        "rcode": result.rcode_name(),
        "elapsed_ms": result.elapsed_ms as u64,
        "records": result.records.iter().map(|record| json!({
            "name": record.name,
            "type": record.record_type.as_str(),
            "ttl": record.ttl,
            "data": record.data,
        })).collect::<Vec<_>>(),
    })
}

pub(crate) fn traffic_counter(item: &TrafficCounter) -> Value {
    json!({
        "interface": item.interface,
        "rx_bytes": item.rx_bytes,
        "rx_packets": item.rx_packets,
        "rx_errors": item.rx_errors,
        "rx_dropped": item.rx_dropped,
        "tx_bytes": item.tx_bytes,
        "tx_packets": item.tx_packets,
        "tx_errors": item.tx_errors,
        "tx_dropped": item.tx_dropped,
    })
}

pub(crate) fn traffic_counters(items: &[TrafficCounter]) -> Value {
    Value::Array(items.iter().map(traffic_counter).collect())
}

pub(crate) fn traffic_rate(item: &TrafficRate) -> Value {
    json!({
        "interface": item.interface,
        "elapsed_ms": item.elapsed_ms as u64,
        "rx_bytes_per_sec": item.rx_bytes_per_sec,
        "tx_bytes_per_sec": item.tx_bytes_per_sec,
        "rx_packets_per_sec": item.rx_packets_per_sec,
        "tx_packets_per_sec": item.tx_packets_per_sec,
    })
}

pub(crate) fn traffic_rates(items: &[TrafficRate]) -> Value {
    Value::Array(items.iter().map(traffic_rate).collect())
}

pub(crate) fn firewall(status: &FirewallStatus) -> Value {
    json!({
        "backend": status.backend.as_str(),
        "readable": status.readable,
        "rule_count": status.rule_count,
        "note": status.note,
        "policies": status.policies.iter().map(|policy| json!({
            "table": policy.table,
            "chain": policy.chain,
            "verdict": policy.verdict,
        })).collect::<Vec<_>>(),
        "rules": status.rules.iter().map(|rule| json!({
            "table": rule.table,
            "chain": rule.chain,
            "action": rule.action,
            "description": rule.description,
        })).collect::<Vec<_>>(),
    })
}

pub(crate) fn wireless(item: &WirelessLink, show_ssid: bool) -> Value {
    let ssid = item.ssid.as_ref().map(|value| {
        if show_ssid {
            value.clone()
        } else {
            "<redacted>".to_string()
        }
    });
    json!({
        "interface": item.interface,
        "status": item.status,
        "link_quality": item.link_quality,
        "signal_level_dbm": item.signal_level_dbm,
        "noise_level_dbm": item.noise_level_dbm,
        "discarded_packets": item.discarded_packets,
        "missed_beacons": item.missed_beacons,
        "ssid": ssid,
        "channel": item.channel,
        "tx_power_dbm": item.tx_power_dbm,
    })
}

pub(crate) fn wireless_links(items: &[WirelessLink], show_ssid: bool) -> Value {
    Value::Array(items.iter().map(|item| wireless(item, show_ssid)).collect())
}

pub(crate) fn diagnostic(item: &Diagnostic) -> Value {
    json!({
        "code": item.code,
        "severity": item.severity.as_str(),
        "category": item.category,
        "message": item.message,
        "target": item.target,
    })
}

pub(crate) fn diagnostics(items: &[Diagnostic]) -> Value {
    Value::Array(items.iter().map(diagnostic).collect())
}

pub(crate) fn summary(snapshot: &Snapshot, summary: &Summary) -> Value {
    json!({
        "interfaces": {
            "count": summary.interface_count,
            "up": summary.interfaces_up,
            "ipv4_addresses": summary.ipv4_addresses,
            "ipv6_addresses": summary.ipv6_addresses,
        },
        "default_routes": snapshot.routes.iter().filter(|route| route.is_default()).map(route).collect::<Vec<_>>(),
        "dns": {
            "resolvers": snapshot.dns.resolvers.iter().map(ToString::to_string).collect::<Vec<_>>(),
            "search": snapshot.dns.search,
        },
        "neighbors": summary.neighbor_count,
        "sockets": {
            "listening": summary.listening_count,
            "established": summary.established_count,
            "total": snapshot.sockets.len(),
        },
        "wireless": snapshot.wireless.len(),
        "firewall": {
            "backend": summary.firewall_backend,
            "readable": summary.firewall_readable,
            "rule_count": summary.firewall_rule_count,
        },
        "notes": snapshot.notes,
    })
}

pub(crate) fn snapshot(snapshot: &Snapshot, show_ssid: bool) -> Value {
    json!({
        "interfaces": interfaces(&snapshot.interfaces),
        "routes": routes(&snapshot.routes),
        "neighbors": neighbors(&snapshot.neighbors),
        "sockets": sockets(&snapshot.sockets),
        "dns": {
            "config": dns_config(&snapshot.dns),
            "hosts": hosts(&snapshot.hosts),
        },
        "traffic": traffic_counters(&snapshot.traffic),
        "firewall": firewall(&snapshot.firewall),
        "wireless": wireless_links(&snapshot.wireless, show_ssid),
        "notes": snapshot.notes,
    })
}

pub(crate) fn report(report: &Report, show_ssid: bool) -> Value {
    json!({
        "schema_version": report.schema_version,
        "snapshot": snapshot(&report.snapshot, show_ssid),
    })
}

pub(crate) fn probe_report(report: &netsrs::ProbeReport) -> Value {
    json!({
        "host": report.host,
        "port": report.port,
        "timeout_ms": report.timeout_ms,
        "success": report.success,
        "resolved": report.resolved.iter().map(ToString::to_string).collect::<Vec<_>>(),
        "attempts": report.attempts.iter().map(|attempt| json!({
            "address": attempt.address.to_string(),
            "connected": attempt.connected,
            "elapsed_ms": attempt.elapsed_ms as u64,
            "error": attempt.error,
        })).collect::<Vec<_>>(),
    })
}
