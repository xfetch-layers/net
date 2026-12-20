mod help;

use help::{USAGE, help};
use netsrs::Transport;
use xfetch_layer_api::LayerCommand;

use crate::features::util::{self, json};
use crate::features::{FeatureResult, to_json};

use super::feature::Feature;

pub(crate) struct PortsFeature;

pub(crate) static FEATURE: PortsFeature = PortsFeature;

impl Feature for PortsFeature {
    fn name(&self) -> &'static str {
        "ports"
    }

    fn summary(&self) -> &'static str {
        "Local listening sockets and connections"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "net ports".to_string(),
            description: self.summary().to_string(),
            usage: USAGE.to_string(),
        }
    }
}

fn execute(args: &[String], _cwd: Option<&str>) -> Result<FeatureResult, String> {
    if args.iter().any(|arg| util::is_help(arg)) {
        return Ok(FeatureResult::ok(help()));
    }
    let mut json_output = false;
    let mut listening_only = false;
    let mut tcp = false;
    let mut udp = false;
    let mut process = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "--listening" => listening_only = true,
            "--tcp" => tcp = true,
            "--udp" => udp = true,
            "--process" => process = true,
            other => return Err(format!("unknown argument '{other}'\n\n{}", help())),
        }
    }
    let mut sockets =
        netsrs::collect_sockets(process).map_err(|error| format!("cannot collect sockets: {error}"))?;
    sockets.retain(|socket| {
        if listening_only && !socket.listening {
            return false;
        }
        match (tcp, udp) {
            (true, false) => socket.transport == Transport::Tcp,
            (false, true) => socket.transport == Transport::Udp,
            _ => true,
        }
    });
    sockets.sort_by(|left, right| {
        right
            .listening
            .cmp(&left.listening)
            .then_with(|| left.transport.as_str().cmp(right.transport.as_str()))
            .then_with(|| left.local.port().cmp(&right.local.port()))
            .then_with(|| left.local.ip().cmp(&right.local.ip()))
    });
    if json_output {
        return Ok(FeatureResult::ok(to_json(&json::sockets(&sockets))?));
    }
    if sockets.is_empty() {
        return Ok(FeatureResult::ok("no sockets found\n"));
    }
    let mut lines = Vec::new();
    for socket in &sockets {
        let mut line = if socket.listening {
            format!(
                "{} {} {} {}",
                socket.transport.as_str(),
                socket.family,
                socket.local,
                socket.display_state()
            )
        } else {
            format!(
                "{} {} {} -> {} {}",
                socket.transport.as_str(),
                socket.family,
                socket.local,
                socket.remote,
                socket.display_state()
            )
        };
        if process {
            match (&socket.process, socket.pid) {
                (Some(name), Some(pid)) => line.push_str(&format!(" pid={pid} process={name}")),
                (None, Some(pid)) => line.push_str(&format!(" pid={pid}")),
                _ => line.push_str(" pid=- process=-"),
            }
        }
        lines.push(line);
    }
    Ok(FeatureResult::ok(lines.join("\n") + "\n"))
}
