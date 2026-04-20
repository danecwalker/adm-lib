use crate::rs485::Rs485Error;

/// Configuration for an RS485 Modbus RTU connection.
#[derive(Debug, Clone)]
pub struct Rs485Config {
    /// Serial port path, e.g. "/dev/ttyUSB0".
    pub port: String,
    /// Baud rate, e.g. 9600.
    pub baud_rate: u32,
    /// Modbus slave ID (1-247).
    pub slave_id: u8,
}

impl Rs485Config {
    /// Validate the configuration, returning an error if any field is out of range.
    pub fn validate(&self) -> Result<(), Rs485Error> {
        if self.slave_id == 0 || self.slave_id > 247 {
            return Err(Rs485Error::InvalidSlaveId(self.slave_id));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_config() {
        let config = Rs485Config {
            port: "/dev/ttyUSB0".into(),
            baud_rate: 9600,
            slave_id: 1,
        };
        assert!(config.validate().is_ok());
    }

    #[test]
    fn slave_id_zero_is_invalid() {
        let config = Rs485Config {
            port: "/dev/ttyUSB0".into(),
            baud_rate: 9600,
            slave_id: 0,
        };
        assert!(config.validate().is_err());
    }

    #[test]
    fn slave_id_248_is_invalid() {
        let config = Rs485Config {
            port: "/dev/ttyUSB0".into(),
            baud_rate: 9600,
            slave_id: 248,
        };
        assert!(config.validate().is_err());
    }

    #[test]
    fn slave_id_247_is_valid() {
        let config = Rs485Config {
            port: "/dev/ttyUSB0".into(),
            baud_rate: 9600,
            slave_id: 247,
        };
        assert!(config.validate().is_ok());
    }
}
