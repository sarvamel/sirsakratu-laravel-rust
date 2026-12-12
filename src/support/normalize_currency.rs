use dukupalembang_laravel::Currency;

use crate::error::{SirsakError, SirsakResult};

pub(crate) fn normalize_currency(value: &str) -> SirsakResult<String> {
    let currency = Currency::new(value.trim(), 0).map_err(|error| SirsakError::InvalidCurrency {
        currency: value.to_owned(),
        reason: error.to_string(),
    })?;

    Ok(currency.code().to_owned())
}
