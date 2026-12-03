use sha3::{Digest, Keccak256};
use textbop_core::{Action, ActionError, ActionOutput, ParamSpec, ParamType};

use super::SimpleAction;

fn keccak256(data: &[u8]) -> [u8; 32] {
    let mut h = Keccak256::new();
    h.update(data);
    h.finalize().into()
}

fn eth_checksum(addr: &str) -> String {
    let hex_part = addr.strip_prefix("0x").unwrap_or(addr).to_lowercase();
    let hash = keccak256(hex_part.as_bytes());
    let mut out = String::from("0x");
    for (i, c) in hex_part.chars().enumerate() {
        let h = hash[i / 2];
        let nibble = if i % 2 == 0 { h >> 4 } else { h & 0x0f };
        if nibble >= 8 {
            out.push(c.to_ascii_uppercase());
        } else {
            out.push(c);
        }
    }
    out
}

pub fn actions() -> Vec<Box<dyn Action>> {
    vec![
        Box::new(SimpleAction::new(
            "sol-to-lamports",
            "SOL to Lamports",
            "Convert SOL to lamports (1 SOL = 1e9 lamports)",
            "blockchain",
            &["solana", "sol", "lamports"],
            |input, _| {
                // Use integer arithmetic: parse as decimal string to avoid float error.
                let s = input.trim();
                let (whole, frac) = s.split_once('.').unwrap_or((s, ""));
                let whole: u64 = whole
                    .parse()
                    .map_err(|_| ActionError::new("invalid SOL amount"))?;
                let frac = frac.chars().take(9).collect::<String>();
                let frac_padded = format!("{:<9}", frac).replace(' ', "0");
                let frac_val: u64 = if frac_padded.is_empty() {
                    0
                } else {
                    frac_padded
                        .parse()
                        .map_err(|_| ActionError::new("invalid SOL amount"))?
                };
                let lamports = whole.saturating_mul(1_000_000_000).saturating_add(frac_val);
                Ok(ActionOutput::new(lamports.to_string()))
            },
        )),
        Box::new(SimpleAction::new(
            "lamports-to-sol",
            "Lamports to SOL",
            "Convert lamports to SOL",
            "blockchain",
            &["solana", "sol", "lamports"],
            |input, _| {
                let lamports: u64 = input
                    .trim()
                    .parse()
                    .map_err(|_| ActionError::new("invalid lamports amount"))?;
                let whole = lamports / 1_000_000_000;
                let frac = lamports % 1_000_000_000;
                let frac_str = format!("{:09}", frac).trim_end_matches('0').to_string();
                let out = if frac_str.is_empty() {
                    format!("{whole}")
                } else {
                    format!("{whole}.{frac_str}")
                };
                Ok(ActionOutput::new(out))
            },
        )),
        Box::new(
            SimpleAction::new(
                "solana-pubkey-validate",
                "Validate Solana Public Key",
                "Validate Solana Base58 public key encoding and decoded length",
                "blockchain",
                &["solana", "pubkey", "validate"],
                |input, _| {
                    let bytes = bs58::decode(input.trim())
                        .into_vec()
                        .map_err(|e| ActionError::new(format!("invalid Base58: {e}")))?;
                    if bytes.len() != 32 {
                        return Err(ActionError::new(format!(
                            "invalid Solana public key: expected 32 bytes, got {}",
                            bytes.len()
                        )));
                    }
                    Ok(ActionOutput::new(input)
                        .with_info(format!("valid Solana public key ({} bytes)", bytes.len())))
                },
            )
            .kind(textbop_core::ActionKind::Validator),
        ),
        Box::new(SimpleAction::new(
            "solana-pubkey-to-hex",
            "Solana Pubkey to Hex",
            "Convert Solana Base58 public key to hex",
            "blockchain",
            &["solana", "pubkey", "hex"],
            |input, _| {
                let bytes = bs58::decode(input.trim())
                    .into_vec()
                    .map_err(|e| ActionError::new(format!("invalid Base58: {e}")))?;
                Ok(ActionOutput::new(hex::encode(bytes)))
            },
        )),
        Box::new(SimpleAction::new(
            "solana-hex-to-pubkey",
            "Solana Hex to Pubkey",
            "Convert hex public key to Base58",
            "blockchain",
            &["solana", "pubkey", "base58"],
            |input, _| {
                let bytes = hex::decode(input.trim())
                    .map_err(|e| ActionError::new(format!("invalid hex: {e}")))?;
                Ok(ActionOutput::new(bs58::encode(bytes).into_string()))
            },
        )),
        Box::new(
            SimpleAction::new(
                "eth-address-validate",
                "Validate Ethereum Address",
                "Validate Ethereum address format",
                "blockchain",
                &["ethereum", "address", "validate"],
                |input, _| {
                    let addr = input.trim();
                    if addr.len() != 42 || !addr.starts_with("0x") {
                        return Err(ActionError::new(
                            "invalid Ethereum address: expected 0x + 40 hex chars",
                        ));
                    }
                    if !addr[2..].chars().all(|c| c.is_ascii_hexdigit()) {
                        return Err(ActionError::new(
                            "invalid Ethereum address: non-hex characters",
                        ));
                    }
                    Ok(ActionOutput::new(input).with_info("valid Ethereum address"))
                },
            )
            .kind(textbop_core::ActionKind::Validator),
        ),
        Box::new(SimpleAction::new(
            "eth-checksum",
            "Ethereum Checksum",
            "Convert Ethereum address to checksum format",
            "blockchain",
            &["ethereum", "checksum"],
            |input, _| {
                let addr = input.trim();
                if addr.len() != 42 || !addr.starts_with("0x") {
                    return Err(ActionError::new(
                        "invalid Ethereum address: expected 0x + 40 hex chars",
                    ));
                }
                if !addr[2..].chars().all(|c| c.is_ascii_hexdigit()) {
                    return Err(ActionError::new(
                        "invalid Ethereum address: non-hex characters",
                    ));
                }
                Ok(ActionOutput::new(eth_checksum(addr)))
            },
        )),
        Box::new(
            SimpleAction::new(
                "eth-units",
                "ETH Unit Conversion",
                "Convert between wei, gwei and ETH (param: from, to)",
                "blockchain",
                &["ethereum", "wei", "gwei", "eth"],
                |input, params| {
                    let from = params.get("from").and_then(|v| v.as_str()).unwrap_or("eth");
                    let to = params.get("to").and_then(|v| v.as_str()).unwrap_or("wei");
                    let s = input.trim();
                    let (whole, frac) = s.split_once('.').unwrap_or((s, ""));
                    let whole: u128 = whole
                        .parse()
                        .map_err(|_| ActionError::new("invalid number"))?;
                    let frac = frac.chars().take(18).collect::<String>();
                    let frac_padded = format!("{:<18}", frac).replace(' ', "0");
                    let frac_val: u128 = if frac_padded.is_empty() {
                        0
                    } else {
                        frac_padded
                            .parse()
                            .map_err(|_| ActionError::new("invalid number"))?
                    };
                    let wei = match from {
                        "eth" => whole * 1_000_000_000_000_000_000u128 + frac_val,
                        "gwei" => whole * 1_000_000_000u128 + frac_val / 1_000_000_000u128,
                        "wei" => whole,
                        _ => return Err(ActionError::new(format!("unknown unit: {from}"))),
                    };
                    let out = match to {
                        "eth" => {
                            let w = wei / 1_000_000_000_000_000_000u128;
                            let f = wei % 1_000_000_000_000_000_000u128;
                            let f_str = format!("{:018}", f).trim_end_matches('0').to_string();
                            if f_str.is_empty() {
                                format!("{w}")
                            } else {
                                format!("{w}.{f_str}")
                            }
                        }
                        "gwei" => {
                            let w = wei / 1_000_000_000u128;
                            let f = wei % 1_000_000_000u128;
                            let f_str = format!("{:09}", f).trim_end_matches('0').to_string();
                            if f_str.is_empty() {
                                format!("{w}")
                            } else {
                                format!("{w}.{f_str}")
                            }
                        }
                        "wei" => wei.to_string(),
                        _ => return Err(ActionError::new(format!("unknown unit: {to}"))),
                    };
                    Ok(ActionOutput::new(out))
                },
            )
            .params(vec![
                ParamSpec {
                    name: "from",
                    label: "From unit",
                    description: "Source unit",
                    ty: ParamType::Enum(vec!["eth".into(), "gwei".into(), "wei".into()]),
                    default: Some(serde_json::json!("eth")),
                    required: false,
                    min: None,
                    max: None,
                    sensitive: false,
                },
                ParamSpec {
                    name: "to",
                    label: "To unit",
                    description: "Target unit",
                    ty: ParamType::Enum(vec!["eth".into(), "gwei".into(), "wei".into()]),
                    default: Some(serde_json::json!("wei")),
                    required: false,
                    min: None,
                    max: None,
                    sensitive: false,
                },
            ]),
        ),
        Box::new(
            SimpleAction::new(
                "dec-hex-bin",
                "Decimal/Hex/Binary Conversion",
                "Convert a number between decimal, hex and binary (param: from, to)",
                "blockchain",
                &["decimal", "hex", "binary", "convert"],
                |input, params| {
                    let from = params.get("from").and_then(|v| v.as_str()).unwrap_or("dec");
                    let to = params.get("to").and_then(|v| v.as_str()).unwrap_or("hex");
                    let s = input.trim();
                    let n: u128 = match from {
                        "dec" => s
                            .parse()
                            .map_err(|_| ActionError::new("invalid decimal number"))?,
                        "hex" => u128::from_str_radix(s.trim_start_matches("0x"), 16)
                            .map_err(|_| ActionError::new("invalid hex number"))?,
                        "bin" => u128::from_str_radix(s.trim_start_matches("0b"), 2)
                            .map_err(|_| ActionError::new("invalid binary number"))?,
                        _ => return Err(ActionError::new(format!("unknown unit: {from}"))),
                    };
                    let out = match to {
                        "dec" => n.to_string(),
                        "hex" => format!("{n:x}"),
                        "bin" => format!("{n:b}"),
                        _ => return Err(ActionError::new(format!("unknown unit: {to}"))),
                    };
                    Ok(ActionOutput::new(out))
                },
            )
            .params(vec![
                ParamSpec {
                    name: "from",
                    label: "From base",
                    description: "Source base",
                    ty: ParamType::Enum(vec!["dec".into(), "hex".into(), "bin".into()]),
                    default: Some(serde_json::json!("dec")),
                    required: false,
                    min: None,
                    max: None,
                    sensitive: false,
                },
                ParamSpec {
                    name: "to",
                    label: "To base",
                    description: "Target base",
                    ty: ParamType::Enum(vec!["dec".into(), "hex".into(), "bin".into()]),
                    default: Some(serde_json::json!("hex")),
                    required: false,
                    min: None,
                    max: None,
                    sensitive: false,
                },
            ]),
        ),
    ]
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
    fn sol_lamports_roundtrip() {
        assert_eq!(
            run("sol-to-lamports", "1.5", serde_json::json!({})).unwrap(),
            "1500000000"
        );
        assert_eq!(
            run("lamports-to-sol", "1500000000", serde_json::json!({})).unwrap(),
            "1.5"
        );
    }

    #[test]
    fn eth_checksum_known() {
        // Known checksummed address
        let out = run(
            "eth-checksum",
            "0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed",
            serde_json::json!({}),
        )
        .unwrap();
        assert_eq!(out, "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed");
    }

    #[test]
    fn eth_units_integer_math() {
        assert_eq!(
            run(
                "eth-units",
                "1.5",
                serde_json::json!({"from": "eth", "to": "wei"})
            )
            .unwrap(),
            "1500000000000000000"
        );
        assert_eq!(
            run(
                "eth-units",
                "1500000000",
                serde_json::json!({"from": "gwei", "to": "eth"})
            )
            .unwrap(),
            "1.5"
        );
        assert_eq!(
            run(
                "eth-units",
                "1.5",
                serde_json::json!({"from": "eth", "to": "gwei"})
            )
            .unwrap(),
            "1500000000"
        );
    }

    #[test]
    fn dec_hex_bin() {
        assert_eq!(
            run(
                "dec-hex-bin",
                "255",
                serde_json::json!({"from": "dec", "to": "hex"})
            )
            .unwrap(),
            "ff"
        );
        assert_eq!(
            run(
                "dec-hex-bin",
                "ff",
                serde_json::json!({"from": "hex", "to": "bin"})
            )
            .unwrap(),
            "11111111"
        );
    }
}
