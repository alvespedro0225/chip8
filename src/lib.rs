use thiserror::Error;

pub mod audio;
pub mod chip8;
pub mod display;
pub mod keyboard;

#[derive(Debug, Error)]
pub enum ConvertError {
    #[error("Couldn't find matching {0} for {1}")]
    InvalidConvertion(String, String),

    #[error("Couldn't find scancode for {0}")]
    UnknownScancode(String),
}
