use flate2::Compression;
use flate2::write::DeflateEncoder;
use flate2::read::DeflateDecoder;
use std::io::Write;
use std::io::Read;

pub const COMPRESSION_THRESHOLD_BYTES: usize = 100;

pub fn should_compress(data: &[u8]) -> bool {
    if data.len() < COMPRESSION_THRESHOLD_BYTES {
        return false;
    }

    let mut byte_frequency = [0u32; 256];
    for &b in data {
        byte_frequency[b as usize] += 1;
    }

    let unique_bytes = byte_frequency.iter().filter(|&&count| count > 0).count();
    let unique_byte_ratio = (unique_bytes as f64) / (data.len().min(256) as f64);

    unique_byte_ratio < 0.9
}

pub fn compress(data: &[u8]) -> Option<Vec<u8>> {
    if !should_compress(data) {
        return None;
    }

    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
    if encoder.write_all(data).is_err() {
        return None;
    }
    match encoder.finish() {
        Ok(compressed) => {
            if !compressed.is_empty() && compressed.len() < data.len() {
                Some(compressed)
            } else {
                None
            }
        }
        Err(_) => None,
    }
}

pub fn decompress(compressed_data: &[u8], original_size: usize) -> Option<Vec<u8>> {
    let mut decoder = DeflateDecoder::new(compressed_data);
    let mut decompressed = Vec::with_capacity(original_size);

    if decoder.read_to_end(&mut decompressed).is_ok() {
        if decompressed.len() == original_size {
            return Some(decompressed);
        } else if !decompressed.is_empty() {
             return Some(decompressed);
        }
    }

    use flate2::read::ZlibDecoder;
    let mut decoder = ZlibDecoder::new(compressed_data);
    let mut decompressed = Vec::with_capacity(original_size);
    if decoder.read_to_end(&mut decompressed).is_ok() {
         return Some(decompressed);
    }

    None
}
