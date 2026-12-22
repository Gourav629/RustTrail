//! HW-827 optical PPG sensor driver over ESP32 ADC1 (GPIO36 / SVP).
//! Always use ADC1 when Wi-Fi will be enabled — ADC2 shares hardware with Wi-Fi.

use anyhow::Result;
use esp_idf_svc::hal::adc::attenuation;
use esp_idf_svc::hal::adc::oneshot::config::{AdcChannelConfig, Calibration, Resolution};
use esp_idf_svc::hal::adc::oneshot::{AdcChannelDriver, AdcDriver};
use esp_idf_svc::hal::adc::ADC1;
use esp_idf_svc::hal::gpio::Gpio36;

#[derive(Debug, Clone, Copy)]
pub struct Hw827Sample {
    pub raw: u16,
    pub mv: u16,
}

pub struct Hw827<'d> {
    channel: AdcChannelDriver<'d, Gpio36, &'d AdcDriver<'d, ADC1>>,
}

impl<'d> Hw827<'d> {
    pub fn new(adc: &'d AdcDriver<'d, ADC1>, pin: Gpio36) -> Result<Self> {
        let config = AdcChannelConfig {
            // DB_11 gives ~150..2450 mV linear range on classic ESP32 (covers the ~1650 mV HW-827 bias).
            attenuation: attenuation::DB_11,
            resolution: Resolution::Resolution12Bit,
            // Classic ESP32 supports eFuse line fitting (not curve fitting).
            calibration: Calibration::Line,
        };
        let channel = AdcChannelDriver::new(adc, pin, &config)?;
        Ok(Self { channel })
    }

    /// Reads both raw 12-bit counts (0..=4095) and calibrated millivolts.
    pub fn read(&mut self) -> Result<Hw827Sample> {
        let raw = self.channel.read_raw()?;
        let mv = self.channel.read()?;
        Ok(Hw827Sample { raw, mv })
    }
}
