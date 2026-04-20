# rs485

Async Modbus RTU reader over RS485 serial connections on Linux.

## Enable the feature

```toml
[dependencies]
adm-lib = { path = "../adm-lib", features = ["rs485"] }
```

## Usage

```rust
use adm_lib::rs485::{Rs485Config, Rs485Reader};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = Rs485Config {
        port: "/dev/ttyUSB0".into(),
        baud_rate: 9600,
        slave_id: 1,
    };

    let mut reader = Rs485Reader::new(config).await?;

    let registers = reader.read_registers(0x0000, 2).await?;
    println!("registers: {:?}", registers);

    let value = reader.read_f32(0x0000).await?;
    println!("f32 value: {}", value);

    Ok(())
}
```

## Config options

| Field | Type | Description |
|---|---|---|
| `port` | `String` | Serial port path, e.g. `"/dev/ttyUSB0"` |
| `baud_rate` | `u32` | Baud rate, e.g. `9600` |
| `slave_id` | `u8` | Modbus slave ID (`1`–`247`) |
