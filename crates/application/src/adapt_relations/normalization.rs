use domain::OcdsValue;

use crate::adapt_process::AdapterError;

pub(super) fn clean(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| {
        !value.is_empty()
            && !matches!(
                value.to_ascii_lowercase().as_str(),
                "no definido"
                    | "no adjudicado"
                    | "no aplica"
                    | "no disponible"
                    | "confidencial"
                    | "confidential"
                    | "n/a"
                    | "na"
                    | "null"
                    | "none"
                    | "0"
            )
    })
}

pub(super) fn normalize_optional_date(value: Option<&str>) -> Result<Option<String>, AdapterError> {
    let Some(value) = clean(value) else {
        return Ok(None);
    };
    if is_date_only(value) {
        return Ok(Some(format!("{value}T00:00:00.000Z")));
    }
    if let Some((_, time)) = value.split_once('T') {
        if time.ends_with('Z') || time.contains('+') || time.rfind('-').is_some() {
            return Ok(Some(value.to_owned()));
        }
        return Ok(Some(format!("{value}Z")));
    }
    Err(AdapterError::InvalidField {
        field: "related_date".to_owned(),
        value: value.to_owned(),
    })
}

fn is_date_only(value: &str) -> bool {
    value.len() == 10
        && value.as_bytes()[4] == b'-'
        && value.as_bytes()[7] == b'-'
        && value
            .bytes()
            .enumerate()
            .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
}

pub(super) fn contains_process_reference(
    value: &str,
    process_id: &str,
    portfolio_id: Option<&str>,
    process_reference: Option<&str>,
) -> bool {
    let value = value.trim();
    if value.is_empty() {
        return false;
    }
    if value.contains(process_id)
        || portfolio_id.is_some_and(|portfolio_id| value.contains(portfolio_id))
        || process_reference.is_some_and(|reference| {
            let reference = reference.trim();
            !reference.is_empty() && value.contains(reference)
        })
    {
        return true;
    }

    value
        .split(|character: char| {
            character == ',' || character == ';' || character == '|' || character.is_whitespace()
        })
        .map(str::trim)
        .filter(|reference| !reference.is_empty())
        .any(|reference| reference == process_id || portfolio_id == Some(reference))
}

pub(super) fn contains_any(value: &str, candidates: &[&str]) -> bool {
    candidates.iter().any(|term| value.contains(term))
}

pub(super) fn secop_value(amount: f64) -> OcdsValue {
    OcdsValue {
        amount,
        currency: "COP".to_owned(),
    }
}
