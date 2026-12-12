/// The ledger location for a receiving outlet or store.
///
/// A key that already starts with `store:` or `outlet:` is used as-is; any
/// other key is treated as an outlet.
pub(crate) fn location(outlet_key: &str) -> String {
    if outlet_key.starts_with("store:") || outlet_key.starts_with("outlet:") {
        outlet_key.to_owned()
    } else {
        format!("outlet:{outlet_key}")
    }
}
