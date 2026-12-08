use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

use tempfile::TempDir;

use crate::terminal::Terminal;

const RHS: &str = env!("CARGO_BIN_EXE_rhs");

/// A machine of its own: a home folder, a vault, test keys and a project folder.
pub struct Sandbox {
    root: TempDir,
}

impl Sandbox {
    pub fn new() -> Self {
        let root = TempDir::new().unwrap();

        for folder in ["home/AppData/Roaming", "home/AppData/Local", "project"] {
            fs::create_dir_all(root.path().join(folder)).unwrap();
        }

        Self { root }
    }

    /// A sandbox whose project folder is already initialised.
    pub fn with_project() -> Self {
        let sandbox = Self::new();
        sandbox.succeed(&["init"]);

        sandbox
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.root.path().join("project").join(name)
    }

    /// Runs `rhs` without a terminal.
    pub fn run(&self, args: &[&str]) -> Output {
        self.run_in("", args)
    }

    pub fn run_in(&self, folder: &str, args: &[&str]) -> Output {
        Command::new(RHS)
            .args(args)
            .envs(self.variables())
            .current_dir(self.path(folder))
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }

    /// Runs `rhs` against an operating system keychain that cannot be reached.
    #[cfg(target_os = "linux")]
    pub fn run_without_keychain(&self, args: &[&str]) -> Output {
        Command::new(RHS)
            .args(args)
            .envs(self.variables())
            .env_remove("RHS_TEST_KEYS")
            .env("DBUS_SESSION_BUS_ADDRESS", "unix:path=/nonexistent")
            .current_dir(self.path(""))
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }

    /// Writes a program that is found but fails to start.
    pub fn broken_program(&self) -> String {
        let name = if cfg!(windows) {
            "broken.exe"
        } else {
            "broken"
        };

        let path = self.path(name);
        fs::write(&path, "#!/nonexistent\n").unwrap();

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;

            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        }

        format!("./{name}")
    }

    /// Runs `rhs` without a terminal and returns what it printed.
    pub fn succeed(&self, args: &[&str]) -> String {
        let output = self.run(args);
        let errors = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{args:?} failed: {errors}");

        String::from_utf8(output.stdout).unwrap()
    }

    pub fn terminal(&self, args: &[&str]) -> Terminal {
        self.terminal_in("", args)
    }

    pub fn terminal_in(&self, folder: &str, args: &[&str]) -> Terminal {
        Terminal::start(RHS, args, &self.variables(), &self.path(folder))
    }

    /// Stores a value by typing it at the hidden prompt.
    pub fn set(&self, args: &[&str], value: &str) {
        let mut terminal = self.terminal(&[&["set"], args].concat());
        terminal.expect("(hidden):");
        terminal.send(&format!("{value}\r"));
        let (success, screen) = terminal.finish();

        assert!(success, "{screen}");
        assert!(!screen.contains(value), "{screen}");
    }

    /// Returns the value of a variable as seen by a program started by `rhs exec`.
    pub fn variable(&self, name: &str) -> String {
        let [shell, flag, script] = print_variable(name);
        let output = self.succeed(&["exec", "--", &shell, &flag, &script]);

        output.trim().to_string()
    }

    fn variables(&self) -> [(&'static str, PathBuf); 6] {
        let home = self.root.path().join("home");

        [
            ("HOME", home.clone()),
            ("USERPROFILE", home.clone()),
            ("APPDATA", home.join("AppData/Roaming")),
            ("LOCALAPPDATA", home.join("AppData/Local")),
            ("XDG_DATA_HOME", home.join("data")),
            ("RHS_TEST_KEYS", home.join("keys")),
        ]
    }
}

/// A shell command that prints one environment variable.
pub fn print_variable(name: &str) -> [String; 3] {
    let (shell, flag, script) = if cfg!(windows) {
        ("cmd", "/C", format!("echo %{name}%"))
    } else {
        ("sh", "-c", format!("echo ${name}"))
    };

    [shell.into(), flag.into(), script]
}
