use std::fs;

use crate::sandbox::{Sandbox, print_variable};

#[test]
fn a_typed_value_reaches_the_program_until_it_is_unset() {
    let sandbox = Sandbox::with_project();
    sandbox.set(&["E2E_TOKEN"], "typed-value");

    assert_eq!(sandbox.variable("E2E_TOKEN"), "typed-value");

    sandbox.succeed(&["unset", "E2E_TOKEN"]);

    assert_ne!(sandbox.variable("E2E_TOKEN"), "typed-value");
    assert!(!sandbox.run(&["unset", "E2E_TOKEN"]).status.success());
}

#[test]
fn refuses_a_value_that_is_not_typed_at_a_terminal() {
    let sandbox = Sandbox::with_project();

    let output = sandbox.run(&["set", "E2E_TOKEN"]);

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("needs a person at a terminal"));
}

#[test]
fn returns_the_exit_code_of_the_program() {
    let sandbox = Sandbox::with_project();
    let shell = if cfg!(windows) { "cmd" } else { "sh" };
    let flag = if cfg!(windows) { "/C" } else { "-c" };

    let output = sandbox.run(&["exec", "--", shell, flag, "exit 3"]);

    assert_eq!(output.status.code(), Some(3));
}

#[test]
fn a_locked_environment_runs_only_with_its_passphrase() {
    let sandbox = Sandbox::with_project();
    let mut add = sandbox.terminal(&["env", "add", "prod"]);
    add.expect("New passphrase:");
    add.send("correct horse\r");
    add.expect("Repeat passphrase:");
    add.send("correct horse\r");
    let (success, screen) = add.finish();
    assert!(success, "{screen}");
    sandbox.set(&["E2E_TOKEN", "-e", "prod"], "live-value");
    let [shell, flag, script] = print_variable("E2E_TOKEN");
    let exec = ["exec", "-e", "prod", "--", &shell, &flag, &script];

    for (passphrase, allowed) in [("wrong horse", false), ("correct horse", true)] {
        let mut terminal = sandbox.terminal(&exec);
        terminal.expect("Passphrase:");
        terminal.send(&format!("{passphrase}\r"));
        let (success, screen) = terminal.finish();

        assert_eq!(success, allowed, "{screen}");
        assert_eq!(screen.contains("live-value"), allowed, "{screen}");
    }
}

#[test]
fn imports_the_picked_keys_and_removes_them_from_the_file() {
    let sandbox = Sandbox::with_project();
    let file = sandbox.path(".env");
    fs::write(&file, "E2E_FIRST=moved-value\nE2E_SECOND=kept-value\n").unwrap();

    let mut terminal = sandbox.terminal(&["import"]);
    terminal.expect("E2E_SECOND");
    terminal.send(" ");
    terminal.send("\r");
    terminal.expect("[y/N]");
    terminal.send("y\r");
    let (success, screen) = terminal.finish();

    assert!(success, "{screen}");
    assert!(!screen.contains("moved-value"), "{screen}");
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "E2E_SECOND=kept-value\n"
    );
    assert_eq!(sandbox.variable("E2E_FIRST"), "moved-value");
    assert_ne!(sandbox.variable("E2E_SECOND"), "kept-value");
}

#[test]
fn the_manage_screen_stores_a_key_without_showing_it() {
    let sandbox = Sandbox::with_project();

    let mut terminal = sandbox.terminal(&[]);
    terminal.expect("rhs: dev");
    terminal.send("n");
    terminal.expect("new key name");
    terminal.send("E2E_TOKEN\r");
    terminal.expect("value for E2E_TOKEN");
    terminal.send("screen-value\r");
    terminal.expect("••••••••");
    terminal.send("q");
    let (success, screen) = terminal.finish();

    assert!(success, "{screen}");
    assert!(!screen.contains("screen-value"), "{screen}");
    assert_eq!(sandbox.variable("E2E_TOKEN"), "screen-value");
}

#[test]
fn a_copied_project_file_needs_confirmation() {
    let sandbox = Sandbox::with_project();
    fs::create_dir(sandbox.path("copy")).unwrap();
    fs::copy(sandbox.path(".rhs"), sandbox.path("copy/.rhs")).unwrap();
    let args = ["unset", "E2E_TOKEN"];

    let output = sandbox.run_in("copy", &args);

    assert!(String::from_utf8_lossy(&output.stderr).contains("needs a person at a terminal"));

    for (answer, expected) in [("n", "notallowed"), ("y", "isnotstored")] {
        let mut terminal = sandbox.terminal_in("copy", &args);
        terminal.expect("Allow it?");
        terminal.send(&format!("{answer}\r"));
        let (_, screen) = terminal.finish();

        assert!(screen.contains(expected), "{screen}");
    }
}

#[test]
fn a_server_runs_from_an_exported_bundle() {
    let developer = Sandbox::with_project();
    let server = Sandbox::new();
    developer.set(&["E2E_TOKEN"], "server-value");
    let public_key = server.succeed(&["keygen", "--output", "key"]);
    fs::write(developer.path("server.pub"), public_key).unwrap();

    developer.succeed(&["export", "--to", "server.pub", "--output", "bundle"]);
    fs::copy(developer.path("bundle"), server.path("bundle")).unwrap();

    let [shell, flag, script] = print_variable("E2E_TOKEN");

    let output = server.succeed(&[
        "exec", "--bundle", "bundle", "--key", "key", "--", &shell, &flag, &script,
    ]);

    assert_eq!(output.trim(), "server-value");
}

#[test]
fn lists_a_key_with_an_empty_value_without_a_mask() {
    let sandbox = Sandbox::with_project();
    let mut set = sandbox.terminal(&["set", "E2E_BLANK"]);
    set.expect("(hidden):");
    set.send("\r");
    let (success, screen) = set.finish();
    assert!(success, "{screen}");

    let mut terminal = sandbox.terminal(&[]);
    terminal.expect("E2E_BLANK");
    terminal.send("q");
    let (success, screen) = terminal.finish();

    assert!(success, "{screen}");
    assert!(!screen.contains('•'), "{screen}");
}

#[test]
fn emptying_a_stored_value_needs_confirmation() {
    let sandbox = Sandbox::with_project();
    sandbox.set(&["E2E_TOKEN"], "typed-value");

    for (answer, kept) in [("n", true), ("y", false)] {
        let mut terminal = sandbox.terminal(&["set", "E2E_TOKEN"]);
        terminal.expect("(hidden):");
        terminal.send("\r");
        terminal.expect("[y/N]");
        terminal.send(&format!("{answer}\r"));
        let (success, screen) = terminal.finish();

        assert_eq!(success, !kept, "{screen}");
        assert_eq!(sandbox.variable("E2E_TOKEN") == "typed-value", kept);
    }
}

#[test]
fn reports_a_program_that_cannot_start() {
    let sandbox = Sandbox::with_project();
    let program = sandbox.broken_program();
    let public_key = sandbox.succeed(&["keygen", "--output", "key"]);
    fs::write(sandbox.path("server.pub"), public_key).unwrap();
    sandbox.succeed(&["export", "--to", "server.pub", "--output", "bundle"]);
    let from_vault = ["exec", "--", &program];
    let from_bundle = ["exec", "--bundle", "bundle", "--key", "key", "--", &program];

    for args in [&from_vault[..], &from_bundle[..]] {
        let output = sandbox.run(args);

        let errors = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success());
        assert!(errors.contains("cannot start the command"), "{errors}");
    }
}

#[test]
fn imports_nothing_when_no_key_can_be_or_is_picked() {
    let sandbox = Sandbox::with_project();
    let file = sandbox.path(".env");
    let reference = "E2E_URL=$E2E_HOST\n";
    fs::write(&file, reference).unwrap();

    let output = sandbox.succeed(&["import"]);

    assert!(output.contains("E2E_URL"), "{output}");
    assert!(output.contains("Nothing imported."), "{output}");
    assert_eq!(fs::read_to_string(&file).unwrap(), reference);

    let plain = "E2E_TOKEN=file-value\n";
    fs::write(&file, plain).unwrap();
    let mut terminal = sandbox.terminal(&["import"]);
    terminal.expect("E2E_TOKEN");
    terminal.send("\r");
    let (success, screen) = terminal.finish();

    assert!(success, "{screen}");
    assert!(screen.contains("Nothingimported."), "{screen}");
    assert_eq!(fs::read_to_string(&file).unwrap(), plain);
    assert_ne!(sandbox.variable("E2E_TOKEN"), "file-value");
}

#[cfg(target_os = "linux")]
#[test]
fn suggests_a_passphrase_environment_without_a_keychain() {
    let stored = Sandbox::with_project();
    let fresh = Sandbox::new();

    for (sandbox, args) in [(&fresh, &["init"][..]), (&stored, &["exec", "--", "true"])] {
        let output = sandbox.run_without_keychain(args);

        let errors = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success());
        assert!(errors.contains("Use a passphrase environment"), "{errors}");
    }
}
