use crate::error::{ManggaError, ManggaResult};

pub(crate) fn positive(quantity: i64) -> ManggaResult<i64> {
    if quantity <= 0 {
        return Err(ManggaError::InvalidQuantity(quantity));
    }

    Ok(quantity)
}
