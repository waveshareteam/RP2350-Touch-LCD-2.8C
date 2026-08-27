use embassy_rp::bind_interrupts;
use embassy_rp::peripherals::{PIO1, PIO2};
use embassy_rp::pio::{
    Config,
    Direction,
    InterruptHandler,
    Pio,
    PioBatch,
};
use embassy_rp::Peri;

use fixed::types::U24F8;

bind_interrupts!(pub struct DisplayIrqs {
    PIO1_IRQ_0 => InterruptHandler<PIO1>;
    PIO2_IRQ_0 => InterruptHandler<PIO2>;
});

// ============================================================
// DISPLAY GEOMETRY
// ============================================================

pub const WIDTH: u32 = 480;
pub const HEIGHT: u32 = 480;


// ============================================================
// WAVESHARE RP2350-Touch-LCD-2.8C RGB TIMING
//
// SYSCLK = 240 MHz
// PCLK   = 16 MHz
//
// Horizontal:
//   front = 10
//   sync  = 8
//   back  = 10
//
// Vertical:
//   front = 8
//   sync  = 3
//   back  = 18
//
// Pin mapping:
//
// GPIO20 = DE
// GPIO21 = VSYNC
// GPIO22 = HSYNC
// GPIO23 = PCLK
//
// PIO2 GPIOBASE = 16:
//
// local pin 4 = GPIO20
// local pin 5 = GPIO21
// local pin 6 = GPIO22
// local pin 7 = GPIO23
// ============================================================


pub struct WaveshareRgbTiming;


impl WaveshareRgbTiming {
    pub fn start<'d>(
        pio1_peripheral: Peri<'d, PIO1>,
        pio2_peripheral: Peri<'d, PIO2>,

        pin20: Peri<'d, embassy_rp::peripherals::PIN_20>,
        pin21: Peri<'d, embassy_rp::peripherals::PIN_21>,
        pin22: Peri<'d, embassy_rp::peripherals::PIN_22>,
        pin23: Peri<'d, embassy_rp::peripherals::PIN_23>,
    ) {
        // ======================================================
        // PIO1
        //
        // SM0 = HSYNC + PCLK
        // SM1 = VSYNC
        // ======================================================

        let mut pio1 =
            Pio::new(
                pio1_peripheral,
                DisplayIrqs,
            );

        let vsync_pin =
            pio1.common.make_pio_pin(
                pin21
            );

        let hsync_pin =
            pio1.common.make_pio_pin(
                pin22
            );

        let pclk_pin =
            pio1.common.make_pio_pin(
                pin23
            );


        // ======================================================
        // HSYNC + PCLK
        // ======================================================

        let hsync_program =
            pio::pio_asm!(
                ".side_set 2 opt",

                "pull block",
                "mov y, osr",

                ".wrap_target",

                // ------------------------------------------
                // Horizontal front porch: 10 PCLKs
                // ------------------------------------------

                "set x, 9 side 0b11",

                "h_front:",
                "nop side 0b01",
                "jmp x-- h_front side 0b11",

                // ------------------------------------------
                // Horizontal sync: 8 PCLKs
                //
                // IRQ2 serves as the line clock for VSYNC.
                // ------------------------------------------

                "irq set 2 side 0b01",

                "set x, 7 side 0b10",

                "h_sync:",
                "nop side 0b00",
                "jmp x-- h_sync side 0b10",

                // ------------------------------------------
                // Horizontal back porch: 10 PCLKs
                // ------------------------------------------

                "set x, 9 side 0b01",

                "h_back:",
                "nop side 0b11",
                "jmp x-- h_back side 0b01",

                // ------------------------------------------
                // Active pixels: 480
                // ------------------------------------------

                "mov x, y side 0b11",

                "h_active:",
                "nop side 0b01",
                "jmp x-- h_active side 0b11",

                ".wrap",
            );


        // ======================================================
        // VSYNC
        // ======================================================

        let vsync_program =
            pio::pio_asm!(
                ".side_set 1 opt",

                "pull block side 1",

                ".wrap_target",

                // ------------------------------------------
                // Vertical front porch: 8 lines
                // ------------------------------------------

                "set x, 7 side 1",

                "v_front:",
                "wait 1 irq 2 side 1",
                "jmp x-- v_front side 1",

                // ------------------------------------------
                // Vertical sync: 3 lines
                // ------------------------------------------

                "set x, 2 side 0",

                "v_sync:",
                "wait 1 irq 2 side 0",
                "jmp x-- v_sync side 0",

                // ------------------------------------------
                // Vertical back porch: 18 lines
                // ------------------------------------------

                "set x, 17 side 1",

                "v_back:",
                "wait 1 irq 2 side 1",
                "jmp x-- v_back side 1",

                // ------------------------------------------
                // Active frame: 480 lines
                // ------------------------------------------

                "mov x, osr side 1",

                "irq set 1 side 1",

                "v_active:",
                "wait 1 irq 2 side 1",
                "jmp x-- v_active side 1",

                ".wrap",
            );


        let hsync_loaded =
            pio1.common.load_program(
                &hsync_program.program
            );

        let vsync_loaded =
            pio1.common.load_program(
                &vsync_program.program
            );


        // ======================================================
        // PIO1 SM0
        //
        // 240 MHz / 7.5 = 32 MHz SM clock
        //
        // Two phases per PCLK:
        // 16 MHz PCLK
        // ======================================================

        let mut hsync_cfg =
            Config::default();

        hsync_cfg.use_program(
            &hsync_loaded,
            &[
                &hsync_pin,
                &pclk_pin,
            ],
        );

        hsync_cfg.clock_divider =
            U24F8::from_num(7.5);

        pio1.sm0.set_config(
            &hsync_cfg
        );

        pio1.sm0.set_pin_dirs(
            Direction::Out,
            &[
                &hsync_pin,
                &pclk_pin,
            ],
        );

        pio1.sm0.tx().push(
            WIDTH - 1
        );


        // ======================================================
        // PIO1 SM1
        // ======================================================

        let mut vsync_cfg =
            Config::default();

        vsync_cfg.use_program(
            &vsync_loaded,
            &[&vsync_pin],
        );

        vsync_cfg.clock_divider =
            U24F8::from_num(1.0);

        pio1.sm1.set_config(
            &vsync_cfg
        );

        pio1.sm1.set_pin_dirs(
            Direction::Out,
            &[&vsync_pin],
        );

        pio1.sm1.tx().push(
            HEIGHT - 1
        );


        // ======================================================
        // PIO2
        //
        // SM0 = DE
        // SM1 = RGB scanline timing
        // ======================================================

        let mut pio2 =
            Pio::new(
                pio2_peripheral,
                DisplayIrqs,
            );

        let de_pin =
            pio2.common.make_pio_pin(
                pin20
            );


        // ======================================================
        // DE PROGRAM
        // ======================================================

        let de_program =
            pio::pio_asm!(
                ".side_set 1 opt",

                "pull block side 0",

                ".wrap_target",

                "mov y, osr side 0",

                // ------------------------------------------
                // Sync to VSYNC.
                //
                // local pin 5 = GPIO21
                // ------------------------------------------

                "set x, 17 side 0",

                "wait 0 pin 5 side 0",
                "wait 1 pin 5 side 0",

                // ------------------------------------------
                // Vertical back porch: 18 lines
                //
                // local pin 6 = GPIO22 HSYNC
                // ------------------------------------------

                "de_vback:",

                "wait 0 pin 6 side 0",
                "wait 1 pin 6 side 0",

                "jmp x-- de_vback side 0",

                // ------------------------------------------
                // Active lines
                // ------------------------------------------

                "de_active:",

                "wait 0 pin 6 side 0",
                "wait 1 pin 6 side 0",

                // ------------------------------------------
                // Horizontal back porch: 10 PCLKs
                //
                // local pin 7 = GPIO23 PCLK
                // ------------------------------------------

                "set x, 9 side 0",

                "de_hback:",

                "wait 0 pin 7 side 0",
                "wait 1 pin 7 side 0",

                "jmp x-- de_hback side 0",

                "wait 1 pin 7 side 0",

                // ------------------------------------------
                // Active region.
                //
                // Hold DE HIGH until RGB SM sets IRQ0.
                // ------------------------------------------

                "wait 1 irq 0 side 1",

                // DE LOW.
                "jmp y-- de_active side 0",

                ".wrap",
            );


        // ======================================================
        // RGB TIMING PROGRAM
        //
        // RGB GPIO24..39 remain ordinary GPIO outputs for now.
        //
        // This SM only determines how long DE stays active.
        // ======================================================

        let rgb_program =
            pio::pio_asm!(
                "pull block",
                "mov y, osr",

                ".wrap_target",

                "mov x, y",

                // local pin 4 = GPIO20 DE
                "wait 1 pin 4",

                "rgb_pixel:",

                // local pin 7 = GPIO23 PCLK
                "wait 0 pin 7",
                "wait 1 pin 7",

                "jmp x-- rgb_pixel",

                // Release DE.
                "irq set 0",

                // Make sure DE actually fell before
                // accepting another active line.
                "wait 0 pin 4",

                ".wrap",
            );


        let de_loaded =
            pio2.common.load_program(
                &de_program.program
            );

        let rgb_loaded =
            pio2.common.load_program(
                &rgb_program.program
            );


        // ======================================================
        // PIO2 SM0 — DE
        // ======================================================

        let mut de_cfg =
            Config::default();

        de_cfg.use_program(
            &de_loaded,
            &[&de_pin],
        );


        // ------------------------------------------------------
        // RP2350B GPIO WINDOW
        //
        // Force the PIO-wide GPIOBASE to 16.
        //
        // SET PINS is never used, so this dummy mapping has
        // no electrical effect.
        // ------------------------------------------------------

        let mut de_map =
            de_cfg.get_pins();

        de_map.set_base = 47;
        de_map.set_count = 1;

        unsafe {
            de_cfg.set_pins(
                de_map
            );
        }


        de_cfg.clock_divider =
            U24F8::from_num(1.0);

        pio2.sm0.set_config(
            &de_cfg
        );

        pio2.sm0.set_pin_dirs(
            Direction::Out,
            &[&de_pin],
        );

        pio2.sm0.tx().push(
            HEIGHT - 1
        );


        // ======================================================
        // PIO2 SM1 — RGB TIMING
        //
        // Force the same GPIOBASE=16.
        // ======================================================

        let mut rgb_cfg =
            Config::default();

        rgb_cfg.use_program(
            &rgb_loaded,
            &[],
        );

        let mut rgb_map =
            rgb_cfg.get_pins();

        rgb_map.set_base = 47;
        rgb_map.set_count = 1;

        unsafe {
            rgb_cfg.set_pins(
                rgb_map
            );
        }

        rgb_cfg.clock_divider =
            U24F8::from_num(1.0);

        pio2.sm1.set_config(
            &rgb_cfg
        );

        pio2.sm1.tx().push(
            WIDTH - 1
        );


        // ======================================================
        // START PIO2 SYNCHRONOUSLY
        // ======================================================

        let mut pio2_batch =
            PioBatch::new();

        pio2_batch.restart(
            &mut pio2.sm0
        );

        pio2_batch.restart(
            &mut pio2.sm1
        );

        pio2_batch.set_enable(
            &mut pio2.sm0,
            true,
        );

        pio2_batch.set_enable(
            &mut pio2.sm1,
            true,
        );

        pio2_batch.execute();


        // ======================================================
        // START PIO1 SYNCHRONOUSLY
        // ======================================================

        let mut pio1_batch =
            PioBatch::new();

        pio1_batch.restart(
            &mut pio1.sm0
        );

        pio1_batch.restart(
            &mut pio1.sm1
        );

        pio1_batch.set_enable(
            &mut pio1.sm0,
            true,
        );

        pio1_batch.set_enable(
            &mut pio1.sm1,
            true,
        );

        pio1_batch.execute();


        // `pio1` and `pio2` intentionally remain alive for the
        // rest of this function's scope.
        //
        // Their hardware state machines continue independently
        // once enabled.
        core::mem::forget(pio1);
        core::mem::forget(pio2);
    }
}