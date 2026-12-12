use crate::error::{SirsakError, SirsakResult};

const MAX_KEY_BYTES: usize = 150;

pub(crate) fn normalize_key(value: &str) -> SirsakResult<String> {
    let key = value.trim();

    if key.is_empty() || key.len() > MAX_KEY_BYTES || key.chars().any(char::is_whitespace) {
        return Err(SirsakError::InvalidKey { key: value.to_owned() });
    }

    Ok(key.to_owned())
}
