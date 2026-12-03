use base64::{
    engine::general_purpose::{STANDARD, URL_SAFE},
    Engine,
};
use textbop_core::{Action, ActionError, ActionOutput};

use super::SimpleAction;

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn html_unescape(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

pub fn actions() -> Vec<Box<dyn Action>> {
    vec![
        Box::new(SimpleAction::new(
            "base64-encode",
            "Base64 Encode",
            "Encode text as Base64",
            "encoding",
            &["base64", "encode"],
            |input, _| Ok(ActionOutput::new(STANDARD.encode(input.as_bytes()))),
        )),
        Box::new(SimpleAction::new(
            "base64-decode",
            "Base64 Decode",
            "Decode Base64 text",
            "encoding",
            &["base64", "decode"],
            |input, _| {
                let bytes = STANDARD
                    .decode(input.trim())
                    .map_err(|e| ActionError::new(format!("invalid Base64: {e}")))?;
                String::from_utf8(bytes)
                    .map_err(|_| ActionError::new("decoded bytes are not valid UTF-8"))
                    .map(ActionOutput::new)
            },
        )),
        Box::new(SimpleAction::new(
            "base64url-encode",
            "Base64 URL Encode",
            "Encode text as URL-safe Base64",
            "encoding",
            &["base64", "url", "encode"],
            |input, _| Ok(ActionOutput::new(URL_SAFE.encode(input.as_bytes()))),
        )),
        Box::new(SimpleAction::new(
            "base64url-decode",
            "Base64 URL Decode",
            "Decode URL-safe Base64",
            "encoding",
            &["base64", "url", "decode"],
            |input, _| {
                let bytes = URL_SAFE
                    .decode(input.trim())
                    .map_err(|e| ActionError::new(format!("invalid Base64 URL: {e}")))?;
                String::from_utf8(bytes)
                    .map_err(|_| ActionError::new("decoded bytes are not valid UTF-8"))
                    .map(ActionOutput::new)
            },
        )),
        Box::new(SimpleAction::new(
            "base58-encode",
            "Base58 Encode",
            "Encode text as Base58",
            "encoding",
            &["base58", "encode"],
            |input, _| {
                Ok(ActionOutput::new(
                    bs58::encode(input.as_bytes()).into_string(),
                ))
            },
        )),
        Box::new(SimpleAction::new(
            "base58-decode",
            "Base58 Decode",
            "Decode Base58 text",
            "encoding",
            &["base58", "decode"],
            |input, _| {
                let bytes = bs58::decode(input.trim())
                    .into_vec()
                    .map_err(|e| ActionError::new(format!("invalid Base58: {e}")))?;
                String::from_utf8(bytes)
                    .map_err(|_| ActionError::new("decoded bytes are not valid UTF-8"))
                    .map(ActionOutput::new)
            },
        )),
        Box::new(SimpleAction::new(
            "hex-encode",
            "Hex Encode",
            "Encode text as hex",
            "encoding",
            &["hex", "encode"],
            |input, _| Ok(ActionOutput::new(hex::encode(input.as_bytes()))),
        )),
        Box::new(SimpleAction::new(
            "hex-decode",
            "Hex Decode",
            "Decode hex text",
            "encoding",
            &["hex", "decode"],
            |input, _| {
                let bytes = hex::decode(input.trim())
                    .map_err(|e| ActionError::new(format!("invalid hex: {e}")))?;
                String::from_utf8(bytes)
                    .map_err(|_| ActionError::new("decoded bytes are not valid UTF-8"))
                    .map(ActionOutput::new)
            },
        )),
        Box::new(SimpleAction::new(
            "url-encode",
            "URL Encode",
            "Percent-encode text for URLs",
            "encoding",
            &["url", "encode", "percent"],
            |input, _| Ok(ActionOutput::new(urlencoding::encode(input).into_owned())),
        )),
        Box::new(SimpleAction::new(
            "url-decode",
            "URL Decode",
            "Percent-decode text",
            "encoding",
            &["url", "decode", "percent"],
            |input, _| {
                let decoded = urlencoding::decode(input.trim())
                    .map_err(|e| ActionError::new(format!("invalid URL encoding: {e}")))?;
                Ok(ActionOutput::new(decoded.into_owned()))
            },
        )),
        Box::new(SimpleAction::new(
            "html-encode",
            "HTML Entity Encode",
            "Encode text as HTML entities",
            "encoding",
            &["html", "entity", "encode"],
            |input, _| Ok(ActionOutput::new(html_escape(input))),
        )),
        Box::new(SimpleAction::new(
            "html-decode",
            "HTML Entity Decode",
            "Decode HTML entities",
            "encoding",
            &["html", "entity", "decode"],
            |input, _| Ok(ActionOutput::new(html_unescape(input))),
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
    fn base64_roundtrip() {
        let enc = run("base64-encode", "hello world").unwrap();
        assert_eq!(run("base64-decode", &enc).unwrap(), "hello world");
    }

    #[test]
    fn base64_decode_rejects_garbage() {
        assert!(run("base64-decode", "!!!not-base64!!!").is_err());
    }

    #[test]
    fn base58_roundtrip() {
        let enc = run("base58-encode", "hello").unwrap();
        assert_eq!(run("base58-decode", &enc).unwrap(), "hello");
    }

    #[test]
    fn hex_roundtrip() {
        let enc = run("hex-encode", "hi").unwrap();
        assert_eq!(enc, "6869");
        assert_eq!(run("hex-decode", &enc).unwrap(), "hi");
    }

    #[test]
    fn url_roundtrip() {
        let enc = run("url-encode", "a b&c=d").unwrap();
        assert_eq!(run("url-decode", &enc).unwrap(), "a b&c=d");
    }

    #[test]
    fn html_roundtrip() {
        let enc = run("html-encode", "<a href=\"x\">&'</a>").unwrap();
        assert_eq!(run("html-decode", &enc).unwrap(), "<a href=\"x\">&'</a>");
    }
}
