use std::{env, path::Path, process::Command};

pub fn run(home: &Path, args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let source = match args {
        [] => Path::new(env!("CARGO_MANIFEST_DIR")),
        [flag, path] if flag == "--path" && !path.is_empty() => Path::new(path),
        _ => return Err("Gunakan eos update [--path <folder>]".into()),
    };
    let source = source.canonicalize().map_err(|e| {
        format!(
            "Tidak dapat membuka {} ({e}). Gunakan eos update --path <folder>.",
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

    // Limit Cargo's --force to the running user installation.
    let exe = env::current_exe()?.canonicalize()?;
    let root = [home.join(".local"), home.join(".cargo")]
        .into_iter()
        .find(|root| {
            root.join("bin")
                .join(format!("eos{}", env::consts::EXE_SUFFIX))
                == exe
        })
        .ok_or("Jalankan eos update dari instalasi ~/.local/bin atau ~/.cargo/bin.")?;

    println!("Memperbarui {} dari {}", exe.display(), source.display());
    let status = Command::new("cargo")
        .current_dir(&source)
        .args([
            "install",
            "--locked",
            "--offline",
            "--force",
            "--bin",
            "eos",
            "--path",
            ".",
        ])
        .arg("--root")
        .arg(root)
        .status()?;
    if !status.success() {
        return Err("Instalasi gagal. Periksa pesan Cargo di atas.".into());
    }
    if !Command::new(exe).arg("sync").status()?.success() {
        return Err("CLI terpasang, tetapi sinkronisasi skill gagal. Periksa eos doctor.".into());
    }
    Ok(())
}
