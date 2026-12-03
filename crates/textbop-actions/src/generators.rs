use rand::Rng;
use textbop_core::{Action, ActionOutput, ParamSpec, ParamType};

use super::SimpleAction;

const PASSWORD_CHARS: &[u8] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!@#$%^&*()-_=+[]{}|;:,.<>?/";

pub fn actions() -> Vec<Box<dyn Action>> {
    vec![
        Box::new(SimpleAction::new(
            "uuid-v4",
            "UUID v4",
            "Generate a random UUID v4",
            "generators",
            &["uuid", "random"],
            |_, _| Ok(ActionOutput::new(uuid::Uuid::new_v4().to_string())),
        )),
        Box::new(
            SimpleAction::new(
                "random-password",
                "Random Password",
                "Generate a cryptographically secure random password",
                "generators",
                &["password", "random"],
                |_, params| {
                    let len = params.get("length").and_then(|v| v.as_u64()).unwrap_or(24) as usize;
                    let len = len.clamp(8, 256);
                    let mut rng = rand::thread_rng();
                    let pw: String = (0..len)
                        .map(|_| PASSWORD_CHARS[rng.gen_range(0..PASSWORD_CHARS.len())] as char)
                        .collect();
                    Ok(ActionOutput::new(pw))
                },
            )
            .params(vec![ParamSpec {
                name: "length",
                label: "Length",
                description: "Password length (8-256)",
                ty: ParamType::Int,
                default: Some(serde_json::json!(24)),
                required: false,
                min: Some(8.0),
                max: Some(256.0),
                sensitive: true,
            }]),
        ),
        Box::new(
            SimpleAction::new(
                "random-hex",
                "Random Hex",
                "Generate a random hex string",
                "generators",
                &["hex", "random"],
                |_, params| {
                    let bytes = params.get("bytes").and_then(|v| v.as_u64()).unwrap_or(16) as usize;
                    let bytes = bytes.clamp(1, 1024);
                    let mut rng = rand::thread_rng();
                    let mut buf = vec![0u8; bytes];
                    rng.fill(&mut buf[..]);
                    Ok(ActionOutput::new(hex::encode(buf)))
                },
            )
            .params(vec![ParamSpec {
                name: "bytes",
                label: "Bytes",
                description: "Number of random bytes (1-1024)",
                ty: ParamType::Int,
                default: Some(serde_json::json!(16)),
                required: false,
                min: Some(1.0),
                max: Some(1024.0),
                sensitive: false,
            }]),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uuid_format() {
        let actions = actions();
        let a = actions.iter().find(|a| a.id() == "uuid-v4").unwrap();
        let out = a.run("", &serde_json::json!({})).unwrap();
        assert_eq!(out.text.len(), 36);
        assert_eq!(out.text.chars().filter(|c| *c == '-').count(), 4);
    }

    #[test]
    fn password_length() {
        let actions = actions();
        let a = actions
            .iter()
            .find(|a| a.id() == "random-password")
            .unwrap();
        let out = a.run("", &serde_json::json!({"length": 32})).unwrap();
        assert_eq!(out.text.len(), 32);
    }
}
