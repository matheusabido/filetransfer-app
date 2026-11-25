use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone)]
pub struct File {
    pub path: PathBuf,
    pub is_dir: bool,
}

pub fn get_files_from(path: &str) -> Result<Vec<File>, Box<dyn std::error::Error>> {
    let mut result: Vec<File> = fs::read_dir(path)?
        .filter_map(Result::ok)
        .map(|f| File {
            is_dir: f.file_type().is_ok_and(|f| f.is_dir()),
            path: f.path(),
        })
        .collect();

    result.sort_by(|a, b| {
        if a.is_dir != b.is_dir {
            b.is_dir.cmp(&a.is_dir)
        } else {
            a.path.cmp(&b.path)
        }
    });

    let dir = Path::new(path);
    if dir.parent().is_some() {
        result.insert(
            0,
            File {
                path: dir.join(".."),
                is_dir: true,
            },
        );
    }

    Ok(result)
}
