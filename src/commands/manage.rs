use anyhow::Result;

use super::current;
use crate::tui;

pub fn run() -> Result<()> {
    let (vault, project) = current()?;

    tui::manage(&vault, &project.id)
}
