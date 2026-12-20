mod help;

use help::help;
use netsrs::RecordType;

use crate::features::util::{self, json};
use crate::features::{FeatureResult, to_json};

pub(crate) fn run(args: &[String], _cwd: Option<&str>) -> Result<FeatureResult, String> {
    if args.iter().any(|arg| util::is_help(arg)) {
        return Ok(FeatureResult::ok(help()));
    }
    let mut json_output = false;
    let mut record_type = RecordType::A;
    let mut timeout_ms = 2000u64;
    let mut names = Vec::new();
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json_output = true,
            "--type" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(format!("--type requires a value\n\n{}", help()));
                };
                record_type = parse_type(value)?;
                index += 1;
            }
            value if value.starts_with("--type=") => {
                record_type = parse_type(&value["--type=".len()..])?;
            }
            "--timeout-ms" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(format!("--timeout-ms requires a value\n\n{}", help()));
                };
                timeout_ms = parse_timeout(value)?;
                index += 1;
            }
            value if value.starts_with("--timeout-ms=") => {
                timeout_ms = parse_timeout(&value["--timeout-ms=".len()..])?;
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown argument '{other}'\n\n{}", help()));
            }
            value => names.push(value.to_string()),
        }
        index += 1;
    }
    if names.len() != 1 {
        return Err(format!("expected exactly one hostname\n\n{}", help()));
    }
    let result = netsrs::dns_query(&names[0], record_type, timeout_ms)
        .map_err(|error| format!("DNS query failed: {error}"))?;
    if json_output {
        return Ok(FeatureResult::ok(to_json(&json::dns_query(&result))?));
    }
    if result.records.is_empty() {
        return Ok(FeatureResult::ok(format!(
            "no {} records for {} ({})\n",
            result.record_type.as_str(),
            result.name,
            result.rcode_name()
        )));
    }
    let lines = result
        .records
        .iter()
        .map(|record| {
            format!(
                "{} {} {} {}",
                record.name,
                record.ttl,
                record.record_type.as_str(),
                record.data
            )
        })
        .collect::<Vec<_>>();
    Ok(FeatureResult::ok(lines.join("\n") + "\n"))
}

fn parse_type(value: &str) -> Result<RecordType, String> {
    RecordType::parse(value).ok_or_else(|| {
        format!(
            "unsupported record type '{value}' (use A, AAAA, CNAME, MX, NS, PTR or TXT)\n\n{}",
            help()
        )
    })
}

fn parse_timeout(value: &str) -> Result<u64, String> {
    let parsed = value
        .parse::<u64>()
        .map_err(|_| format!("invalid --timeout-ms value '{value}'\n\n{}", help()))?;
    if !(1..=60_000).contains(&parsed) {
        return Err(format!("--timeout-ms must be between 1 and 60000\n\n{}", help()));
    }
    Ok(parsed)
}
