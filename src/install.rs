use std::{
    error::Error,
    fs,
    io::{self, ErrorKind},
    path::{Path, PathBuf},
};

const SKILL: &str = include_str!("../skills/eos/SKILL.md");
const MARKER: &str = ".eos-installed";
// Original SKILL.md files, with LF line endings, before link migration.
const LEGACY_SKILLS: &[&str] = &[
    "2bd96e88a8d51757", // 0.4.0
    "474a918ce5582ad5", // 0.5.0
];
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
    if current == SKILL.as_bytes() {
        return Ok(());
    }
    if !install {
        return Err("EOS skill update available. Run eos sync.".into());
    }
    let desired = fingerprint(SKILL.as_bytes());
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

fn verify_link(global: &Path) -> Result<PathBuf> {
    let target = fs::read_link(global)?;
    let actual = global.canonicalize().map_err(|err| {
        format!("Cannot resolve {} -> {} ({err}). Inspect the link and move it aside before running eos setup.", global.display(), target.display())
    })?;
    let file = actual.join("SKILL.md");
    if !file.symlink_metadata().is_ok_and(|m| m.is_file()) {
        return Err(format!(
            "Missing SKILL.md at {}. Inspect the existing link.",
            actual.display()
        )
        .into());
    }
    // Git may check out the same skill with different line endings.
    let linked = fs::read_to_string(file)?.replace("\r\n", "\n");
    if linked != SKILL.replace("\r\n", "\n")
        && !LEGACY_SKILLS.contains(&fingerprint(linked.as_bytes()).as_str())
    {
        return Err(format!(
            "Modified or unknown skill linked at {}. Inspect it before reinstalling.",
            global.display()
        )
        .into());
    }
    Ok(target)
}

pub fn run(global_home: &Path, install: bool) -> Result<()> {
    let parent = global_home.join(".agents/skills");
    let global = parent.join("eos");
    // Serialize competing migrations before validating or detaching the
    // old link. Lock its parent so no lock file remains in the skill tree.
    #[cfg(unix)]
    let _migration_lock = if install && global.is_symlink() {
        let dir = fs::File::open(&parent)?;
        dir.lock()?;
        Some(dir)
    } else {
        None
    };
    let link = match global.symlink_metadata() {
        Ok(meta) if meta.is_symlink() => {
            let target = verify_link(&global)?;
            if !install {
                eprintln!("Linked EOS skill detected. Run eos setup to install an independent global copy.");
                return Ok(());
            }
            Some(target)
        }
        Ok(meta) if meta.is_dir() => return verify_bundle(&global, install),
        Ok(_) => return Err(format!("Expected a skill directory at {}.", global.display()).into()),
        Err(err) if err.kind() == ErrorKind::NotFound => None,
        Err(err) => return Err(err.into()),
    };
    if !install {
        return Err("EOS skill missing from ~/.agents/skills/eos. Run eos setup.".into());
    }
    fs::create_dir_all(&parent)?;
    let stage = Stage::new(&parent)?;
    fs::write(stage.0.join("SKILL.md"), SKILL)?;
    fs::write(
        stage.0.join(MARKER),
        format!("EOS skill v1\n{}\n", fingerprint(SKILL.as_bytes())),
    )?;
    // A directory cannot be renamed over a symlink. Detach only the link
    // after the entire bundle is staged, leaving the checkout untouched.
    if let Some(target) = &link {
        if fs::read_link(&global)? != *target {
            return Err("EOS skill link changed during setup. Retry eos setup.".into());
        }
        #[cfg(windows)]
        fs::remove_dir(&global)?;
        #[cfg(not(windows))]
        fs::remove_file(&global)?;
    }
    if let Err(err) = fs::rename(&stage.0, &global) {
        if global.symlink_metadata().is_ok_and(|m| m.is_dir()) {
            return verify_bundle(&global, install);
        }
        if let Some(target) = &link {
            // Never overwrite another installation during rollback.
            #[cfg(unix)]
            let _ = std::os::unix::fs::symlink(target, &global);
            #[cfg(windows)]
            let _ = std::os::windows::fs::symlink_dir(target, &global);
        }
        return Err(err.into());
    }
    #[cfg(unix)]
    if let Some(target) = link {
        let bridge = global_home.join(".local/share/eos/skills/eos");
        if target == bridge && bridge.is_symlink() {
            fs::remove_file(&bridge)?;
        }
    }
    Ok(())
}
