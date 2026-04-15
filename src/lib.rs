pub fn hello() -> String {
    "hello".to_string()
}

#[cfg(feature = "extra")]
pub fn with_extra() -> String {
    use chrono::Utc;
    format!("hello at {}", Utc::now())
}
