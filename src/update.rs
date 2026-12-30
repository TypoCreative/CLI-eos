use std::{env, path::Path, process::Command};

const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

// A Git install is built in Cargo's disposable git/checkouts/<repo>/<rev>.
// Select its update source even if that checkout has since been removed.
fn from_cargo_git(source: &Path) -> bool {
    source
        .ancestors()
        .nth(2)
        .is_some_and(|dir| dir.ends_with("git/checkouts"))
}

pub fn run(home: &Path, args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let original = Path::new(env!("CARGO_MANIFEST_DIR"));
    let local = match args {
        [] if cfg!(feature = "github-release") || from_cargo_git(original) => None,
        [] => Some(original),
        [flag] if flag == "--github" => None,
        [flag, path] if flag == "--path" && !path.is_empty() => Some(Path::new(path)),
        _ => return Err("Gunakan eos update [--github | --path <folder>]".into()),
    };

    // Limit updates to the running user installation.
    let exe = env::current_exe()?.canonicalize()?;
    let root = [home.join(".local"), home.join(".cargo")]
        .into_iter()
        .find(|root| {
            root.join("bin")
                .join(format!("eos{}", env::consts::EXE_SUFFIX))
                == exe
        })
        .ok_or("Jalankan eos update dari instalasi ~/.local/bin atau ~/.cargo/bin.")?;

    #[cfg(all(unix, feature = "github-release"))]
    if args.is_empty() {
        let status = Command::new("sh")
            .args(["-c", include_str!("../install.sh")])
            .env("EOS_BIN_DIR", root.join("bin"))
            .env_remove("EOS_VERSION")
            .status()?;
        if !status.success() {
            return Err("Pembaruan paket EOS gagal. Periksa pesan pemasang di atas.".into());
        }
        return Ok(());
    }

    let mut cargo = Command::new("cargo");
    cargo
        .args(["install", "--locked", "--force", "--bin", "eos", "--root"])
        .arg(root);
    if let Some(source) = local {
        let source = source.canonicalize().map_err(|e| {
            format!(
                "Tidak dapat membuka {} ({e}). Gunakan eos update --github atau --path <folder>.",
                source.display()
            )
        })?;
        // Never implicitly build the project in the caller's working directory.
        if (args.is_empty() && !source.starts_with(home))
            || !source.join("Cargo.toml").is_file()
            || !source.join("skills/eos/SKILL.md").is_file()
        {
            return Err("Pilih folder kode sumber EOS dengan eos update --path <folder>.".into());
        }
        println!("Memperbarui {} dari {}", exe.display(), source.display());
        cargo.current_dir(source).args(["--offline", "--path", "."]);
    } else {
        println!("Memperbarui {} dari {REPOSITORY} (main)", exe.display());
        cargo
            .current_dir(home)
            // Cargo's temporary Git build avoids reusing a same-version
            // local binary left in a shared target directory.
            .env_remove("CARGO_TARGET_DIR")
            .args(["--git", REPOSITORY, "--branch", "main"]);
    }
    let status = cargo
        .status()
        .map_err(|err| format!("Gagal menjalankan Cargo ({err}). Pastikan Cargo ada di PATH."))?;
    if !status.success() {
        return Err("Instalasi gagal. Periksa pesan Cargo di atas.".into());
    }
    if !Command::new(exe).arg("sync").status()?.success() {
        return Err("CLI terpasang, tetapi sinkronisasi skill gagal. Periksa eos doctor.".into());
    }
    Ok(())
}
