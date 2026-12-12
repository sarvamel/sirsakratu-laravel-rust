use crate::error::{SirsakError, SirsakResult};

const MAX_OUTLET_BYTES: usize = 191;

pub(crate) fn normalize_outlet(value: &str) -> SirsakResult<String> {
    let key = value.trim();

    if key.is_empty() || key.len() > MAX_OUTLET_BYTES || key.chars().any(char::is_whitespace) {
        return Err(SirsakError::InvalidKey { key: value.to_owned() });
    }

    Ok(key.to_owned())
}
