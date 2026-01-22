pub const BLOCK_SIZES: [usize; 4] = [256, 512, 1024, 2048];

pub fn optimal_block_size(data_size: usize) -> usize {
    let total_size = data_size + 16;
    for &size in &BLOCK_SIZES {
        if total_size <= size {
            return size;
        }
    }
    data_size
}

pub fn pad(data: &[u8], target_size: usize) -> Vec<u8> {
    if data.len() >= target_size {
        return data.to_vec();
    }

    let padding_needed = target_size - data.len();
    if padding_needed > 255 {
        return data.to_vec();
    }

    let mut result = Vec::with_capacity(target_size);
    result.extend_from_slice(data);

    let pad_byte = padding_needed as u8;
    result.resize(target_size, pad_byte);

    result
}

pub fn unpad(data: &[u8]) -> Vec<u8> {
    if data.is_empty() {
        return data.to_vec();
    }

    let last_byte = data[data.len() - 1];
    let padding_len = last_byte as usize;

    if padding_len == 0 || padding_len > data.len() {
        return data.to_vec();
    }

    let start = data.len() - padding_len;
    for &byte in &data[start..] {
        if byte != last_byte {
            return data.to_vec();
        }
    }

    data[0..start].to_vec()
}
