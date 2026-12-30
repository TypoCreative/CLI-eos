mod help;
mod install;
mod update;

const CHECK_SHARED: &str = r#"
import sys
if sys.version_info < (3, 11):
    sys.exit(3)
import tomllib
try:
    with open(sys.argv[1], "rb") as profile:
        allowed = tomllib.load(profile).get("shared_handoff") is True
except (ValueError, OSError):
    sys.exit(2)
sys.exit(0 if allowed else 1)
"#;
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use std::{
    env, fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::Command,
};

fn create(p: &Path, s: &str) -> io::Result<()> {
    let mut options = fs::OpenOptions::new();
    options.create_new(true).write(true);
    #[cfg(unix)]
    options.mode(0o600);
    options.open(p)?.write_all(s.as_bytes())
}
// Serialize the first write to the root marker across concurrent AI clients.
// Existing v0.2 marker files use the same path and UTF-8 contents.
fn claim_project(marker: &Path, project: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let path = project.to_str().ok_or("Invalid project path")?;
    let mut options = fs::OpenOptions::new();
    options.create(true).truncate(false).read(true).write(true);
    #[cfg(unix)]
    options.mode(0o600);
    let mut file = options.open(marker)?;
    file.lock()?;
    let mut stored = String::new();
    file.read_to_string(&mut stored)?;
    if stored.is_empty() {
        file.write_all(path.as_bytes())?;
    } else if stored != path {
        return Err("Project mismatch".into());
    }
    Ok(())
}
fn root(home: &Path) -> io::Result<PathBuf> {
    let cwd = env::current_dir()?.canonicalize()?;
    for p in cwd.ancestors() {
        if p == home || p.parent().is_none() {
            break;
        }
        if p.join(".eos/project.toml").is_file() || p.join(".git").exists() {
            return Ok(p.to_owned());
        }
    }
    Ok(cwd)
}
fn check_shared(profile: &Path) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(windows)]
    let interpreters: &[(&str, &[&str])] = &[("py", &["-3"]), ("python3", &[]), ("python", &[])];
    #[cfg(not(windows))]
    let interpreters: &[(&str, &[&str])] = &[("python3", &[])];
    for &(program, prefix) in interpreters {
        let status = match Command::new(program)
            .args(prefix)
            .args(["-I", "-c", CHECK_SHARED])
            .arg(profile)
            .status()
        {
            Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
            result => result?,
        };
        match status.code() {
            Some(0) => return Ok(()),
            Some(1) => return Err("Shared handoff is disabled for this project".into()),
            Some(2) => {
                return Err(format!("Could not read valid TOML from {}", profile.display()).into())
            }
            // Python is too old, or the Windows app execution alias has no interpreter.
            Some(3 | 9009) => continue,
            _ => return Err("Could not check shared_handoff in project.toml".into()),
        }
    }
    Err("Handoff and resume require Python 3.11 or newer on PATH".into())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    let (cmd, rest) = match args.split_first() {
        Some((cmd, rest)) => (cmd.as_str(), rest),
        None => ("status", &[][..]),
    };
    if matches!(cmd, "help" | "--help" | "-h") {
        return match rest {
            [] => {
                help::overview();
                Ok(())
            }
            [topic] => help::topic(topic),
            _ => Err("Gunakan eos help [perintah]".into()),
        };
    }
    if matches!(rest, [flag] if matches!(flag.as_str(), "-h" | "--help")) {
        return help::topic(cmd);
    }
    if !matches!(cmd, "init" | "update") && !rest.is_empty() {
        return Err(format!("Unexpected arguments for {cmd}").into());
    }
    if matches!(cmd, "--version" | "-V") {
        println!("eos {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let home = env::home_dir()
        .ok_or("Could not locate home directory")?
        .canonicalize()?;
    if cmd == "update" {
        return update::run(&home, rest);
    }
    let base = home.join(".local/share/eos");
    let project = root(&home)?;
    let profile = project.join(".eos/project.toml");
    match cmd {
        "setup" | "sync" | "doctor" | "status" => {
            install::run(&home, matches!(cmd, "setup" | "sync"))?;
            let label = if profile.is_file() {
                profile.display().to_string()
            } else {
                "global defaults".into()
            };
            println!(
                "EOS {} | ~/.agents/skills/eos | profile: {label}",
                env!("CARGO_PKG_VERSION")
            );
            if cmd == "doctor" {
                let skill = home.join(".agents/skills/eos");
                println!("CLI    {}", env::current_exe()?.display());
                println!(
                    "Skill  {}",
                    skill.join("SKILL.md").canonicalize()?.display()
                );
            }
        }
        "init" => {
            if project == home || project.parent().is_none() {
                return Err("Choose a project directory".into());
            }
            let mut opts = std::collections::BTreeMap::from([
                ("mcp".to_owned(), Vec::new()),
                ("skills".into(), Vec::new()),
                ("rules".into(), Vec::new()),
            ]);
            let mut shared = false;
            let mut args = rest.iter();
            while let Some(flag) = args.next() {
                if flag == "--shared" {
                    shared = true;
                    continue;
                }
                let list = opts
                    .get_mut(flag.strip_prefix("--").ok_or("Invalid option")?)
                    .ok_or("Unknown option")?;
                let values = args
                    .next()
                    .filter(|s| !s.starts_with("--"))
                    .ok_or_else(|| format!("Missing comma-separated names for {flag}"))?;
                for name in values.split(',') {
                    if name.is_empty()
                        || !name
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b))
                    {
                        return Err("Invalid identifier".into());
                    }
                    list.push(name.to_owned())
                }
            }
            let mut out = format!("version = 1\nshared_handoff = {shared}\n");
            for (k, v) in opts {
                out.push_str(&format!("{k} = {v:?}\n"))
            }
            let d = profile.parent().unwrap();
            if d.is_symlink() {
                return Err("Unexpected symlink".into());
            }
            fs::create_dir_all(d)?;
            create(&profile, &out)?;
            println!("{}", profile.display());
        }
        "handoff" | "resume" => {
            if !profile.is_file()
                || project == home
                || profile.is_symlink()
                || profile.parent().unwrap().is_symlink()
            {
                return Err("Choose an initialized project".into());
            }
            check_shared(&profile)?;
            let id = project
                .as_os_str()
                .as_encoded_bytes()
                .iter()
                .fold(0xcbf29ce484222325u64, |h, b| {
                    (h ^ u64::from(*b)).wrapping_mul(1099511628211)
                });
            let d = base.join(format!("projects/{id:x}"));
            let p = d.join("handoff.md");
            let key = d.join("root");
            if cmd == "handoff" {
                let mut s = String::new();
                io::stdin().take(32769).read_to_string(&mut s)?;
                if s.trim().is_empty() || s.len() > 32768 {
                    return Err("Expected 1 to 32768 bytes".into());
                }
                fs::create_dir_all(&d)?;
                claim_project(&key, &project)?;
                let tmp = d.join(format!("{}.tmp", std::process::id()));
                create(&tmp, &s)?;
                if let Err(error) = fs::rename(&tmp, p) {
                    let _ = fs::remove_file(tmp);
                    return Err(error.into());
                }
                println!("Saved latest handoff")
            } else {
                if !p.try_exists()? {
                    return Err("No handoff saved for this project".into());
                }
                if fs::read_to_string(key)? != project.to_string_lossy() {
                    return Err("Project mismatch".into());
                }
                io::stdout()
                    .lock()
                    .write_all(fs::read_to_string(p)?.as_bytes())?;
            }
        }
        _ => return Err(format!("Unknown command {cmd:?}. Run eos help.").into()),
    }
    Ok(())
}
