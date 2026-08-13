use std::path::{Path, PathBuf};

use rocket::fs::NamedFile;

pub struct Frontend {
    dir: PathBuf,
}

impl Frontend {
    pub fn initialize(dir: PathBuf) -> Frontend {
        Frontend { dir }
    }

    pub async fn get(&self, path: &Path) -> Option<NamedFile> {
        if path.as_os_str().is_empty() {
            NamedFile::open(self.dir.join("index.html"))
        } else {
            NamedFile::open(self.dir.join(path))
        }
        .await
        .ok()
    }
}
