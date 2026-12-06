//! Dependency-free property tests: random JSON/YAML/TOML values must survive
//! format/minify/sort round-trips unchanged.

use textbop_actions::all_actions;
use textbop_core::Params;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

fn gen_json(rng: &mut Rng, depth: usize) -> serde_json::Value {
    if depth == 0 {
        return match rng.below(4) {
            0 => serde_json::Value::Null,
            1 => serde_json::Value::Bool(rng.below(2) == 0),
            2 => serde_json::json!(rng.below(1000)),
            _ => serde_json::Value::String(format!("s{}", rng.below(100))),
        };
    }
    match rng.below(3) {
        0 => {
            let n = rng.below(4);
            serde_json::Value::Array((0..n).map(|_| gen_json(rng, depth - 1)).collect())
        }
        1 => {
            let n = rng.below(4);
            let mut map = serde_json::Map::new();
            for i in 0..n {
                map.insert(format!("k{i}"), gen_json(rng, depth - 1));
            }
            serde_json::Value::Object(map)
        }
        _ => serde_json::Value::String(format!("s{}", rng.below(100))),
    }
}

fn run(id: &str, input: &str) -> Result<String, String> {
    let actions = all_actions();
    let a = actions.iter().find(|a| a.id() == id).unwrap();
    a.run(input, &Params::Object(serde_json::Map::new()))
        .map(|o| o.text)
        .map_err(|e| e.message)
}

#[test]
fn json_format_minify_roundtrip() {
    let mut rng = Rng(0x12345678);
    for _ in 0..200 {
        let v = gen_json(&mut rng, 4);
        let input = serde_json::to_string(&v).unwrap();
        let formatted = run("json-format", &input).unwrap();
        let minified = run("json-minify", &input).unwrap();
        let v2: serde_json::Value = serde_json::from_str(&formatted).unwrap();
        let v3: serde_json::Value = serde_json::from_str(&minified).unwrap();
        assert_eq!(v, v2);
        assert_eq!(v, v3);
    }
}

#[test]
fn json_sort_keys_idempotent() {
    let mut rng = Rng(0xabcdef01);
    for _ in 0..200 {
        let v = gen_json(&mut rng, 4);
        let input = serde_json::to_string(&v).unwrap();
        let once = run("json-sort-keys", &input).unwrap();
        let twice = run("json-sort-keys", &once).unwrap();
        assert_eq!(once, twice);
    }
}

#[test]
fn yaml_format_roundtrip() {
    let mut rng = Rng(0xdeadbeef);
    for _ in 0..100 {
        let v = gen_json(&mut rng, 3);
        let yaml = serde_yaml::to_string(&v).unwrap();
        let out = run("yaml-format", &yaml).unwrap();
        let v2: serde_yaml::Value = serde_yaml::from_str(&out).unwrap();
        let v3: serde_yaml::Value = serde_yaml::from_str(&yaml).unwrap();
        assert_eq!(v2, v3);
    }
}

#[test]
fn toml_format_roundtrip() {
    let mut rng = Rng(0x0badf00d);
    for _ in 0..100 {
        // TOML only supports flat-ish tables; keep to scalars + one level.
        let mut map = serde_json::Map::new();
        for i in 0..rng.below(4) {
            map.insert(format!("k{i}"), serde_json::json!(rng.below(100)));
        }
        let v = serde_json::Value::Object(map);
        let toml_str = toml::to_string_pretty(&v).unwrap();
        let out = run("toml-format", &toml_str).unwrap();
        let v2: toml::Value = out.parse().unwrap();
        let v3: toml::Value = toml_str.parse().unwrap();
        assert_eq!(v2, v3);
    }
}
