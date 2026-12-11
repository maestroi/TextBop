use base64::{
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
    Engine,
};
use chrono::TimeZone;
use textbop_core::{Action, ActionError, ActionOutput};

use super::SimpleAction;

fn b64url_decode(s: &str) -> Result<Vec<u8>, ActionError> {
    URL_SAFE_NO_PAD
        .decode(s.trim())
        .map_err(|e| ActionError::new(format!("invalid base64url: {e}")))
}

pub fn actions() -> Vec<Box<dyn Action>> {
    vec![
        Box::new(SimpleAction::new(
            "jwt-decode",
            "Decode JWT",
            "Decode JWT header and payload (NOT signature verification)",
            "devops",
            &["jwt", "token", "decode"],
            |input, _| {
                let parts: Vec<&str> = input.trim().split('.').collect();
                if parts.len() != 3 {
                    return Err(ActionError::new("invalid JWT: expected 3 segments"));
                }
                let header = b64url_decode(parts[0])?;
                let payload = b64url_decode(parts[1])?;
                let header_json = String::from_utf8(header)
                    .map_err(|_| ActionError::new("JWT header is not UTF-8"))?;
                let payload_json = String::from_utf8(payload)
                    .map_err(|_| ActionError::new("JWT payload is not UTF-8"))?;
                let mut out = format!("header:\n{header_json}\n\npayload:\n{payload_json}");
                if let Ok(p) = serde_json::from_str::<serde_json::Value>(&payload_json) {
                    let mut lines = Vec::new();
                    for (key, label) in [
                        ("exp", "expires"),
                        ("iat", "issued at"),
                        ("nbf", "not before"),
                    ] {
                        if let Some(v) = p.get(key).and_then(|v| v.as_i64()) {
                            let dt = chrono::Utc.timestamp_opt(v, 0).single();
                            if let Some(dt) = dt {
                                lines.push(format!("{label}: {dt}"));
                            }
                        }
                    }
                    if !lines.is_empty() {
                        out.push_str("\n\n");
                        out.push_str(&lines.join("\n"));
                    }
                }
                Ok(ActionOutput::new(out).with_warning("Decoding is NOT signature verification"))
            },
        ).kind(textbop_core::ActionKind::Inspector)),
        Box::new(SimpleAction::new(
            "url-parse",
            "Parse URL",
            "Parse URL components",
            "devops",
            &["url", "parse"],
            |input, _| {
                let url = url::Url::parse(input.trim())
                    .map_err(|e| ActionError::new(format!("invalid URL: {e}")))?;
                let out = format!(
                "scheme: {}\nhost: {}\nport: {}\npath: {}\nquery: {}\nfragment: {}\nuserinfo: {}",
                url.scheme(),
                url.host_str().unwrap_or(""),
                url.port().map(|p| p.to_string()).unwrap_or_default(),
                url.path(),
                url.query().unwrap_or(""),
                url.fragment().unwrap_or(""),
                url.username(),
            );
                Ok(ActionOutput::new(out))
            },
        )),
        Box::new(SimpleAction::new(
            "query-parse",
            "Parse Query Parameters",
            "Parse URL query parameters",
            "devops",
            &["query", "params", "url"],
            |input, _| {
                let q = input.trim().trim_start_matches('?');
                let mut out = String::new();
                for (k, v) in url::form_urlencoded::parse(q.as_bytes()) {
                    out.push_str(&format!("{k}={v}\n"));
                }
                Ok(ActionOutput::new(out.trim_end().to_string()))
            },
        )),
        Box::new(SimpleAction::new(
            "k8s-secret-encode",
            "Encode Kubernetes Secret",
            "Encode plaintext values as Kubernetes Secret data (base64)",
            "devops",
            &["kubernetes", "secret", "encode"],
            |input, _| {
                let mut out = String::from("data:\n");
                for line in input.lines() {
                    if let Some((k, v)) = line.split_once('=') {
                        // Kubernetes Secret data is standard base64 with padding.
                        out.push_str(&format!(
                            "  {}: {}\n",
                            k.trim(),
                            STANDARD.encode(v.trim().as_bytes())
                        ));
                    }
                }
                Ok(ActionOutput::new(out.trim_end().to_string()))
            },
        )),
        Box::new(SimpleAction::new(
            "k8s-secret-decode",
            "Decode Kubernetes Secret",
            "Decode Kubernetes Secret data fields (base64)",
            "devops",
            &["kubernetes", "secret", "decode"],
            |input, _| {
                let mut out = String::new();
                let mut skipped = 0usize;
                for line in input.lines() {
                    let line = line.trim();
                    if let Some((k, v)) = line.split_once(':') {
                        let v = v.trim().trim_matches('"').trim_matches('\'');
                        // Standard base64 (what Kubernetes emits) first, then
                        // URL-safe/no-pad for older TextBop output.
                        let decoded = STANDARD
                            .decode(v)
                            .or_else(|_| URL_SAFE_NO_PAD.decode(v))
                            .map_err(|e| ActionError::new(e.to_string()))
                            .and_then(|bytes| {
                                String::from_utf8(bytes).map_err(|e| ActionError::new(e.to_string()))
                            });
                        match decoded {
                            Ok(s) => out.push_str(&format!("{}={}\n", k.trim(), s)),
                            Err(_) => skipped += 1,
                        }
                    }
                }
                let mut result = ActionOutput::new(out.trim_end().to_string());
                if skipped > 0 {
                    result = result.with_warning(format!(
                        "{skipped} line(s) omitted: value is not decodable base64/UTF-8"
                    ));
                }
                Ok(result)
            },
        )),
        Box::new(SimpleAction::new(
            "ip-validate",
            "Validate IP Address",
            "Validate IPv4/IPv6 address",
            "devops",
            &["ip", "validate"],
            |input, _| {
                let ip: std::net::IpAddr = input
                    .trim()
                    .parse()
                    .map_err(|_| ActionError::new("invalid IP address"))?;
                Ok(ActionOutput::new(input).with_info(format!("valid {ip}")))
            },
        ).kind(textbop_core::ActionKind::Validator)),
        Box::new(SimpleAction::new(
            "cidr-calc",
            "CIDR Network Calculation",
            "Calculate network address and broadcast for a CIDR",
            "devops",
            &["cidr", "network"],
            |input, _| {
                let net: ipnet::IpNet = input
                    .trim()
                    .parse()
                    .map_err(|_| ActionError::new("invalid CIDR"))?;
                let network = net.network();
                let broadcast = net.broadcast();
                let size = 1u128 << (net.max_prefix_len() - net.prefix_len());
                Ok(ActionOutput::new(format!(
                    "network: {network}\nbroadcast: {broadcast}\nsize: {size}"
                )))
            },
        )),
        Box::new(SimpleAction::new(
            "cidr-contains",
            "CIDR Containment Check",
            "Check if an IP is in a CIDR (param: cidr)",
            "devops",
            &["cidr", "contains"],
            |input, params| {
                let cidr = params
                    .get("cidr")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| ActionError::new("missing required parameter: cidr"))?;
                let net: ipnet::IpNet =
                    cidr.parse().map_err(|_| ActionError::new("invalid CIDR"))?;
                let ip: std::net::IpAddr = input
                    .trim()
                    .parse()
                    .map_err(|_| ActionError::new("invalid IP address"))?;
                Ok(ActionOutput::new(if net.contains(&ip) {
                    "true"
                } else {
                    "false"
                }))
            },
        )),
        Box::new(SimpleAction::new(
            "ip-sort",
            "Sort IP Addresses",
            "Sort IP addresses ascending",
            "devops",
            &["ip", "sort"],
            |input, _| {
                let mut ips: Vec<std::net::IpAddr> = Vec::new();
                for line in input.lines() {
                    let line = line.trim();
                    if line.is_empty() {
                        continue;
                    }
                    let ip: std::net::IpAddr = line
                        .parse()
                        .map_err(|_| ActionError::new(format!("invalid IP address: {line}")))?;
                    ips.push(ip);
                }
                ips.sort();
                Ok(ActionOutput::new(
                    ips.iter()
                        .map(|i| i.to_string())
                        .collect::<Vec<_>>()
                        .join("\n"),
                ))
            },
        )),
        Box::new(SimpleAction::new(
            "ip-normalize",
            "Normalize IP Address",
            "Normalize IPv4/IPv6 address",
            "devops",
            &["ip", "normalize"],
            |input, _| {
                let ip: std::net::IpAddr = input
                    .trim()
                    .parse()
                    .map_err(|_| ActionError::new("invalid IP address"))?;
                Ok(ActionOutput::new(ip.to_string()))
            },
        )),
        Box::new(SimpleAction::new(
            "ip-to-int",
            "IP to Integer",
            "Convert IP address to integer",
            "devops",
            &["ip", "integer", "int"],
            |input, _| {
                let ip: std::net::IpAddr = input
                    .trim()
                    .parse()
                    .map_err(|_| ActionError::new("invalid IP address"))?;
                let n: u128 = match ip {
                    std::net::IpAddr::V4(v4) => u32::from(v4) as u128,
                    std::net::IpAddr::V6(v6) => u128::from(v6),
                };
                Ok(ActionOutput::new(n.to_string()))
            },
        )),
        Box::new(SimpleAction::new(
            "http-headers-parse",
            "Parse HTTP Headers",
            "Parse HTTP header block",
            "devops",
            &["http", "headers", "parse"],
            |input, _| {
                let mut out = String::new();
                for line in input.lines() {
                    let line = line.trim();
                    if line.is_empty() {
                        continue;
                    }
                    if let Some((k, v)) = line.split_once(':') {
                        out.push_str(&format!("{}: {}\n", k.trim().to_lowercase(), v.trim()));
                    }
                }
                Ok(ActionOutput::new(out.trim_end().to_string()))
            },
        )),
        Box::new(SimpleAction::new(
            "pem-validate",
            "Validate PEM Certificate",
            "Validate PEM certificate structure",
            "devops",
            &["pem", "certificate", "validate"],
            |input, _| {
                let trimmed = input.trim();
                if !trimmed.contains("-----BEGIN CERTIFICATE-----") {
                    return Err(ActionError::new("missing BEGIN CERTIFICATE marker"));
                }
                if !trimmed.contains("-----END CERTIFICATE-----") {
                    return Err(ActionError::new("missing END CERTIFICATE marker"));
                }
                let pem = trimmed.to_string();
                let (_, rest) = pem.split_once("-----BEGIN CERTIFICATE-----")
                    .ok_or_else(|| ActionError::new("missing BEGIN CERTIFICATE marker"))?;
                let (b64, _) = rest.split_once("-----END CERTIFICATE-----")
                    .ok_or_else(|| ActionError::new("missing END CERTIFICATE marker"))?;
                let der = base64::Engine::decode(
                    &base64::engine::general_purpose::STANDARD,
                    b64.replace(char::is_whitespace, ""),
                )
                .map_err(|e| ActionError::new(format!("invalid PEM base64: {e}")))?;
                let _cert = x509_parser::parse_x509_certificate(&der)
                    .map_err(|e| ActionError::new(format!("invalid certificate: {e}")))?;
                Ok(ActionOutput::new(input).with_info("valid PEM certificate"))
            },
        ).kind(textbop_core::ActionKind::Validator)),
        Box::new(SimpleAction::new(
            "x509-inspect",
            "Inspect X.509 Certificate",
            "Inspect X.509 certificate metadata",
            "devops",
            &["x509", "certificate", "inspect"],
            |input, _| {
                let trimmed = input.trim();
                let pem = trimmed.to_string();
                let (_, rest) = pem
                    .split_once("-----BEGIN CERTIFICATE-----")
                    .ok_or_else(|| ActionError::new("missing BEGIN CERTIFICATE marker"))?;
                let (b64, _) = rest
                    .split_once("-----END CERTIFICATE-----")
                    .ok_or_else(|| ActionError::new("missing END CERTIFICATE marker"))?;
                let der = base64::Engine::decode(
                    &base64::engine::general_purpose::STANDARD,
                    b64.replace(char::is_whitespace, ""),
                )
                .map_err(|e| ActionError::new(format!("invalid PEM base64: {e}")))?;
                let (_, cert) = x509_parser::parse_x509_certificate(&der)
                    .map_err(|e| ActionError::new(format!("invalid certificate: {e}")))?;
                let subject = cert.subject().to_string();
                let issuer = cert.issuer().to_string();
                let not_before = cert.validity().not_before.to_string();
                let not_after = cert.validity().not_after.to_string();
                let serial = cert.serial.to_string();
                Ok(ActionOutput::new(format!("subject: {subject}\nissuer: {issuer}\nserial: {serial}\nnot before: {not_before}\nnot after: {not_after}")))
            },
        ).kind(textbop_core::ActionKind::Inspector)),
        Box::new(SimpleAction::new(
            "ssh-key-inspect",
            "Inspect SSH Public Key",
            "Inspect SSH public key metadata and fingerprint",
            "devops",
            &["ssh", "key", "inspect"],
            |input, _| {
                let line = input.trim().lines().next().unwrap_or("").trim();
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() < 2 {
                    return Err(ActionError::new("invalid SSH public key"));
                }
                let key_type = parts[0];
                let key_b64 = parts[1];
                let key_bytes =
                    base64::Engine::decode(&base64::engine::general_purpose::STANDARD, key_b64)
                        .map_err(|e| ActionError::new(format!("invalid SSH key base64: {e}")))?;
                let fingerprint = hex::encode(sha256_of(&key_bytes));
                let comment = parts.get(2).copied().unwrap_or("");
                Ok(ActionOutput::new(format!("type: {key_type}\nfingerprint (SHA256): {fingerprint}\ncomment: {comment}\nkey bytes: {}", key_bytes.len())))
            },
        ).kind(textbop_core::ActionKind::Inspector)),
    ]
}

fn sha256_of(bytes: &[u8]) -> Vec<u8> {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(bytes);
    h.finalize().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(id: &str, input: &str, params: serde_json::Value) -> Result<String, String> {
        let actions = actions();
        let a = actions.iter().find(|a| a.id() == id).unwrap();
        a.run(input, &params).map(|o| o.text).map_err(|e| e.message)
    }

    #[test]
    fn jwt_decode_structure() {
        // header {"alg":"HS256","typ":"JWT"}, payload {"sub":"123","exp":1700000000}
        let header = URL_SAFE_NO_PAD.encode(r#"{"alg":"HS256","typ":"JWT"}"#);
        let payload = URL_SAFE_NO_PAD.encode(r#"{"sub":"123","exp":1700000000}"#);
        let jwt = format!("{header}.{payload}.sig");
        let out = run("jwt-decode", &jwt, serde_json::json!({})).unwrap();
        assert!(out.contains("HS256"));
        assert!(out.contains("expires"));
    }

    #[test]
    fn ip_validation_and_cidr() {
        assert!(run("ip-validate", "192.168.1.1", serde_json::json!({})).is_ok());
        assert!(run("ip-validate", "not-an-ip", serde_json::json!({})).is_err());
        let out = run("cidr-calc", "192.168.1.0/24", serde_json::json!({})).unwrap();
        assert!(out.contains("192.168.1.0"));
        assert_eq!(
            run(
                "cidr-contains",
                "192.168.1.5",
                serde_json::json!({"cidr": "192.168.1.0/24"})
            )
            .unwrap(),
            "true"
        );
    }

    #[test]
    fn ip_to_int() {
        assert_eq!(
            run("ip-to-int", "0.0.0.1", serde_json::json!({})).unwrap(),
            "1"
        );
    }

    #[test]
    fn k8s_secret_encode_decode_roundtrip() {
        let actions = actions();
        let find = |id: &str| actions.iter().find(|a| a.id() == id).unwrap();
        let encoded = find("k8s-secret-encode")
            .run("password=s3cr", &serde_json::json!({}))
            .unwrap()
            .text;
        // Kubernetes uses padded standard base64.
        assert!(encoded.contains("password: czNjcg=="));
        let decoded = find("k8s-secret-decode")
            .run(&encoded, &serde_json::json!({}))
            .unwrap();
        assert!(decoded.text.contains("password=s3cr"));
    }

    #[test]
    fn k8s_secret_decode_warns_on_undecodable() {
        let actions = actions();
        let a = actions
            .iter()
            .find(|a| a.id() == "k8s-secret-decode")
            .unwrap();
        let out = a
            .run("password: not-base64!!", &serde_json::json!({}))
            .unwrap();
        assert!(!out.warnings.is_empty());
    }
}
