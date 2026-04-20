use thiserror::Error;

#[derive(Debug, Error)]
pub enum Rs485Error {
    #[error("serial port error: {0}")]
    Serial(String),

    #[error("modbus error: {0}")]
    Modbus(String),

    #[error("invalid slave ID: {0} (must be 1-247)")]
    InvalidSlaveId(u8),

    #[error("invalid register address: {0}")]
    InvalidAddress(u16),

    #[error("register conversion error: {0}")]
    RegisterConversion(String),
}
