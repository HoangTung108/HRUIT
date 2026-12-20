#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogLevel {
    Trace,
    Info,
    Warn,
    Error,
}
pub fn log(level: LogLevel, message: impl AsRef<str>) {
    eprintln!("[hruit/{level:?}] {}", message.as_ref());
}
pub fn info(message: impl AsRef<str>) {
    log(LogLevel::Info, message);
}
pub fn warn(message: impl AsRef<str>) {
    log(LogLevel::Warn, message);
}
pub fn error(message: impl AsRef<str>) {
    log(LogLevel::Error, message);
}
