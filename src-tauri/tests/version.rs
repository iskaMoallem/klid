use serde_json::Value;

const PACKAGE_JSON: &str = include_str!("../../package.json");
const TAURI_CONFIG: &str = include_str!("../tauri.conf.json");

fn field<'a>(json: &'a Value, name: &str) -> Option<&'a str> {
    json.get(name).and_then(Value::as_str)
}

#[test]
fn cargo_and_package_json_have_the_same_version() {
    let package: Value = serde_json::from_str(PACKAGE_JSON).unwrap();
    assert_eq!(field(&package, "version"), Some(env!("CARGO_PKG_VERSION")));
}

#[test]
fn tauri_takes_its_version_from_package_json() {
    let config: Value = serde_json::from_str(TAURI_CONFIG).unwrap();
    assert_eq!(field(&config, "version"), Some("../package.json"));
}
