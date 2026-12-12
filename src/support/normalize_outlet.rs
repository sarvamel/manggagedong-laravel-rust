use crate::error::{ManggaError, ManggaResult};

const MAX_OUTLET_BYTES: usize = 191;

pub(crate) fn normalize_outlet(value: &str) -> ManggaResult<String> {
    let key = value.trim();

    if key.is_empty() || key.len() > MAX_OUTLET_BYTES || key.chars().any(char::is_whitespace) {
        return Err(ManggaError::InvalidOutlet { key: value.to_owned() });
    }

    Ok(key.to_owned())
}
