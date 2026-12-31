use virtual_bricklet::esp_part::prelude::*;
use virtual_bricklet::i2c::I2C_DEVICES;
use virtual_bricklet::Hardware;

#[derive(Default)]
struct RealTimeClock;

impl Hardware for RealTimeClock {
    const NAME: &'static str = "real_time_clock_v2";
    const UID: u32 = 167_830; // RTC

    fn update(&mut self, now_ms: u64) {
        I2C_DEVICES.with_borrow_mut(|devices| devices.rtc.update(now_ms));
    }

    fn input(&mut self, _input: &str) {}

    fn state(&self, state: State) -> State {
        I2C_DEVICES.with_borrow(|devices| state.set("rtc", devices.rtc.time_string()))
    }
}

virtual_bricklet::export_bricklet!(RealTimeClock);
