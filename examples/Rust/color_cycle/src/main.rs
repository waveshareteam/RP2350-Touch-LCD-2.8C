#![no_std]
#![no_main]

mod board;
mod display;

use display::{
    Color,
    StaticRgb565Bus,
    WaveshareRgbTiming,
};

use display::st7701_rgb::St7701Display;

use embassy_executor::Spawner;
use embassy_rp::clocks::ClockConfig;
use embassy_rp::gpio::{Level, Output};
use embassy_rp::pwm::{
    Config as PwmConfig,
    Pwm,
};

use embassy_time::{
    Duration,
    Timer,
};


use {
    defmt_rtt as _,
    panic_probe as _,
};




// ============================================================
// STATIC RGB565 BUS
//
// GPIO24 = bit 0
// ...
// GPIO39 = bit 15
//
// For now these are ordinary CPU GPIO outputs.
//
// Later we will replace this with the real PIO/DMA display
// driver.
// ============================================================

// ============================================================
// MAIN
// ============================================================

#[embassy_executor::main]
async fn main(_spawner: Spawner) {

    // ==========================================================
    // CLOCK CONFIGURATION
    //
    // Waveshare's reference LCD example runs the RP2350
    // system clock at 240 MHz.
    //
    // We match that here.
    // ==========================================================

    let clock_config =
        ClockConfig::system_freq(240_000_000)
            .expect("240 MHz clock configuration failed");

    let config =
        embassy_rp::config::Config::new(
            clock_config
        );

    let p =
        embassy_rp::init(config);


    // ==========================================================
    // LCD BACKLIGHT
    //
    // GPIO9
    // PWM slice 4 channel B
    // ==========================================================

    let mut bl_cfg =
        PwmConfig::default();

    bl_cfg.top = 1000;
    bl_cfg.compare_b = 1000;

    let _backlight =
        Pwm::new_output_b(
            p.PWM_SLICE4,
            p.PIN_9,
            bl_cfg,
        );


    // ==========================================================
    // ST7701 CONTROL INTERFACE
    //
    // GPIO16 = RESET
    // GPIO17 = CS
    // GPIO18 = SCK
    // GPIO19 = SDA
    // ==========================================================

    let rst =
        Output::new(
            p.PIN_16,
            Level::High,
        );

    let cs =
        Output::new(
            p.PIN_17,
            Level::High,
        );

    let sck =
        Output::new(
            p.PIN_18,
            Level::Low,
        );

    let sda =
        Output::new(
            p.PIN_19,
            Level::Low,
        );


    // ==========================================================
    // IMPORTANT
    //
    // Keep this controller object alive for the lifetime of
    // main().
    //
    // We proved experimentally that dropping this object causes
    // the panel to initialize correctly and then blank shortly
    // afterward.
    // ==========================================================

    let _lcd_controller =
        St7701Display::init(
            sck,
            sda,
            cs,
            rst,
        )
            .unwrap();


    // ==========================================================
    // RGB565 DATA BUS
    //
    // GPIO24..39
    // ==========================================================

    let rgb_pins = [
        Output::new(p.PIN_24, Level::Low),
        Output::new(p.PIN_25, Level::Low),
        Output::new(p.PIN_26, Level::Low),
        Output::new(p.PIN_27, Level::Low),
        Output::new(p.PIN_28, Level::Low),
        Output::new(p.PIN_29, Level::Low),
        Output::new(p.PIN_30, Level::Low),
        Output::new(p.PIN_31, Level::Low),

        Output::new(p.PIN_32, Level::Low),
        Output::new(p.PIN_33, Level::Low),
        Output::new(p.PIN_34, Level::Low),
        Output::new(p.PIN_35, Level::Low),
        Output::new(p.PIN_36, Level::Low),
        Output::new(p.PIN_37, Level::Low),
        Output::new(p.PIN_38, Level::Low),
        Output::new(p.PIN_39, Level::Low),
    ];

    let mut rgb_bus =
        StaticRgb565Bus::new(rgb_pins);

    WaveshareRgbTiming::start(
        p.PIO1,
        p.PIO2,
        p.PIN_20,
        p.PIN_21,
        p.PIN_22,
        p.PIN_23,
    );
    
    // ==========================================================
    // STATIC DISPLAY TEST
    //
    // Everything now runs in hardware.
    //
    // Gray intentionally makes any edge artifact visible.
    // ==========================================================

    loop {
        rgb_bus.set_color(Color::WHITE);
        Timer::after(Duration::from_secs(2)).await;

        rgb_bus.set_color(Color::RED);
        Timer::after(Duration::from_secs(2)).await;

        rgb_bus.set_color(Color::GREEN);
        Timer::after(Duration::from_secs(2)).await;

        rgb_bus.set_color(Color::BLUE);
        Timer::after(Duration::from_secs(2)).await;
    }
}