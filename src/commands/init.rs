use anyhow::Result;

use crate::project::{FILE_NAME, Project};
use crate::prompt;
use crate::vault::{DEFAULT_ENVIRONMENT, Protection, Vault};

/// Creates the project here, or registers an existing `.rhs` file on this machine.
pub fn run() -> Result<()> {
    let folder = std::env::current_dir()?;
    let vault = Vault::open_default()?;

    let here = std::fs::canonicalize(&folder)?;

    let project = match Project::find(&folder)?.filter(|project| project.folder == here) {
        Some(project) => project,
        None => {
            let project = Project::new(&folder)?;
            let ignored = project.ignore()?;
            project.write()?;

            if ignored {
                println!("Created {FILE_NAME} and listed it in .gitignore.");
            } else {
                println!("Created {FILE_NAME}. It holds no secrets.");
            }

            project
        }
    };

    if vault.project_name(&project.id)?.is_none() {
        project.register(&vault)?;
    }

    project.trust(&vault, prompt::confirm)?;

    if vault.environments(&project.id)?.is_empty() {
        vault.add_environment(&project.id, DEFAULT_ENVIRONMENT, Protection::Open)?;
    }

    println!("Project is ready.");

    Ok(())
}
