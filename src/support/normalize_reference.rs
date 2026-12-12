use crate::error::{ManggaError, ManggaResult};

const MAX_REFERENCE_BYTES: usize = 255;

pub(crate) fn normalize_reference(value: Option<&str>) -> ManggaResult<Option<String>> {
    let Some(value) = value else {
        return Ok(None);
    };
    let reference = value.trim();

    if reference.is_empty() {
        return Ok(None);
    }

    if reference.len() > MAX_REFERENCE_BYTES {
        return Err(ManggaError::InvalidKey {
            key: reference.to_owned(),
        });
    }

    Ok(Some(reference.to_owned()))
}
