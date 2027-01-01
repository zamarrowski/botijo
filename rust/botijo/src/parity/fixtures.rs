//! What the web version draws, written by `scripts/rust/fixtures.ts`, and how
//! to compare it with what this one does.

use serde_json::Value;

/// The entries of a file that the web version wrote.
pub(crate) fn fixtures(name: &str) -> Vec<Value> {
    let path = format!("{}/tests/fixtures/{name}.json", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));

    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// The first place where two values differ by more than a rounding error.
pub(crate) fn difference(ours: &Value, theirs: &Value, tolerance: f64) -> Option<String> {
    match (ours, theirs) {
        (Value::Number(ours), Value::Number(theirs)) => {
            let (ours, theirs) = (ours.as_f64()?, theirs.as_f64()?);

            ((ours - theirs).abs() > tolerance).then(|| format!(": {ours} is not {theirs}"))
        }
        (Value::Array(ours), Value::Array(theirs)) if ours.len() == theirs.len() => {
            ours.iter().zip(theirs).enumerate().find_map(|(index, (ours, theirs))| {
                difference(ours, theirs, tolerance).map(|rest| format!("[{index}]{rest}"))
            })
        }
        (Value::Object(_), Value::Object(theirs)) => theirs.iter().find_map(|(key, theirs)| {
            difference(&ours[key], theirs, tolerance).map(|rest| format!(".{key}{rest}"))
        }),
        _ => (ours != theirs).then(|| format!(": {ours} is not {theirs}")),
    }
}

/// Fails with the first difference, if there is any.
#[track_caller]
pub(crate) fn assert_alike(ours: &Value, theirs: &Value, tolerance: f64, what: &str) {
    if let Some(difference) = difference(ours, theirs, tolerance) {
        panic!("{what}{difference}");
    }
}
