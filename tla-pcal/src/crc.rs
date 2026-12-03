//! O CRC32 do `pcal.Validator` (`Validator.java:288-292`): CRC-32 IEEE sobre os bytes da cadeia,
//! devolvido como `Long.toHexString` — hexadecimal minúsculo, sem zero à esquerda.
//!
//! O jar usa `java.util.zip.CRC32`; aqui é o mesmo polinômio refletido (0xEDB88320), com o valor
//! inicial e o xor final de 0xFFFFFFFF.

/// O valor do CRC32 dos bytes, como o `CRC32.getValue()` do Java.
pub fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// `Validator.checksum(String)`: o CRC32 em hexadecimal minúsculo, sem zero à esquerda.
pub fn checksum(text: &str) -> String {
    format!("{:x}", crc32(text.as_bytes()))
}

#[cfg(test)]
mod tests;
