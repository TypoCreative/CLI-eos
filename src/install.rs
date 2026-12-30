use std::{
    error::Error,
    fs,
    io::{self, ErrorKind},
    path::{Path, PathBuf},
};

const SKILL: &[u8] = include_bytes!("../skills/eos/SKILL.md");
const MARKER: &str = ".eos-installed";
type Result<T> = std::result::Result<T, Box<dyn Error>>;

// Identifies edits to a local managed file. This is not a signature.
fn fingerprint(bytes: &[u8]) -> String {
    let hash = bytes.iter().fold(0xcbf29ce484222325u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(1099511628211)
    });
    format!("{hash:016x}")
}

// Staging in the same parent allows a complete first installation to become
// visible in one rename. Concurrent setups can both validate the winning one.
struct Stage(PathBuf);

impl Stage {
    fn new(parent: &Path) -> io::Result<Self> {
        for serial in 0.. {
            let path = parent.join(format!(".eos-stage-{}-{serial}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(err) if err.kind() == ErrorKind::AlreadyExists => continue,
                Err(err) => return Err(err),
            }
        }
        unreachable!()
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn verify_bundle(global: &Path, install: bool) -> Result<()> {
    let meta = global.join(MARKER);
    let skill = global.join("SKILL.md");
    for file in [&meta, &skill] {
        if !file.symlink_metadata().is_ok_and(|m| m.is_file()) {
            return Err(format!(
                "Unmanaged or incomplete EOS directory at {}. Inspect it before reinstalling.",
                global.display()
            )
            .into());
        }
    }
    let current = fs::read(&skill)?;
    let marker = fs::read_to_string(&meta)?;
    let versions = marker
        .strip_prefix("EOS skill v1\n")
        .ok_or("Unrecognized EOS ownership marker. Inspect the global skill directory.")?;
    let installed = fingerprint(&current);
    if !versions.lines().any(|hash| hash == installed) {
        return Err(format!(
            "Locally edited skill at {}. Review your edits before syncing.",
            skill.display()
        )
        .into());
    }
    if current == SKILL {
        return Ok(());
    }
    if !install {
        return Err("EOS skill update available. Run eos sync.".into());
    }
    let desired = fingerprint(SKILL);
    let stage = Stage::new(global.parent().expect("global skills directory"))?;
    let next_skill = stage.0.join("SKILL.md");
    let next_meta = stage.0.join(MARKER);
    fs::write(&next_skill, SKILL)?;
    // Recognize either file if this sync is interrupted between renames.
    fs::write(
        &next_meta,
        format!("EOS skill v1\n{installed}\n{desired}\n"),
    )?;
    fs::rename(next_meta, &meta)?;
    fs::rename(next_skill, skill)?;
    Ok(())
}

fn verify_link(global: &Path, user_dir: &Path, install: bool) -> Result<()> {
    let target = fs::read_link(global)?;
    let actual = global.canonicalize().map_err(|err| {
        format!("Cannot resolve {} -> {} ({err}). Inspect the link and move it aside before running eos setup.", global.display(), target.display())
    })?;
    let file = actual.join("SKILL.md");
    if !file.is_file() {
        return Err(format!(
            "Missing SKILL.md at {}. Inspect the existing link.",
            actual.display()
        )
        .into());
    }
    let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).join("skills/eos");
    if checkout.canonicalize().ok().as_ref() != Some(&actual) && fs::read(file)? != SKILL {
        return Err(format!(
            "Another skill is linked at {}. Inspect it before reinstalling.",
            global.display()
        )
        .into());
    }
    #[cfg(unix)]
    {
        let bridge = user_dir.join(".local/share/eos/skills/eos");
        if target == bridge && bridge.is_symlink() {
            if install {
                let stage = Stage::new(global.parent().expect("global skills directory"))?;
                let replacement = stage.0.join("eos");
                std::os::unix::fs::symlink(&actual, &replacement)?;
                fs::rename(replacement, global)?;
                match fs::remove_file(&bridge) {
                    Err(err) if err.kind() != ErrorKind::NotFound => return Err(err.into()),
                    _ => {}
                }
                if let Some(skills) = bridge.parent() {
                    let _ = fs::remove_dir(skills);
                    let _ = fs::remove_dir(user_dir.join(".local/share/eos"));
                }
            } else {
                eprintln!("Legacy EOS link detected. Run eos setup to migrate.");
            }
        }
    }
    #[cfg(not(unix))]
    let _ = (user_dir, install);
    Ok(())
}

pub fn run(global_home: &Path, install: bool) -> Result<()> {
    let parent = global_home.join(".agents/skills");
    let global = parent.join("eos");
    match global.symlink_metadata() {
        Ok(meta) if meta.is_symlink() => return verify_link(&global, global_home, install),
        Ok(meta) if meta.is_dir() => return verify_bundle(&global, install),
        Ok(_) => return Err(format!("Expected a skill directory at {}.", global.display()).into()),
        Err(err) if err.kind() == ErrorKind::NotFound => {}
        Err(err) => return Err(err.into()),
    }
    if !install {
        return Err("EOS skill missing from ~/.agents/skills/eos. Run eos setup.".into());
    }
    fs::create_dir_all(&parent)?;
    let stage = Stage::new(&parent)?;
    fs::write(stage.0.join("SKILL.md"), SKILL)?;
    fs::write(
        stage.0.join(MARKER),
        format!("EOS skill v1\n{}\n", fingerprint(SKILL)),
    )?;
    match fs::rename(&stage.0, &global) {
        Ok(()) => Ok(()),
        Err(_) if global.is_dir() && !global.is_symlink() => verify_bundle(&global, install),
        Err(err) => Err(err.into()),
    }
}
