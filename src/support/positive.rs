use crate::error::{SirsakError, SirsakResult};

pub(crate) fn positive(quantity: i64) -> SirsakResult<i64> {
    if quantity <= 0 {
        return Err(SirsakError::InvalidQuantity(quantity));
    }

    Ok(quantity)
}
