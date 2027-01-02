use {
    crate::*,
    anyhow::Result,
    std::path::{
        Path,
        PathBuf,
    },
};

/// An ignorer excluding a list of files, given by their absolute path
#[derive(Default)]
pub struct PathsIgnorer {
    paths: Vec<PathBuf>,
}

impl PathsIgnorer {
    pub fn add(
        &mut self,
        path: PathBuf,
    ) {
        self.paths.push(path);
    }
}

impl Ignorer for PathsIgnorer {
    fn excludes(
        &mut self,
        path: &Path,
    ) -> Result<bool> {
        Ok(self.paths.iter().any(|excluded| excluded == path))
    }
}
