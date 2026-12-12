use crate::error::{SirsakError, SirsakResult};

pub(crate) fn amount(value: i64) -> SirsakResult<i64> {
    if value <= 0 {
        return Err(SirsakError::InvalidAmount(value));
    }

    Ok(value)
}
