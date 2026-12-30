fn borrowed_text(
    tag: &sunset_core::nbt::Tag,
    original: impl FnOnce(&sunset_core::nbt::Tag) -> serde_json::Value,
) -> serde_json::Value {
    original(tag)
}
