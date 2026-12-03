use super::*;

/// Os valores de referência do `java.util.zip.CRC32` (o vetor de teste do zlib e duas cadeias
/// medidas com o jar).
#[test]
fn the_crc32_matches_java_util_zip_crc32() {
    assert_eq!(crc32(b""), 0);
    assert_eq!(checksum(""), "0");
    assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    assert_eq!(checksum("123456789"), "cbf43926");
}

/// `Long.toHexString` não preenche: um valor com zero à esquerda perde o zero.
#[test]
fn the_hexadecimal_has_no_zero_padding() {
    assert_eq!(checksum("a"), "e8b7be43");
    assert_eq!(format!("{:x}", 0x00ff_u32), "ff");
}
