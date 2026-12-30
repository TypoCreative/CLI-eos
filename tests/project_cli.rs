use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

struct Workspace(PathBuf);

impl Workspace {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("eos-{name}-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path.canonicalize().unwrap())
    }

    fn run(&self, cwd: &Path, args: &[&str], input: &[u8]) -> Output {
        let mut process = Command::new(env!("CARGO_BIN_EXE_eos"))
            .env("HOME", &self.0)
            .env("USERPROFILE", &self.0)
            .current_dir(cwd)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        process.stdin.take().unwrap().write_all(input).unwrap();
        process.wait_with_output().unwrap()
    }
}
impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn nested_init_validates_flags_before_creating_profile() {
    let work = Workspace::new("init-options");
    let project = work.0.join("project");
    let sub = project.join("src");
    fs::create_dir_all(&sub).unwrap();
    fs::create_dir(project.join(".git")).unwrap();
    assert!(!work
        .run(&sub, &["init", "--skills", "--shared"], b"")
        .status
        .success());
    assert!(!project.join(".eos").exists());
    assert!(!sub.join(".eos").exists());
    assert!(work
        .run(&sub, &["init", "--mcp", "expo,github", "--shared"], b"")
        .status
        .success());
    let profile = fs::read_to_string(project.join(".eos/project.toml")).unwrap();
    assert!(profile.contains("shared_handoff = true"));
    assert!(profile.contains("mcp = [\"expo\", \"github\"]"));
    assert!(!sub.join(".eos").exists());
    assert!(!work.run(&sub, &["init"], b"").status.success());
    assert_eq!(
        fs::read_to_string(project.join(".eos/project.toml")).unwrap(),
        profile
    );
}

#[test]
fn cli_reports_version_help_and_unknown_commands() {
    let work = Workspace::new("arguments");
    let result = work.run(&work.0, &["--version"], b"");
    assert!(result.status.success());
    assert_eq!(
        String::from_utf8(result.stdout).unwrap().trim(),
        format!("eos {}", env!("CARGO_PKG_VERSION"))
    );
    assert!(work.run(&work.0, &["--help"], b"").status.success());
    assert!(!work.run(&work.0, &["stauts"], b"").status.success());
    assert_eq!(fs::read_dir(&work.0).unwrap().count(), 0);
}

#[test]
fn handoff_roundtrip_preserves_note_bytes_and_project_scope() {
    let work = Workspace::new("handoff");
    let a = work.0.join("a");
    let b = work.0.join("b");
    let src = a.join("src");
    fs::create_dir_all(&src).unwrap();
    fs::create_dir(&b).unwrap();
    assert!(work.run(&a, &["init", "--shared"], b"").status.success());
    assert!(work.run(&b, &["init"], b"").status.success());
    let missing = work.run(&src, &["resume"], b"");
    assert!(
        String::from_utf8_lossy(&missing.stderr).contains("No handoff saved"),
        "{missing:?}"
    );
    let saved = work.run(&src, &["handoff"], b"last verified task\n");
    assert!(saved.status.success(), "{saved:?}");
    assert_eq!(
        work.run(&a, &["resume"], b"").stdout,
        b"last verified task\n"
    );
    assert!(!work.run(&b, &["resume"], b"").status.success());
    assert!(!work
        .run(&b, &["handoff"], b"wrong project")
        .status
        .success());
    assert!(work.run(&a, &["handoff"], b"updated").status.success());
    assert_eq!(work.run(&src, &["resume"], b"").stdout, b"updated");
}

#[test]
fn concurrent_first_handoffs_publish_one_complete_note() {
    let work = Workspace::new("parallel-handoff");
    let project = work.0.join("project");
    fs::create_dir(&project).unwrap();
    assert!(work
        .run(&project, &["init", "--shared"], b"")
        .status
        .success());
    let notes: Vec<_> = (0..8).map(|n| format!("agent {n}\n").repeat(128)).collect();
    let barrier = std::sync::Barrier::new(notes.len());
    std::thread::scope(|scope| {
        for note in &notes {
            scope.spawn(|| {
                barrier.wait();
                let saved = work.run(&project, &["handoff"], note.as_bytes());
                assert!(saved.status.success(), "{saved:?}");
            });
        }
    });
    let resumed = work.run(&project, &["resume"], b"");
    assert!(resumed.status.success(), "{resumed:?}");
    assert!(notes.iter().any(|note| note.as_bytes() == resumed.stdout));
}
