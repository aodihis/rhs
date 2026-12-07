use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use uuid::Uuid;

use crate::vault::Vault;

pub const FILE_NAME: &str = ".rhs";

/// A project found through its `.rhs` file.
pub struct Project {
    pub id: String,
    pub folder: PathBuf,
}

impl Project {
    /// Finds the nearest `.rhs` file in `start` or its parents.
    pub fn find(start: &Path) -> Result<Option<Self>> {
        let start = fs::canonicalize(start)?;

        let Some(folder) = start
            .ancestors()
            .find(|folder| folder.join(FILE_NAME).is_file())
        else {
            return Ok(None);
        };

        let text = fs::read_to_string(folder.join(FILE_NAME))?;
        let id = Uuid::parse_str(text.trim()).context("`.rhs` does not hold a project id")?;

        Ok(Some(Self {
            id: id.to_string(),
            folder: folder.to_path_buf(),
        }))
    }

    pub fn new(folder: &Path) -> Result<Self> {
        Ok(Self {
            id: Uuid::new_v4().to_string(),
            folder: fs::canonicalize(folder)?,
        })
    }

    pub fn write(&self) -> Result<()> {
        fs::write(self.folder.join(FILE_NAME), format!("{}\n", self.id))?;

        Ok(())
    }

    pub fn name(&self) -> String {
        self.folder
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "project".into())
    }

    pub fn register(&self, vault: &Vault) -> Result<()> {
        vault.create_project(&self.id, &self.name())?;

        vault.add_folder(&self.id, &self.folder.to_string_lossy())
    }

    /// Records this folder for the project after `confirm` accepts it, if it is new.
    pub fn trust(&self, vault: &Vault, confirm: impl FnOnce(&str) -> Result<bool>) -> Result<()> {
        let name = vault
            .project_name(&self.id)?
            .context("unknown project. Run `rhs init`")?;

        let folder = self.folder.to_string_lossy();

        if vault.has_folder(&self.id, &folder)? {
            return Ok(());
        }

        let shown = folder
            .trim_start_matches(r"\\?\")
            .replace(char::is_control, "?");

        let question = format!("{shown} asks for the keys of project {name:?}. Allow it?");

        if !confirm(&question)? {
            bail!("this folder is not allowed to use the project");
        }

        vault.add_folder(&self.id, &folder)
    }
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::Project;
    use crate::vault::tests::vault;

    #[test]
    fn finds_the_project_from_a_subfolder() {
        let root = TempDir::new().unwrap();
        let project = Project::new(root.path()).unwrap();
        project.write().unwrap();
        let nested = root.path().join("a/b");
        std::fs::create_dir_all(&nested).unwrap();

        let found = Project::find(&nested).unwrap().unwrap();

        assert_eq!(found.id, project.id);
        assert_eq!(found.folder, project.folder);
    }

    #[test]
    fn asks_once_before_a_new_folder_gets_the_keys() {
        let (_data, vault) = vault();
        let root = TempDir::new().unwrap();
        let mut project = Project::new(root.path()).unwrap();
        project.id = "p".into();

        assert!(project.trust(&vault, |_| Ok(false)).is_err());
        assert!(project.trust(&vault, |_| Ok(true)).is_ok());
        assert!(project.trust(&vault, |_| Ok(false)).is_ok());
    }
}
