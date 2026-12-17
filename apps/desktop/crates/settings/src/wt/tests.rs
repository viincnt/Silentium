use super::*;

const SAMPLE: &str = r#"
{
    // The one that opens first.
    "defaultProfile": "{61c54bbd-c2c6-5271-96e7-009a87ff44bf}",
    "profiles": {
        "defaults": {},
        "list": [
            { "guid": "{61c54bbd-c2c6-5271-96e7-009a87ff44bf}", "name": "Windows PowerShell", "hidden": false },
            { "guid": "{0caa0dad-35be-5f56-a8ff-afceeeaa6101}", "name": "Command Prompt", },
            { "guid": "{aaaa}", "name": "Ubuntu", "source": "Windows.Terminal.Wsl" },
            { "guid": "{bbbb}", "name": "PowerShell", "source": "Windows.Terminal.PowershellCore" },
            { "guid": "{cccc}", "name": "Azure Cloud Shell", "source": "Windows.Terminal.Azure" },
            { "guid": "{dddd}", "name": "Git Bash", "commandline": "\"C:\\Program Files\\Git\\bin\\bash.exe\" -li", "startingDirectory": "%USERPROFILE%" },
            { "guid": "{eeee}", "name": "Hidden one", "commandline": "cmd.exe", "hidden": true }
        ]
    }, /* the end */
}
"#;

#[test]
fn reads_the_profiles_and_the_default() {
    let imported = parse(SAMPLE).unwrap();
    let names: Vec<_> = imported.profiles.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "Windows PowerShell",
            "Command Prompt",
            "Ubuntu",
            "PowerShell",
            "Git Bash"
        ]
    );
    assert_eq!(imported.default.as_deref(), Some("Windows PowerShell"));
}

#[test]
fn turns_each_kind_of_profile_into_a_command() {
    let profiles = parse(SAMPLE).unwrap().profiles;
    let run = |name: &str| {
        let p = profiles.iter().find(|p| p.name == name).unwrap();
        (
            p.shell.clone(),
            p.args.clone(),
            p.icon.clone(),
            p.dir.clone(),
        )
    };
    assert_eq!(run("Windows PowerShell").0, "powershell.exe");
    assert_eq!(run("Command Prompt").0, "cmd.exe");
    assert_eq!(
        run("Ubuntu"),
        (
            "wsl.exe".into(),
            vec!["-d".into(), "Ubuntu".into()],
            "ubuntu".into(),
            String::new()
        )
    );
    assert_eq!(run("PowerShell").0, "pwsh.exe");
    assert_eq!(
        run("Git Bash"),
        (
            "C:\\Program Files\\Git\\bin\\bash.exe".into(),
            vec!["-li".into()],
            "bash".into(),
            "~".into()
        )
    );
}

#[test]
fn the_old_layout_with_a_plain_list_works_too() {
    let imported =
        parse(r#"{ "profiles": [ { "guid": "{x}", "name": "A", "commandline": "cmd.exe" } ] }"#)
            .unwrap();
    assert_eq!(imported.profiles.len(), 1);
}

#[test]
fn something_else_is_refused() {
    assert!(parse("not json").is_none());
    assert!(parse("{}").is_none());
}

#[test]
fn comments_inside_strings_stay() {
    let imported = parse(r#"{ "profiles": { "list": [ { "guid": "g", "name": "a // b", "commandline": "x.exe" } ] } }"#).unwrap();
    assert_eq!(imported.profiles[0].name, "a // b");
}
