//! O espaço livre do disco de uma pasta, para o limite de disco em percentual (card CD-TLARS-021). A biblioteca padrão do Rust não o dá; sem crate externa (decisão D9) a leitura é uma única chamada a `statvfs` da libc que o Rust já liga, isolada aqui: a terceira peça `unsafe` do projeto (as outras são a hora local e o alocador contador).
//!
//! O espaço é o que o usuário que roda o programa pode usar (`f_bavail`, que exclui a reserva do administrador), em bytes. A estrutura `statvfs` tem layouts diferentes no macOS (contadores de 32 bits) e no Linux de 64 bits (glibc e musl); fora desses dois a leitura não está implementada e devolve um erro que diz isso, nunca um valor inventado.

use std::path::Path;

/// Os bytes que o usuário pode gravar no disco de `folder`, ou o motivo de não saber.
pub fn free_bytes(folder: &Path) -> Result<u64, String> {
    imp::free_bytes(folder)
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[cfg(target_pointer_width = "64")]
mod imp {
    use std::ffi::CString;
    use std::os::raw::{c_char, c_int, c_ulong};
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    /// `struct statvfs` do macOS: `fsblkcnt_t` e `fsfilcnt_t` são `unsigned int`.
    #[cfg(target_os = "macos")]
    #[repr(C)]
    struct StatVfs {
        f_bsize: c_ulong,
        f_frsize: c_ulong,
        f_blocks: u32,
        f_bfree: u32,
        f_bavail: u32,
        f_files: u32,
        f_ffree: u32,
        f_favail: u32,
        f_fsid: c_ulong,
        f_flag: c_ulong,
        f_namemax: c_ulong,
    }

    /// `struct statvfs` do Linux de 64 bits (glibc e musl): contadores de 64 bits e reserva no fim.
    #[cfg(target_os = "linux")]
    #[repr(C)]
    struct StatVfs {
        f_bsize: c_ulong,
        f_frsize: c_ulong,
        f_blocks: u64,
        f_bfree: u64,
        f_bavail: u64,
        f_files: u64,
        f_ffree: u64,
        f_favail: u64,
        f_fsid: c_ulong,
        f_flag: c_ulong,
        f_namemax: c_ulong,
        reserved: [c_int; 6],
    }

    extern "C" {
        fn statvfs(path: *const c_char, buf: *mut StatVfs) -> c_int;
    }

    // Os tipos dos campos mudam de um sistema para o outro (32 bits no macOS, 64 no Linux): a
    // conversão é necessária num e inútil no outro.
    #[allow(clippy::useless_conversion)]
    pub fn free_bytes(folder: &Path) -> Result<u64, String> {
        let path = CString::new(folder.as_os_str().as_bytes())
            .map_err(|_| "the folder name has a NUL byte".to_string())?;
        let mut info = std::mem::MaybeUninit::<StatVfs>::zeroed();
        // SAFETY: `path` é uma string C válida durante a chamada; `info` tem o tamanho e o
        // alinhamento do `struct statvfs` do sistema (zerada, para a leitura de um campo que o
        // sistema não escrevesse não ser indefinida); `statvfs` só escreve nela e devolve -1 sem
        // escrever se falhar.
        let result = unsafe { statvfs(path.as_ptr(), info.as_mut_ptr()) };
        if result != 0 {
            return Err(std::io::Error::last_os_error().to_string());
        }
        // SAFETY: a chamada deu certo, então o sistema preencheu a estrutura.
        let info = unsafe { info.assume_init() };
        let unit = if info.f_frsize != 0 {
            info.f_frsize
        } else {
            info.f_bsize
        };
        u64::from(info.f_bavail)
            .checked_mul(u64::from(unit))
            .ok_or_else(|| "the free space does not fit in 64 bits".to_string())
    }
}

#[cfg(not(all(
    any(target_os = "macos", target_os = "linux"),
    target_pointer_width = "64"
)))]
mod imp {
    use std::path::Path;

    pub fn free_bytes(_folder: &Path) -> Result<u64, String> {
        Err("reading the free disk space is not implemented on this system".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_folder_is_an_error_that_says_why() {
        let error = free_bytes(Path::new("/definitely/not/a/folder/tlc-rs")).unwrap_err();
        assert!(!error.is_empty());
        if cfg!(any(target_os = "macos", target_os = "linux")) {
            assert!(error.contains("No such file or directory"), "{error}");
        }
    }

    #[test]
    fn a_folder_with_a_nul_byte_is_refused_not_measured() {
        if cfg!(any(target_os = "macos", target_os = "linux")) {
            let name = std::ffi::OsString::from("a\0b");
            assert!(free_bytes(Path::new(&name)).is_err());
        }
    }

    /// Compara com o `df` do sistema: se a estrutura estivesse com o layout errado, o valor
    /// destoaria muito (a margem cobre o que outros programas gravam durante o teste).
    #[test]
    fn the_free_space_of_a_real_folder_agrees_with_df() {
        if !cfg!(any(target_os = "macos", target_os = "linux")) {
            return;
        }
        let folder = std::env::temp_dir();
        let measured = free_bytes(&folder).expect("ler o espaço livre da pasta temporária");
        let Ok(output) = std::process::Command::new("df")
            .arg("-Pk")
            .arg(&folder)
            .output()
        else {
            return;
        };
        let text = String::from_utf8_lossy(&output.stdout).into_owned();
        let Some(available_kib) = text
            .lines()
            .nth(1)
            .and_then(|line| line.split_whitespace().nth(3))
            .and_then(|field| field.parse::<u64>().ok())
        else {
            return;
        };
        let reference = available_kib * 1024;
        println!("statvfs: {measured} bytes, df: {reference} bytes");
        let margin = 1 << 30;
        assert!(
            measured.abs_diff(reference) <= margin,
            "statvfs deu {measured} bytes e o df {reference}"
        );
    }
}
