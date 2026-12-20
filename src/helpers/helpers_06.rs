pub(crate) enum LocationDescription {
    Absolute(String, i64, i64),
    Relative(String, i64, i64),
}
