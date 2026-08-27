#
# RP2350-Touch-LCD-2.8C
# MicroPython LCD hardware test
#
# Cycles:
#
#   WHITE -> RED -> GREEN -> BLUE
#
# Proven hardware configuration:
#
#   SYSCLK = 240 MHz
#   PCLK   = 16 MHz
#
#   GPIO16 = ST7701 RESET
#   GPIO17 = ST7701 CS
#   GPIO18 = ST7701 SCK
#   GPIO19 = ST7701 SDA
#
#   GPIO20 = DE
#   GPIO21 = VSYNC
#   GPIO22 = HSYNC
#   GPIO23 = PCLK
#
#   GPIO24..39 = RGB565 bit 0..15
#
#   GPIO9 = backlight
#

from machine import Pin, PWM, freq
from time import sleep_ms, sleep_us, sleep
import rp2


WIDTH = 480
HEIGHT = 480


# ============================================================
# RGB565 colors
# ============================================================

BLACK   = 0x0000
WHITE   = 0xFFFF

RED     = 0xF800
GREEN   = 0x07E0
BLUE    = 0x001F

YELLOW  = 0xFFE0
CYAN    = 0x07FF
MAGENTA = 0xF81F

GRAY    = 0x8410


# ============================================================
# RP2350 CLOCK
#
# Waveshare's reference LCD example uses 240 MHz.
# ============================================================

freq(240_000_000)

print("System clock:", freq())


# ============================================================
# BACKLIGHT
# ============================================================

backlight = PWM(Pin(9))
backlight.freq(1000)
backlight.duty_u16(65535)


# ============================================================
# ST7701 CONTROL PINS
#
# Keep these objects alive globally.
# ============================================================

lcd_rst = Pin(16, Pin.OUT, value=1)
lcd_cs  = Pin(17, Pin.OUT, value=1)
lcd_sck = Pin(18, Pin.OUT, value=0)
lcd_sda = Pin(19, Pin.OUT, value=0)


# ============================================================
# ST7701 9-bit serial interface
#
# Word format:
#
#   command: 0 + command byte
#   data:    1 + data byte
#
# D/C bit first, then MSB-first payload.
# ============================================================

def st7701_bit(value):
    lcd_sda.value(1 if value else 0)

    sleep_us(1)

    lcd_sck.value(1)

    sleep_us(1)

    lcd_sck.value(0)

    sleep_us(1)


def st7701_word(is_data, value):
    # D/CX bit
    st7701_bit(is_data)

    # Eight payload bits, MSB first
    for bit in range(7, -1, -1):
        st7701_bit((value >> bit) & 1)


def st7701_command(command, data=()):
    lcd_cs.value(0)

    st7701_word(False, command)

    for value in data:
        st7701_word(True, value)

    lcd_cs.value(1)


# ============================================================
# ST7701 initialization
#
# This is the same Waveshare 2.8C sequence used by the Rust
# st7701 crate that worked on this hardware.
# ============================================================

ST7701_INIT = (

    (0xFF, (0x77, 0x01, 0x00, 0x00, 0x13), 0),
    (0xEF, (0x08,), 0),

    (0xFF, (0x77, 0x01, 0x00, 0x00, 0x10), 0),

    (0xC0, (0x3B, 0x00), 0),
    (0xC1, (0x10, 0x0C), 0),
    (0xC2, (0x07, 0x0A), 0),
    (0xC7, (0x00,), 0),
    (0xCC, (0x10,), 0),
    (0xCD, (0x08,), 0),

    (0xB0, (
        0x05, 0x12, 0x98, 0x0E,
        0x0F, 0x07, 0x07, 0x09,
        0x09, 0x23, 0x05, 0x52,
        0x0F, 0x67, 0x2C, 0x11,
    ), 0),

    (0xB1, (
        0x0B, 0x11, 0x97, 0x0C,
        0x12, 0x06, 0x06, 0x08,
        0x08, 0x22, 0x03, 0x51,
        0x11, 0x66, 0x2B, 0x0F,
    ), 0),

    (0xFF, (0x77, 0x01, 0x00, 0x00, 0x11), 0),

    (0xB0, (0x5D,), 0),
    (0xB1, (0x3E,), 0),
    (0xB2, (0x81,), 0),
    (0xB3, (0x80,), 0),
    (0xB5, (0x4E,), 0),
    (0xB7, (0x85,), 0),
    (0xB8, (0x20,), 0),

    (0xC1, (0x78,), 0),
    (0xC2, (0x78,), 0),
    (0xD0, (0x88,), 0),

    (0xE0, (
        0x00, 0x00, 0x02,
    ), 0),

    (0xE1, (
        0x06, 0x30, 0x08, 0x30,
        0x05, 0x30, 0x07, 0x30,
        0x00, 0x33, 0x33,
    ), 0),

    (0xE2, (
        0x11, 0x11, 0x33, 0x33,
        0xF4, 0x00, 0x00, 0x00,
        0xF4, 0x00, 0x00, 0x00,
    ), 0),

    (0xE3, (
        0x00, 0x00, 0x11, 0x11,
    ), 0),

    (0xE4, (
        0x44, 0x44,
    ), 0),

    (0xE5, (
        0x0D, 0xF5, 0x30, 0xF0,
        0x0F, 0xF7, 0x30, 0xF0,
        0x09, 0xF1, 0x30, 0xF0,
        0x0B, 0xF3, 0x30, 0xF0,
    ), 0),

    (0xE6, (
        0x00, 0x00, 0x11, 0x11,
    ), 0),

    (0xE7, (
        0x44, 0x44,
    ), 0),

    (0xE8, (
        0x0C, 0xF4, 0x30, 0xF0,
        0x0E, 0xF6, 0x30, 0xF0,
        0x08, 0xF0, 0x30, 0xF0,
        0x0A, 0xF2, 0x30, 0xF0,
    ), 0),

    (0xE9, (
        0x36, 0x01,
    ), 0),

    (0xEB, (
        0x00, 0x01, 0xE4, 0xE4,
        0x44, 0x88, 0x40,
    ), 0),

    (0xED, (
        0xFF, 0x10, 0xAF, 0x76,
        0x54, 0x2B, 0xCF, 0xFF,
        0xFF, 0xFC, 0xB2, 0x45,
        0x67, 0xFA, 0x01, 0xFF,
    ), 0),

    (0xEF, (
        0x08, 0x08, 0x08,
        0x45, 0x3F, 0x54,
    ), 0),

    # Back to command bank 0
    (0xFF, (0x77, 0x01, 0x00, 0x00, 0x00), 0),

    # Sleep out
    (0x11, (), 120),

    # RGB interface pixel format
    (0x3A, (0x66,), 0),

    # Normal orientation / RGB order
    (0x36, (0x00,), 0),

    # Tearing-effect line on
    (0x35, (0x00,), 0),

    # Display on
    (0x29, (), 0),
)


def st7701_init():

    # Hardware reset.
    lcd_sck.value(0)
    lcd_sda.value(0)
    lcd_cs.value(1)

    lcd_rst.value(0)
    sleep_ms(10)

    lcd_rst.value(1)
    sleep_ms(120)

    for command, data, delay_ms in ST7701_INIT:
        st7701_command(command, data)

        if delay_ms:
            sleep_ms(delay_ms)


# ============================================================
# RGB565 STATIC DATA BUS
#
# GPIO24..39 = bits 0..15.
# ============================================================

rgb = [
    Pin(pin, Pin.OUT, value=0)
    for pin in range(24, 40)
]


def set_color(color):
    for bit in range(16):
        rgb[bit].value(
            (color >> bit) & 1
        )


# ============================================================
# PIO PROGRAMS
#
# These are the Waveshare timing values we proved in Rust:
#
# H front = 10
# H sync  = 8
# H back  = 10
#
# V front = 8
# V sync  = 3
# V back  = 18
# ============================================================


# ------------------------------------------------------------
# PIO1 SM0
#
# GPIO22 = HSYNC
# GPIO23 = PCLK
#
# State machine frequency = 32 MHz.
# Two PIO phases per pixel => 16 MHz PCLK.
# ------------------------------------------------------------

@rp2.asm_pio(
    sideset_init=(
        rp2.PIO.OUT_HIGH,
        rp2.PIO.OUT_HIGH,
    )
)
def hsync_pclk():

    pull(block).side(0b11)
    mov(y, osr).side(0b11)

    wrap_target()

    # Horizontal front porch: 10
    set(x, 9).side(0b11)

    label("h_front")
    nop().side(0b01)
    jmp(x_dec, "h_front").side(0b11)

    # Line IRQ for VSYNC
    irq(2).side(0b01)

    # HSYNC pulse: 8
    set(x, 7).side(0b10)

    label("h_sync")
    nop().side(0b00)
    jmp(x_dec, "h_sync").side(0b10)

    # Horizontal back porch: 10
    set(x, 9).side(0b01)

    label("h_back")
    nop().side(0b11)
    jmp(x_dec, "h_back").side(0b01)

    # Active region: 480
    mov(x, y).side(0b11)

    label("h_active")
    nop().side(0b01)
    jmp(x_dec, "h_active").side(0b11)

    wrap()


# ------------------------------------------------------------
# PIO1 SM1
#
# GPIO21 = VSYNC
# ------------------------------------------------------------

@rp2.asm_pio(
    sideset_init=rp2.PIO.OUT_HIGH
)
def vsync():

    pull(block).side(1)

    wrap_target()

    # V front: 8
    set(x, 7).side(1)

    label("v_front")
    wait(1, irq, 2).side(1)
    jmp(x_dec, "v_front").side(1)

    # V sync: 3
    set(x, 2).side(0)

    label("v_sync")
    wait(1, irq, 2).side(0)
    jmp(x_dec, "v_sync").side(0)

    # V back: 18
    set(x, 17).side(1)

    label("v_back")
    wait(1, irq, 2).side(1)
    jmp(x_dec, "v_back").side(1)

    # Active frame
    mov(x, osr).side(1)

    irq(1).side(1)

    label("v_active")
    wait(1, irq, 2).side(1)
    jmp(x_dec, "v_active").side(1)

    wrap()


# ------------------------------------------------------------
# PIO2 SM0
#
# GPIO20 = DE
#
# With GPIOBASE=16:
#
# pin 5 = GPIO21 VSYNC
# pin 6 = GPIO22 HSYNC
# pin 7 = GPIO23 PCLK
# ------------------------------------------------------------

@rp2.asm_pio(
    sideset_init=rp2.PIO.OUT_LOW
)
def de_timing():

    pull(block).side(0)

    wrap_target()

    mov(y, osr).side(0)

    # Synchronize to VSYNC
    set(x, 17).side(0)

    wait(0, pin, 5).side(0)
    wait(1, pin, 5).side(0)

    # Vertical back porch: 18 lines
    label("de_vback")

    wait(0, pin, 6).side(0)
    wait(1, pin, 6).side(0)

    jmp(x_dec, "de_vback").side(0)

    # Active lines
    label("de_active")

    wait(0, pin, 6).side(0)
    wait(1, pin, 6).side(0)

    # Horizontal back porch: 10 clocks
    set(x, 9).side(0)

    label("de_hback")

    wait(0, pin, 7).side(0)
    wait(1, pin, 7).side(0)

    jmp(x_dec, "de_hback").side(0)

    wait(1, pin, 7).side(0)

    # Raise DE until RGB timing finishes line.
    wait(1, irq, 0).side(1)

    # DE low.
    jmp(y_dec, "de_active").side(0)

    wrap()


# ------------------------------------------------------------
# PIO2 SM1
#
# Timing only.
#
# RGB24..39 remain ordinary CPU GPIOs.
#
# pin 4 = GPIO20 DE
# pin 7 = GPIO23 PCLK
# ------------------------------------------------------------

@rp2.asm_pio()
def rgb_timing():

    pull(block)
    mov(y, osr)

    wrap_target()

    mov(x, y)

    # Wait for DE
    wait(1, pin, 4)

    label("rgb_pixel")

    wait(0, pin, 7)
    wait(1, pin, 7)

    jmp(x_dec, "rgb_pixel")

    # Tell DE line is complete
    irq(0)

    # Avoid accepting the same DE pulse twice
    wait(0, pin, 4)

    wrap()


# ============================================================
# SET PIO GPIO WINDOWS
#
# THIS IS CRITICAL ON RP2350B.
#
# Must happen BEFORE StateMachine creation.
# ============================================================

pio1 = rp2.PIO(1)
pio2 = rp2.PIO(2)

if not hasattr(pio1, "gpio_base"):
    raise RuntimeError(
        "This MicroPython build does not expose PIO.gpio_base(). "
        "Use a newer RP2350 MicroPython build."
    )

pio1.gpio_base(16)
pio2.gpio_base(16)

print("PIO1 GPIO base:", pio1.gpio_base())
print("PIO2 GPIO base:", pio2.gpio_base())


# ============================================================
# CREATE STATE MACHINES
#
# RP2350:
#
# PIO1 = SM IDs 4..7
# PIO2 = SM IDs 8..11
# ============================================================

sm_hsync = rp2.StateMachine(
    4,
    hsync_pclk,
    freq=32_000_000,
    sideset_base=Pin(22),
)

sm_vsync = rp2.StateMachine(
    5,
    vsync,
    freq=240_000_000,
    sideset_base=Pin(21),
)

sm_de = rp2.StateMachine(
    8,
    de_timing,
    freq=240_000_000,
    sideset_base=Pin(20),
)

sm_rgb = rp2.StateMachine(
    9,
    rgb_timing,
    freq=240_000_000,
)


# Initial counters.
sm_hsync.put(WIDTH - 1)
sm_vsync.put(HEIGHT - 1)

sm_de.put(HEIGHT - 1)
sm_rgb.put(WIDTH - 1)


# ============================================================
# INITIALIZE LCD
# ============================================================

print("Initializing ST7701...")

st7701_init()

print("ST7701 initialized")


# Start with white.
set_color(WHITE)


# ============================================================
# START PIO
#
# Consumers first.
# ============================================================

sm_de.active(1)
sm_rgb.active(1)

sm_vsync.active(1)
sm_hsync.active(1)

print("PIO active")
print("Starting color cycle")


# ============================================================
# COLOR CYCLE
# ============================================================

colors = (
    ("WHITE", WHITE),
    ("RED", RED),
    ("GREEN", GREEN),
    ("BLUE", BLUE),
)

while True:
    for name, color in colors:
        print(name)
        set_color(color)
        sleep(2)