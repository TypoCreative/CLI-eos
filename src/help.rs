struct Command {
    name: &'static str,
    summary: &'static str,
    details: &'static str,
}

const COMMANDS: &[Command] = &[
    Command {
        name: "status",
        summary: "Cek skill global dan profil proyek aktif.",
        details: "Tanpa perintah, eos menjalankan eos status.",
    },
    Command {
        name: "doctor",
        summary: "Cek instalasi dan tampilkan lokasi CLI serta SKILL.md.",
        details: "Gunakan untuk memastikan versi dan lokasi EOS yang sedang dipakai.",
    },
    Command {
        name: "setup",
        summary: "Pasang skill EOS di ~/.agents/skills/eos.",
        details: "Jalankan dari folder mana pun. EOS mengganti symlink skill bawaan lama\ndengan salinan global mandiri dan membiarkan file sumber tetap utuh.",
    },
    Command {
        name: "sync",
        summary: "Perbarui skill global dari CLI yang terpasang.",
        details: "Gunakan setelah mengganti binary secara manual. EOS memperbarui salinan\nglobal, memigrasikan symlink skill bawaan lama, dan menjaga edit lokal.",
    },
    Command {
        name: "update",
        summary: "Perbarui CLI dari GitHub atau kode lokal, lalu sinkronkan skill.",
        details: r#"Penggunaan
  eos update [--github | --path <folder>]

Opsi
  --github         Ambil branch main dari github.com/TypoCreative/CLI-eos.
  --path <folder>  Bangun secara offline dari folder kode EOS tepercaya.

Paket macOS dan Linux mengambil rilis terbaru tanpa Rust. Instalasi Git
dan Windows memakai GitHub, sementara build lokal memakai folder asal.
Untuk membangun dari kode, gunakan Rust 1.89+ dan Cargo.
Lokasi instalasi yang didukung adalah ~/.local/bin dan ~/.cargo/bin.

Contoh
  eos update
  eos update --github
  eos update --path ~/Documents/Personal/cli-eos"#,
    },
    Command {
        name: "init",
        summary: "Buat profil proyek di .eos/project.toml.",
        details: r#"Opsi
  --mcp <nama>     Catat server MCP pilihan untuk proyek ini.
  --skills <nama>  Catat skill pilihan.
  --rules <nama>   Catat aturan proyek.
  --shared         Izinkan handoff dan resume di proyek ini.

Pisahkan beberapa nama dengan koma tanpa spasi. Profil hanya menyimpan
preferensi. Instalasi MCP dan skill dilakukan terpisah.

Contoh
  eos init --mcp expo,stitch --skills rust --rules lint --shared"#,
    },
    Command {
        name: "handoff",
        summary: "Simpan catatan terbaru proyek dari stdin.",
        details: r#"Masukkan teks UTF-8 sebanyak 1–32768 byte. Catatan baru mengganti
catatan sebelumnya. Perlu eos init --shared dan Python 3.11+.

Contoh
  echo "Tes lulus. Lanjutkan dokumentasi." | eos handoff
  eos handoff < catatan.md"#,
    },
    Command {
        name: "resume",
        summary: "Baca catatan handoff terakhir proyek ini.",
        details: "Perlu eos init --shared dan Python 3.11+.",
    },
    Command {
        name: "help",
        summary: "Tampilkan bantuan umum atau detail perintah.",
        details: "Gunakan eos help [perintah], eos -h, atau eos --help.\n\nContoh\n  eos help init\n  eos init --help",
    },
    Command {
        name: "--version",
        summary: "Tampilkan versi CLI.",
        details: "Bentuk singkatnya eos -V.",
    },
];

pub fn overview() {
    println!(
        "EOS {}\n\nPenggunaan\n  eos [perintah] [opsi]\n\nPerintah",
        env!("CARGO_PKG_VERSION")
    );
    for command in COMMANDS {
        println!("  {:12}{}", command.name, command.summary);
    }
    println!("\nTanpa perintah, eos menjalankan status. Gunakan -h atau --help untuk bantuan.");
    println!("\nContoh\n  eos help init\n  eos init --mcp expo,stitch --skills rust --shared\n  eos update --help");
}

pub fn topic(topic: &str) -> Result<(), Box<dyn std::error::Error>> {
    let name = match topic {
        "-h" | "--help" => "help",
        "-V" => "--version",
        name => name,
    };
    let command = COMMANDS
        .iter()
        .find(|c| c.name == name)
        .ok_or_else(|| format!("Perintah {name:?} tidak dikenal. Jalankan eos help."))?;
    println!("eos {name}  —  {}\n\n{}", command.summary, command.details);
    Ok(())
}
