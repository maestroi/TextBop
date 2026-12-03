use sha1::Sha1;
use sha2::{Digest, Sha256, Sha512};
use sha3::{Keccak256, Sha3_256};
use textbop_core::{Action, ActionOutput};

use super::SimpleAction;

fn hex_digest(d: &[u8]) -> String {
    hex::encode(d)
}

pub fn actions() -> Vec<Box<dyn Action>> {
    vec![
        Box::new(SimpleAction::new(
            "md5",
            "MD5 Hash",
            "MD5 hash (NOT for security)",
            "hashing",
            &["md5", "hash"],
            |input, _| {
                let d = md5::compute(input.as_bytes());
                Ok(ActionOutput::new(hex_digest(&d.0)).with_warning(
                    "MD5 is not suitable for security-sensitive integrity or password storage",
                ))
            },
        )),
        Box::new(SimpleAction::new(
            "sha1",
            "SHA1 Hash",
            "SHA1 hash (NOT for security)",
            "hashing",
            &["sha1", "hash"],
            |input, _| {
                let mut h = Sha1::new();
                h.update(input.as_bytes());
                Ok(ActionOutput::new(hex_digest(&h.finalize())).with_warning(
                    "SHA1 is not suitable for security-sensitive integrity or password storage",
                ))
            },
        )),
        Box::new(SimpleAction::new(
            "sha256",
            "SHA256 Hash",
            "SHA256 hash",
            "hashing",
            &["sha256", "hash"],
            |input, _| {
                let mut h = Sha256::new();
                h.update(input.as_bytes());
                Ok(ActionOutput::new(hex_digest(&h.finalize())))
            },
        )),
        Box::new(SimpleAction::new(
            "sha512",
            "SHA512 Hash",
            "SHA512 hash",
            "hashing",
            &["sha512", "hash"],
            |input, _| {
                let mut h = Sha512::new();
                h.update(input.as_bytes());
                Ok(ActionOutput::new(hex_digest(&h.finalize())))
            },
        )),
        Box::new(SimpleAction::new(
            "sha3-256",
            "SHA3-256 Hash",
            "SHA3-256 hash",
            "hashing",
            &["sha3", "hash"],
            |input, _| {
                let mut h = Sha3_256::new();
                h.update(input.as_bytes());
                Ok(ActionOutput::new(hex_digest(&h.finalize())))
            },
        )),
        Box::new(SimpleAction::new(
            "keccak256",
            "Keccak256 Hash",
            "Keccak256 hash (Ethereum)",
            "hashing",
            &["keccak", "hash", "ethereum"],
            |input, _| {
                let mut h = Keccak256::new();
                h.update(input.as_bytes());
                Ok(ActionOutput::new(hex_digest(&h.finalize())))
            },
        )),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(id: &str, input: &str) -> Result<String, String> {
        let actions = actions();
        let a = actions.iter().find(|a| a.id() == id).unwrap();
        a.run(input, &serde_json::json!({}))
            .map(|o| o.text)
            .map_err(|e| e.message)
    }

    #[test]
    fn known_vectors() {
        assert_eq!(
            run("md5", "hello").unwrap(),
            "5d41402abc4b2a76b9719d911017c592"
        );
        assert_eq!(
            run("sha1", "hello").unwrap(),
            "aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d"
        );
        assert_eq!(
            run("sha256", "hello").unwrap(),
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
    }

    #[test]
    fn md5_warns() {
        let actions = actions();
        let a = actions.iter().find(|a| a.id() == "md5").unwrap();
        let out = a.run("x", &serde_json::json!({})).unwrap();
        assert!(!out.warnings.is_empty());
    }
}
