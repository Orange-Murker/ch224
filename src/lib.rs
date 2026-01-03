#![no_std]

//! # CH224

use bitflags::bitflags;
use embedded_hal::i2c::I2c;

const ADDR: u8 = 0x22;

const STATUS_REG: u8 = 0x09;
const VOLTAGE_CONTROL_REG: u8 = 0x0A;
const CURRENT_DATA_REG: u8 = 0x50;

// Only CH224Q
const AVS_VOLTAGE_CONFIG: u8 = 0x51;
const PPS_VOLTAGE_CONFIG: u8 = 0x53;
const PD_POWER_DATA_REG: u8 = 0x60;
const PD_REGS_LEN: usize = 48;

bitflags! {
    #[derive(Debug)]
    /// Status flag
    pub struct Status: u8 {
        const BC_ACTIVATION = 1;
        const QC2_ACTIVATION = 1 << 1;
        const QC3_ACTIVATION = 1 << 2;
        const PD_ACTIVATION = 1 << 3;
        const EPR_ACTIVATION = 1 << 4;
        const EPR_EXISTS = 1 << 5;
        const AVS_EXISTS = 1 << 6;
    }
}

/// The voltage to request from the chip
#[repr(u8)]
pub enum VoltageRequest {
    Request5V = 0,
    Request9V = 1,
    Request12V = 2,
    Request15V = 3,
    Request20V = 4,
    Request28V = 5,
}

/// The special voltage modes to request from the chip
#[repr(u8)]
enum VoltageRequestSpecial {
    PPSMode = 6,
    AVSMode = 7,
}

#[derive(Default, PartialEq)]
enum CurrentState {
    #[default]
    Normal,
    Pps,
    Avs,
}

/// An instance of the CH224 driver
pub struct CH224<I2C> {
    i2c: I2C,
    current_state: CurrentState,
}

impl<I2C: I2c> CH224<I2C> {
    /// Create a new CH224 driver with the given I2C interface
    pub fn new(i2c: I2C) -> Self {
        Self {
            i2c,
            current_state: CurrentState::default(),
        }
    }

    /// Return the underlying I2C peripheral
    pub fn release(self) -> I2C {
        self.i2c
    }

    /// Read the status register
    pub fn read_status(&mut self) -> Result<Status, I2C::Error> {
        let mut response = [0x0];
        self.i2c.write_read(ADDR, &[STATUS_REG], &mut response)?;

        Ok(Status::from_bits_truncate(response[0]))
    }

    /// Request a specific voltage
    pub fn request_voltage(&mut self, voltage: VoltageRequest) -> Result<(), I2C::Error> {
        self.i2c
            .write(ADDR, &[VOLTAGE_CONTROL_REG, voltage as u8])?;

        self.current_state = CurrentState::Normal;

        Ok(())
    }

    pub fn request_voltage_avs(&mut self, voltage_mv: u16) -> Result<(), I2C::Error> {
        let voltage = voltage_mv / 25;
        let voltage_bytes = voltage.to_be_bytes();
        self.i2c.write(
            ADDR,
            &[AVS_VOLTAGE_CONFIG, voltage_bytes[0], voltage_bytes[1]],
        )?;

        // If requesting for the first time switch the chip to AVS mode
        if self.current_state != CurrentState::Avs {
            self.i2c.write(
                ADDR,
                &[VOLTAGE_CONTROL_REG, VoltageRequestSpecial::AVSMode as u8],
            )?;
            self.current_state = CurrentState::Avs;
        }

        Ok(())
    }

    pub fn request_voltage_pps(&mut self, voltage_mv: u16) -> Result<(), I2C::Error> {
        let voltage = voltage_mv / 100;
        let voltage_bytes = voltage.to_be_bytes();
        self.i2c.write(
            ADDR,
            &[PPS_VOLTAGE_CONFIG, voltage_bytes[0]],
        )?;

        // If requesting for the first time switch the chip to PPS mode
        if self.current_state != CurrentState::Pps {
            self.i2c.write(
                ADDR,
                &[VOLTAGE_CONTROL_REG, VoltageRequestSpecial::PPSMode as u8],
            )?;
            self.current_state = CurrentState::Pps;
        }

        Ok(())
    }

    /// Read the source capabilities
    pub fn read_source_capabilities(&mut self) -> Result<[u8; PD_REGS_LEN], I2C::Error> {
        let mut response = [0; PD_REGS_LEN];
        self.i2c
            .write_read(ADDR, &[PD_POWER_DATA_REG], &mut response)?;
        Ok(response)
    }
}
