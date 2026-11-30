use crate::fingerprinting::algorithm::fingerprint_samples;
use std::ffi::{c_char, CString};
use std::ptr;

/// Fingerprints 16 kHz mono PCM into the data URI Shazam accepts, or null; `sample_ms`
/// receives the signature duration. Free the result with `shazam_string_free`.
///
/// # Safety
/// `samples` must point to `count` readable `i16` values; `sample_ms` may be null.
#[no_mangle]
pub unsafe extern "C" fn shazam_signature_uri(samples: *const i16, count: usize, sample_ms: *mut u32) -> *mut c_char {
    if samples.is_null() {
        return ptr::null_mut();
    }
    let fingerprint = fingerprint_samples(std::slice::from_raw_parts(samples, count));
    if !sample_ms.is_null() {
        *sample_ms = fingerprint.duration_ms();
    }
    CString::new(fingerprint.to_data_uri()).map_or(ptr::null_mut(), CString::into_raw)
}

/// # Safety
/// `value` must come from `shazam_signature_uri` and must not be used afterwards.
#[no_mangle]
pub unsafe extern "C" fn shazam_string_free(value: *mut c_char) {
    if !value.is_null() {
        drop(CString::from_raw(value));
    }
}
