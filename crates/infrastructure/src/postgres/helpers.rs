use serde_json::Value;
use sha2::{Digest, Sha256};

use application::StorageError;

pub(super) fn row_key(value: Option<&str>, index: usize) -> String {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| format!("row-{index}"))
}

pub(super) fn content_hash(value: &Value) -> Result<String, StorageError> {
    let bytes = serde_json::to_vec(value)
        .map_err(|error| StorageError::new(format!("failed to hash JSON payload: {error}")))?;
    let digest = Sha256::digest(bytes);
    Ok(digest.iter().map(|byte| format!("{byte:02x}")).collect())
}

pub(super) fn is_placeholder(value: &str) -> bool {
    matches!(
        value.to_ascii_lowercase().as_str(),
        "no definido" | "no adjudicado" | "no aplica" | "n/a" | "null" | "0"
    )
}

#[cfg(test)]
mod tests {
    use super::{content_hash, row_key};
    use serde_json::json;

    #[test]
    fn hashes_equal_json_payloads_deterministically() {
        let left = content_hash(&json!({"process": "P-1"})).expect("hash should succeed");
        let right = content_hash(&json!({"process": "P-1"})).expect("hash should succeed");
        assert_eq!(left, right);
        assert_eq!(left.len(), 64);
    }

    #[test]
    fn uses_stable_fallback_keys_for_missing_identifiers() {
        assert_eq!(row_key(Some(" P-1 "), 3), "P-1");
        assert_eq!(row_key(None, 3), "row-3");
    }
}
