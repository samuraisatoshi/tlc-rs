//! Presença de um arquivo no disco, sem abri-lo: o `doctor` precisa distinguir "não existe" de
//! "existe e não dá para ler".

use std::path::Path;

use crate::domain::ports::FileProbe;

pub struct FsProbe;

impl FileProbe for FsProbe {
    fn is_file(&self, path: &Path) -> bool {
        path.is_file()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::scratch_dir;

    #[test]
    fn a_created_file_is_a_file_and_a_folder_or_a_missing_path_is_not() {
        let dir = scratch_dir("fs-probe");
        let file = dir.join("tla2tools.jar");
        std::fs::write(&file, b"nao e jar").expect("criar o arquivo");
        assert!(FsProbe.is_file(&file));
        assert!(!FsProbe.is_file(&dir));
        assert!(!FsProbe.is_file(&dir.join("nao-existe.jar")));
    }
}
