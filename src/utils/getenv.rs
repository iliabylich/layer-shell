use core::{ffi::CStr, ptr::NonNull};

pub struct EnvHelper;

impl EnvHelper {
    pub(crate) fn home() -> &'static str {
        Self::required(c"HOME")
    }

    pub(crate) fn xdg_runtime_dir() -> &'static str {
        Self::required(c"XDG_RUNTIME_DIR")
    }

    pub(crate) fn niri_socket() -> Option<&'static str> {
        Self::optional(c"NIRI_SOCKET")
    }

    pub(crate) fn required(name: &'static CStr) -> &'static str {
        Self::optional(name).unwrap_or_else(|| panic!("no ${}", name.to_str().unwrap_or_default()))
    }

    fn optional(name: &'static CStr) -> Option<&'static str> {
        let value = getenv(name)?;
        let Ok(value) = core::str::from_utf8(value) else {
            panic!("non-utf8 ${}", name.to_str().unwrap_or_default())
        };
        Some(value)
    }

    pub(crate) fn rust_log() -> Option<&'static [u8]> {
        getenv(c"RUST_LOG")
    }
}

fn getenv(var: &'static CStr) -> Option<&'static [u8]> {
    let ptr = NonNull::new(unsafe { libc::getenv(var.as_ptr()) })?;
    Some(unsafe { CStr::from_ptr(ptr.as_ptr()) }.to_bytes())
}
