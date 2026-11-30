pub mod algorithm;
#[cfg(feature = "python")]
pub mod communication;
#[cfg(feature = "decode")]
pub mod decode;
#[cfg(feature = "decode")]
pub mod opus_decoder;
#[cfg(feature = "decode")]
pub mod resample;
pub mod signature_format;

// The probes are the ones `tests/` uses; `tests/data/generate.sh` regenerates them.
#[cfg(all(test, feature = "decode"))]
pub(crate) const DATA_DIRECTORY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data");

#[cfg(all(test, feature = "decode"))]
pub(crate) fn probe_path(name: &str) -> std::path::PathBuf {
    std::path::Path::new(DATA_DIRECTORY).join(name)
}
