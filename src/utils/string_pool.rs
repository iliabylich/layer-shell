use core::ffi::c_char;
use string_bath::StringPool;

const SLOTS_COUNT: usize = 100;
const STRING_LEN: usize = 256;

static mut STRING_POOL: StringPool<SLOTS_COUNT, STRING_LEN> = StringPool::new();

/// cbindgen:ignore
pub type StringRef = string_bath::StringRef<'static, STRING_LEN>;

pub trait StringRefExt {
    fn new(s: &str) -> Self;
    fn as_const_ptr(&self) -> *const c_char;
    fn empty() -> Self;
}

impl StringRefExt for StringRef {
    fn new(s: &str) -> Self {
        unsafe {
            STRING_POOL
                .alloc(s)
                .unwrap_or_else(|err| panic!("failed to allocate StringRef: {err:?}"))
        }
    }

    fn as_const_ptr(&self) -> *const c_char {
        self.as_str().as_ptr().cast::<c_char>()
    }

    fn empty() -> Self {
        Self::new("")
    }
}
