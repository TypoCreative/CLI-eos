use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};

struct TestHome(PathBuf);

impl TestHome {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("eos-{name}-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path.canonicalize().unwrap())
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_eos"))
            .env("HOME", &self.0)
            .env("USERPROFILE", &self.0)
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap()
    }

    fn skill(&self) -> PathBuf {
        self.0.join(".agents/skills/eos")
    }
}

impl Drop for TestHome {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn help_describes_commands_and_options_without_setup() {
    let home = TestHome::new("help");
    let help = |args: &[&str]| {
        let out = home.run(args);
        assert!(out.status.success(), "{args:?} {out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    let overview = help(&["help"]);
    assert_eq!(help(&["--help"]), overview);
    assert_eq!(help(&["-h"]), overview);
    for command in [
        "setup",
        "sync",
        "update",
        "status",
        "doctor",
        "init",
        "handoff",
        "resume",
        "help",
        "--version",
    ] {
        assert!(
            overview.lines().any(|line| line
                .split_once(command)
                .is_some_and(|(_, text)| text.split_whitespace().count() >= 2)),
            "Missing description for {command} in {overview}"
        );
    }

    let init = help(&["help", "init"]);
    assert_eq!(help(&["init", "--help"]), init);
    assert_eq!(help(&["init", "-h"]), init);
    for option in ["--mcp", "--skills", "--rules", "--shared"] {
        assert!(init.contains(option), "Missing {option} in {init}");
    }
    assert!(init.contains("eos init --"), "Missing example in {init}");
    for cmd in [
        "setup", "sync", "doctor", "status", "handoff", "resume", "update",
    ] {
        assert_eq!(help(&[cmd, "--help"]), help(&["help", cmd]));
    }
    let update = help(&["help", "update"]);
    assert!(update.contains("--path"));
    assert!(update.contains("--github"));
    assert!(!home.run(&["help", "unknown"]).status.success());
    assert_eq!(fs::read_dir(&home.0).unwrap().count(), 0);
}

#[test]
fn update_rejects_invalid_sources_and_non_installed_binary() {
    let home = TestHome::new("update");
    for args in [
        &["update", "--path"][..],
        &["update", "--github", "--path", "."],
        &["update", "--github"],
        &["update", "--path", "."],
        &["update", "--path", env!("CARGO_MANIFEST_DIR")],
    ] {
        let out = home.run(args);
        assert!(!out.status.success(), "{args:?} {out:?}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("eos update"));
    }
    assert_eq!(fs::read_dir(&home.0).unwrap().count(), 0);
}

#[test]
fn fresh_setup_installs_one_self_contained_skill() {
    let home = TestHome::new("fresh");
    assert!(!home.run(&["status"]).status.success());
    assert_eq!(fs::read_dir(&home.0).unwrap().count(), 0);
    for cmd in ["setup", "setup", "sync", "doctor", "status"] {
        let out = home.run(&[cmd]);
        assert!(out.status.success(), "{out:?}");
        assert_eq!(fs::read_dir(&home.0).unwrap().count(), 1);
        assert!(!home.skill().is_symlink());
        assert_eq!(
            fs::read_to_string(home.skill().join("SKILL.md")).unwrap(),
            include_str!("../skills/eos/SKILL.md")
        );
    }
}

#[test]
fn preserves_custom_skill_and_local_edits() {
    let home = TestHome::new("custom");
    fs::create_dir_all(home.skill()).unwrap();
    let skill = home.skill().join("SKILL.md");
    fs::write(&skill, "custom").unwrap();
    assert!(!home.run(&["setup"]).status.success());
    assert_eq!(fs::read_to_string(&skill).unwrap(), "custom");

    fs::remove_dir_all(home.skill()).unwrap();
    assert!(home.run(&["setup"]).status.success());
    fs::write(&skill, "personal edit").unwrap();
    assert!(!home.run(&["sync"]).status.success());
    assert_eq!(fs::read_to_string(skill).unwrap(), "personal edit");
}

#[test]
fn simultaneous_setups_converge() {
    let home = TestHome::new("parallel");
    let gate = std::sync::Barrier::new(8);
    std::thread::scope(|scope| {
        let jobs: Vec<_> = (0..8)
            .map(|_| {
                scope.spawn(|| {
                    gate.wait();
                    home.run(&["setup"])
                })
            })
            .collect();
        for job in jobs {
            let out = job.join().unwrap();
            assert!(out.status.success(), "{out:?}");
        }
    });
    assert_eq!(
        fs::read_dir(home.skill().parent().unwrap())
            .unwrap()
            .count(),
        1
    );
}

#[cfg(unix)]
#[test]
fn migrates_legacy_links_and_keeps_project_data() {
    use std::os::unix::fs::symlink;
    let home = TestHome::new("legacy");
    let old = home.0.join(".local/share/eos/skills/eos");
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("skills/eos");
    let project_data = home.0.join(".local/share/eos/projects");
    fs::create_dir_all(old.parent().unwrap()).unwrap();
    fs::create_dir_all(home.skill().parent().unwrap()).unwrap();
    fs::create_dir(&project_data).unwrap();
    symlink(&source, &old).unwrap();
    symlink(&old, home.skill()).unwrap();
    assert!(home.run(&["status"]).status.success());
    let out = home.run(&["setup"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(fs::read_link(home.skill()).unwrap(), source);
    assert!(!old.is_symlink());
    assert!(project_data.is_dir());
}

#[cfg(unix)]
#[test]
fn dangling_unrelated_link_retains_its_target() {
    let home = TestHome::new("dangling");
    let missing = home.0.join("missing");
    fs::create_dir_all(home.skill().parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(&missing, home.skill()).unwrap();
    assert!(!home.run(&["setup"]).status.success());
    assert_eq!(fs::read_link(home.skill()).unwrap(), missing);
}
