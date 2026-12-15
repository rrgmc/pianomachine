//! Android: the device's model, as its system properties say it (`Google TV Streamer`,
//! `SM-S911B`), since its host name is `localhost`. A Samsung's market name (`Galaxy S23`) is
//! read first where it has one. No JNI: bionic answers system properties to any process.

use std::ffi::{CStr, c_char, c_int};

/// The longest value a system property holds, with its end (`PROP_VALUE_MAX`).
const VALUE_MAX: usize = 92;

#[expect(unsafe_code, reason = "declaring bionic's system property reader")]
unsafe extern "C" {
    fn __system_property_get(name: *const c_char, value: *mut c_char) -> c_int;
}

/// A system property's value; empty when unset.
#[expect(
    unsafe_code,
    reason = "calling bionic's system property reader and reading the value it wrote"
)]
fn property(name: &CStr) -> String {
    let mut value = [0 as c_char; VALUE_MAX];
    // SAFETY: `name` ends in a nul, and `value` holds `PROP_VALUE_MAX` bytes, the most bionic
    // writes, its end included.
    let length = unsafe { __system_property_get(name.as_ptr(), value.as_mut_ptr()) };
    if length <= 0 {
        return String::new();
    }
    // SAFETY: bionic ended the value with a nul inside the buffer.
    unsafe { CStr::from_ptr(value.as_ptr()) }
        .to_string_lossy()
        .into_owned()
}

/// The device's market name where the maker sets one, else its model.
pub fn raw_name() -> String {
    let market = property(c"ro.product.marketname");
    if market.trim().is_empty() {
        property(c"ro.product.model")
    } else {
        market
    }
}
