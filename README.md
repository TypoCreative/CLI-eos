# EOS CLI

EOS membantu asisten AI di terminal memakai preferensi proyek yang sama dan melanjutkan pekerjaan dari catatan terakhir. Pasang skill EOS sekali untuk akun pengguna, lalu pilih MCP, skill, dan aturan yang relevan di setiap proyek.

- **Skill global** tersedia di `~/.agents/skills/eos/SKILL.md` untuk klien yang membaca folder tersebut.
- **Profil proyek** menyimpan nama MCP, skill, dan aturan di `.eos/project.toml`. Pemasangan dan autentikasi layanan tetap dilakukan lewat klien masing-masing.
- **Handoff lokal** memungkinkan beberapa klien pada akun dan folder proyek yang sama membaca satu catatan terakhir. Fitur ini perlu diaktifkan per proyek.

## Instal dari GitHub Releases

### macOS dan Linux tanpa Rust

Jalankan perintah berikut di terminal. Pemasang memilih paket sesuai prosesor, memeriksa SHA-256, memasang EOS untuk akun pengguna, lalu menjalankan `setup` dan `doctor`. Instalasi baru menggunakan `~/.local/bin` tanpa `sudo`.

```sh
curl -fsSL https://github.com/TypoCreative/CLI-eos/releases/latest/download/install.sh | sh
export PATH="$HOME/.local/bin:$PATH"
eos help
```

Tambahkan baris `export PATH` ke `~/.zshrc` (Zsh) atau `~/.bashrc` (Bash) agar berlaku di terminal baru. Kamu juga bisa [membaca skrip pemasang](install.sh) terlebih dahulu.

### Unduh manual

| Sistem | Paket rilis terbaru |
| --- | --- |
| macOS Apple Silicon | [TAR.GZ untuk ARM64](https://github.com/TypoCreative/CLI-eos/releases/latest/download/eos-aarch64-apple-darwin.tar.gz) |
| macOS Intel | [TAR.GZ untuk x64](https://github.com/TypoCreative/CLI-eos/releases/latest/download/eos-x86_64-apple-darwin.tar.gz) |
| Linux dengan glibc | [TAR.GZ untuk x64](https://github.com/TypoCreative/CLI-eos/releases/latest/download/eos-x86_64-unknown-linux-gnu.tar.gz) · [TAR.GZ untuk ARM64](https://github.com/TypoCreative/CLI-eos/releases/latest/download/eos-aarch64-unknown-linux-gnu.tar.gz) |
| Windows | [ZIP untuk x64](https://github.com/TypoCreative/CLI-eos/releases/latest/download/eos-x86_64-pc-windows-msvc.zip) |

Cocokkan SHA-256 unduhan dengan [SHA256SUMS](https://github.com/TypoCreative/CLI-eos/releases/latest/download/SHA256SUMS). Ekstrak paket, salin `eos` ke `~/.local/bin` atau `eos.exe` ke `%USERPROFILE%\.local\bin`, lalu tambahkan folder tersebut ke `PATH`. Buka terminal baru dan jalankan `eos setup` lalu `eos doctor`.

Python 3.11+ hanya diperlukan untuk `handoff` dan `resume`.

## Instal dari kode sumber GitHub

Siapkan **Rust 1.89+ dan Cargo** melalui [rustup](https://rustup.rs/). [Cargo](https://doc.rust-lang.org/cargo/commands/cargo-install.html) mengambil kode dari branch `main` dan membangun EOS. Kamu bisa menjalankannya dari folder mana pun tanpa clone manual.

### macOS dan Linux

```sh
export PATH="$HOME/.local/bin:$PATH"
cargo install --git https://github.com/TypoCreative/CLI-eos.git --branch main --locked --bin eos --root "$HOME/.local" &&
  eos setup &&
  eos doctor
```

Jika `eos` tidak ditemukan saat membuka terminal baru, tambahkan baris `export PATH` di atas ke `~/.zshrc` (Zsh) atau `~/.bashrc` (Bash). Di macOS, jalankan `xcode-select --install` jika Rust melaporkan bahwa linker belum tersedia.

### Windows (PowerShell)

```powershell
cargo install --git https://github.com/TypoCreative/CLI-eos.git --branch main --locked --bin eos
if ($LASTEXITCODE -eq 0) {
    eos setup
    eos doctor
}
```

Pastikan `$HOME\.cargo\bin` ada di `PATH` jika menggunakan lokasi bawaan Cargo.

### Verifikasi

`eos doctor` menampilkan versi EOS, profil aktif, serta lokasi CLI dan skill. Baris `Skill` seharusnya mengarah ke `~/.agents/skills/eos/SKILL.md` dengan jalur lengkap akun pengguna. Tampilan `global defaults` berarti folder aktif belum memiliki profil EOS. Coba `eos help` untuk melihat daftar perintah.

## Contoh penggunaan

Jalankan dari folder proyek atau subfolder repositori Git. Contoh ini mengaktifkan handoff agar sesi berikutnya bisa membaca catatan.

```sh
eos init --mcp expo,stitch --skills rust --rules lint --shared
eos status
echo "Tes login lulus. Berikutnya, periksa alur logout." | eos handoff
eos resume
```

`eos init` membuat profil sekali. Untuk mengubah pilihan, edit `.eos/project.toml`. Pisahkan beberapa nama dengan koma tanpa spasi. Hilangkan `--shared` jika proyek tidak memerlukan handoff.

Catatan disimpan sebagai teks lokal di `~/.local/share/eos/projects/` berdasarkan jalur proyek. Setiap handoff mengganti catatan sebelumnya. Gunakan teks UTF-8 maksimal 32 KiB dan hindari memasukkan kredensial. Catatan tidak otomatis tersinkron ke perangkat lain.

## Fungsi perintah

| Perintah | Fungsi |
| --- | --- |
| `eos setup` | Pasang skill global yang disertakan dalam CLI. |
| `eos` atau `eos status` | Periksa skill global dan tampilkan profil yang aktif. |
| `eos doctor` | Tampilkan versi, lokasi executable, dan lokasi file skill. |
| `eos init` | Buat profil proyek dengan opsi `--mcp`, `--skills`, `--rules`, dan `--shared`. |
| `eos handoff` | Baca catatan dari stdin dan simpan untuk proyek aktif. |
| `eos resume` | Cetak catatan terakhir proyek aktif. |
| `eos sync` | Sinkronkan skill dari CLI yang sudah terpasang tanpa mengunduh kode. |
| `eos update` | Perbarui CLI dan skill sesuai sumber instalasi. |
| `eos help`, `-h`, `--help` | Tampilkan bantuan. Gunakan `eos help init` atau `eos init --help` untuk detail. |
| `eos --version` atau `eos -V` | Tampilkan versi CLI. |

## Pembaruan

Mulai **0.5.0**, jalankan perintah berikut dari instalasi di `~/.local/bin` atau `~/.cargo/bin`.

- **Paket macOS dan Linux** mengambil rilis terbaru tanpa Cargo.
- **Instalasi Git dan Windows** membangun ulang dari branch `main` dengan Cargo. Di Windows tanpa Rust, unduh ZIP terbaru dan ganti `eos.exe` secara manual lalu jalankan `eos sync`.
- **Instalasi dari folder lokal** memakai kode di folder asal secara offline.

```sh
eos update
eos doctor
```

Gunakan `eos update --github` untuk beralih ke GitHub atau `eos update --path /lokasi/CLI-eos` untuk membangun dari folder lokal tepercaya.

**Migrasi dari 0.4.0 atau instalasi manual.** Jalankan `eos doctor` untuk memeriksa lokasi binary. Ulangi perintah instalasi GitHub ke lokasi yang sama dengan menambahkan `--force` setelah `cargo install` jika Cargo meminta izin mengganti binary lama. Lanjutkan dengan `eos setup` dan `eos doctor`.

**Jika `Skill` mengarah ke folder proyek.** Versi lama bisa mempertahankan symlink ke kode sumber. Mulai 0.5.1, jalankan `eos setup` atau `eos sync` dari folder mana pun untuk mengganti symlink skill bawaan dengan salinan mandiri di `~/.agents/skills/eos`. File sumber tetap utuh. Setelah migrasi, folder kode sumber bisa dipindahkan tanpa memengaruhi skill global. Periksa hasilnya dengan `eos doctor`.

**Konflik skill.** Jika symlink rusak, isi skill sudah diedit, atau folder itu berisi skill lain, EOS menghentikan pemasangan. Periksa dan cadangkan perubahan yang diperlukan, lalu pindahkan tautan atau folder yang bermasalah dari `~/.agents/skills/eos` sebelum menjalankan `eos setup` kembali.

## Pengembangan lokal

Dari root repositori, jalankan pengujian Rust dan simulasi instalasi serta pembaruan Git. Simulasi memerlukan Git dan shell POSIX, memakai direktori sementara, dan hanya mengizinkan transport Git lokal.

```sh
cargo test --locked --offline
sh tests/github-install.sh
```

Untuk memasang hasil pengembangan di macOS atau Linux, jalankan `cargo install --locked --offline --path . --root "$HOME/.local"` lalu `eos setup`. Binary juga bisa disalin ke komputer dengan OS dan arsitektur yang sesuai. Jalankan `eos setup` di komputer tujuan.
