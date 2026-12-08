use std::ffi::OsString;
use std::path::PathBuf;
use std::process;

use anyhow::Result;
use clap::{Args, Parser, Subcommand};
use rhs::{commands, vault};

#[derive(Parser)]
#[command(
    name = "rhs",
    version,
    about = "Keep project secrets out of files",
    after_help = "Run `rhs` without a command to manage keys in the terminal.
Run `rhs help <COMMAND>` for the details of a command.

Examples:
  rhs init
  rhs set STRIPE_KEY
  rhs exec pnpm run dev"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Args)]
struct Environment {
    #[arg(short = 'e', long, default_value = vault::DEFAULT_ENVIRONMENT, help = "Environment")]
    env: String,
}

#[derive(Subcommand)]
enum Command {
    #[command(about = "Create the project in this folder")]
    Init,
    #[command(about = "Store a key, asking for its value")]
    Set {
        #[arg(help = "Key name, such as STRIPE_KEY")]
        name: String,
        #[command(flatten)]
        environment: Environment,
    },
    #[command(about = "Delete a key")]
    Unset {
        #[arg(help = "Key name")]
        name: String,
        #[command(flatten)]
        environment: Environment,
    },
    #[command(
        about = "Run a command with the keys in its environment",
        after_help = "Put options of rhs before the program; what follows it goes to the program.

Examples:
  rhs exec pnpm run dev
  rhs exec -e prod ./server
  rhs exec --bundle prod.rhsb --key /etc/rhs/key ./server"
    )]
    Exec {
        #[command(flatten)]
        environment: Environment,
        #[arg(
            long,
            requires = "key",
            conflicts_with = "env",
            help = "Exported file to read instead of the vault"
        )]
        bundle: Option<PathBuf>,
        #[arg(long, requires = "bundle", help = "Private key for the bundle")]
        key: Option<PathBuf>,
        #[arg(
            required = true,
            trailing_var_arg = true,
            allow_hyphen_values = true,
            help = "Program to run, followed by its arguments"
        )]
        command: Vec<OsString>,
    },
    #[command(subcommand, about = "Manage environments")]
    Env(EnvCommand),
    #[command(about = "Import keys from a .env file")]
    Import {
        #[arg(default_value = ".env", help = "File to read")]
        file: PathBuf,
        #[command(flatten)]
        environment: Environment,
    },
    #[command(about = "Create a private key for a server")]
    Keygen {
        #[arg(
            short,
            long,
            default_value = "/etc/rhs/key",
            help = "New file for the private key"
        )]
        output: PathBuf,
    },
    #[command(about = "Encrypt an environment for a server")]
    Export {
        #[arg(long, help = "File with the public key of the server")]
        to: PathBuf,
        #[arg(short, long, help = "File for the encrypted bundle")]
        output: PathBuf,
        #[command(flatten)]
        environment: Environment,
    },
}

#[derive(Subcommand)]
enum EnvCommand {
    #[command(about = "Add an environment, locked with a passphrase")]
    Add {
        #[arg(help = "Environment name, using a-z, 0-9, - and _")]
        name: String,
        #[arg(long, help = "Unlock through the OS keychain without a passphrase")]
        open: bool,
    },
}

fn main() {
    let code = match run(Cli::parse()) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error:#}");

            1
        }
    };

    process::exit(code);
}

fn run(cli: Cli) -> Result<i32> {
    match cli.command {
        None => commands::manage::run()?,
        Some(Command::Init) => commands::init::run()?,
        Some(Command::Set { name, environment }) => commands::set::run(&environment.env, &name)?,
        Some(Command::Unset { name, environment }) => {
            commands::unset::run(&environment.env, &name)?
        }
        Some(Command::Exec {
            environment,
            bundle,
            key,
            command,
        }) => {
            return match (bundle, key) {
                (Some(bundle), Some(key)) => commands::exec::from_bundle(&bundle, &key, &command),
                _ => commands::exec::from_vault(&environment.env, &command),
            };
        }
        Some(Command::Env(EnvCommand::Add { name, open })) => commands::env::add(&name, open)?,
        Some(Command::Import { file, environment }) => {
            commands::import::run(&environment.env, &file)?
        }
        Some(Command::Keygen { output }) => commands::keygen::run(&output)?,
        Some(Command::Export {
            to,
            output,
            environment,
        }) => commands::export::run(&environment.env, &to, &output)?,
    }

    Ok(0)
}

#[cfg(test)]
mod tests {
    use clap::{Command, CommandFactory, Parser};

    use super::Cli;

    fn assert_described(command: &Command) {
        for argument in command.get_arguments() {
            let name = command.get_name();
            assert!(
                argument.get_help().is_some(),
                "{name}: {}",
                argument.get_id()
            );
        }

        command.get_subcommands().for_each(assert_described);
    }

    #[test]
    fn describes_every_argument() {
        assert_described(&Cli::command());
    }

    #[test]
    fn defines_a_valid_command_line() {
        Cli::command().debug_assert();
        assert!(Cli::try_parse_from(["rhs", "set", "TOKEN", "-e", "prod"]).is_ok());
        assert!(Cli::try_parse_from(["rhs", "set", "TOKEN", "value"]).is_err());
        assert!(Cli::try_parse_from(["rhs", "exec", "npm", "run", "--silent"]).is_ok());
    }
}
