//! The runtime's error type.

use std::fmt;

/// Everything that can go wrong while opening a window or drawing to it.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// The windowing system could not be reached (no display, for example).
    EventLoop(winit::error::EventLoopError),
    /// The window could not be created.
    Window(winit::error::OsError),
    /// The GPU surface for the window could not be created.
    Surface(wgpu::CreateSurfaceError),
    /// No GPU adapter (Vulkan or GL) can draw to this window.
    NoAdapter,
    /// The GPU device could not be opened.
    Device(wgpu::RequestDeviceError),
    /// The GPU stopped working, and again each time it was opened anew.
    Lost(String),
    /// The GPU ran out of memory.
    OutOfMemory,
    /// Text could not be prepared or drawn.
    Text(String),
    /// Reading or writing a file failed.
    Io(std::io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::EventLoop(e) => write!(f, "could not start the event loop: {e}"),
            Error::Window(e) => write!(f, "could not create the window: {e}"),
            Error::Surface(e) => write!(f, "could not create the GPU surface: {e}"),
            Error::NoAdapter => {
                f.write_str("no GPU adapter (Vulkan or OpenGL) can draw to this window")
            }
            Error::Device(e) => write!(f, "could not open the GPU device: {e}"),
            Error::Lost(e) => write!(f, "the GPU stopped working: {}", e.trim()),
            Error::OutOfMemory => f.write_str("the GPU ran out of memory"),
            Error::Text(e) => write!(f, "text rendering failed: {e}"),
            Error::Io(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::EventLoop(e) => Some(e),
            Error::Window(e) => Some(e),
            Error::Surface(e) => Some(e),
            Error::Device(e) => Some(e),
            Error::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}
