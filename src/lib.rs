#![no_std]

//! One-button chess for the Raspberry Pi Pico 2 W.
//!
//! The crate is split into host-testable logic (`chess`, `engine`, `app`,
//! `input`, `gfx`, `ssd1306`, `ui`) and a thin RP2350 firmware entry point in
//! `src/main.rs`. Core 0 runs the button, UI state machine and OLED refresh.
//! Core 1 runs the chess engine search.

pub mod app;
pub mod chess;
pub mod engine;
pub mod font;
pub mod gfx;
pub mod handbook;
pub mod input;
pub mod joystick;
pub mod ssd1306;
pub mod ui;

#[cfg(test)]
extern crate std;
