use std::time::Duration;

use tokio_modbus::client::Reader;
use tokio_modbus::prelude::*;
use tokio_serial::SerialStream;

use crate::rs485::{Rs485Config, Rs485Error};

const READ_TIMEOUT: Duration = Duration::from_secs(3);

/// Async Modbus RTU reader over RS485.
pub struct Rs485Reader {
    ctx: tokio_modbus::client::Context,
}

impl Rs485Reader {
    /// Open a serial port and connect to the Modbus RTU slave described by `config`.
    pub async fn new(config: Rs485Config) -> Result<Self, Rs485Error> {
        config.validate()?;

        let slave = Slave(config.slave_id);

        let builder = tokio_serial::new(&config.port, config.baud_rate);
        let port = SerialStream::open(&builder).map_err(|e| Rs485Error::Serial(e.to_string()))?;

        let ctx = rtu::attach_slave(port, slave);

        log::info!(
            "connected to {} at {} baud, slave {}",
            config.port,
            config.baud_rate,
            config.slave_id
        );

        Ok(Self { ctx })
    }

    /// Read holding registers (function code 03) starting at `address` for `count` registers.
    /// The address is the 1-based register number from the device documentation;
    /// it is converted to 0-based PDU addressing automatically.
    pub async fn read_registers(
        &mut self,
        address: u16,
        count: u16,
    ) -> Result<Vec<u16>, Rs485Error> {
        let pdu_address = address.saturating_sub(1);
        let data = tokio::time::timeout(
            READ_TIMEOUT,
            self.ctx.read_holding_registers(pdu_address, count),
        )
        .await
        .map_err(|_| Rs485Error::Modbus("read timed out".to_string()))?
        .map_err(|e| Rs485Error::Modbus(e.to_string()))?
        .map_err(|e| Rs485Error::Modbus(format!("exception code: {:?}", e)))?;

        Ok(data)
    }

    /// Read two consecutive holding registers starting at `address` and convert to an
    /// IEEE 754 f32. Register ordering: R1 (at `address`) = lower 16 bits,
    /// R2 (at `address + 1`) = upper 16 bits.
    pub async fn read_f32(&mut self, address: u16) -> Result<f32, Rs485Error> {
        let regs = self.read_registers(address, 2).await?;
        if regs.len() != 2 {
            return Err(Rs485Error::RegisterConversion(format!(
                "expected 2 registers, got {}",
                regs.len()
            )));
        }
        Ok(registers_to_f32(regs[0], regs[1]))
    }
}

/// Convert two 16-bit registers to f32.
/// R1 = lower 16 bits, R2 = upper 16 bits.
fn registers_to_f32(lower: u16, upper: u16) -> f32 {
    let bits = (upper as u32) << 16 | (lower as u32);
    f32::from_bits(bits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn convert_registers_to_f32_zero() {
        assert_eq!(registers_to_f32(0x0000, 0x0000), 0.0);
    }

    #[test]
    fn convert_registers_to_f32_one() {
        // IEEE 754: 1.0 = 0x3F800000
        // upper = 0x3F80, lower = 0x0000
        assert_eq!(registers_to_f32(0x0000, 0x3F80), 1.0);
    }

    #[test]
    fn convert_registers_to_f32_negative() {
        // IEEE 754: -1.0 = 0xBF800000
        // upper = 0xBF80, lower = 0x0000
        assert_eq!(registers_to_f32(0x0000, 0xBF80), -1.0);
    }

    #[test]
    fn convert_registers_to_f32_pi() {
        // IEEE 754: ~3.1415927 = 0x40490FDB
        // upper = 0x4049, lower = 0x0FDB
        let val = registers_to_f32(0x0FDB, 0x4049);
        assert!((val - std::f32::consts::PI).abs() < 1e-6);
    }
}
