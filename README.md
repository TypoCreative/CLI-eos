# EOS CLI

EOS menyediakan satu skill global di `~/.agents/skills/eos`. Di laptop baru, `eos setup` memasang `SKILL.md` yang disertakan dalam binary. Satu binary dapat dipindahkan antarperangkat dengan OS dan arsitektur yang sesuai. Instalasi pengembangan yang sudah memakai symlink tetap membaca skill dari checkout.

## Instalasi pada Mac baru

Untuk Mac dengan arsitektur yang sama, salin binary EOS ke `~/.local/bin/eos`, lalu jalankan perintah berikut.

```sh
"$HOME/.local/bin/eos" setup && "$HOME/.local/bin/eos" doctor
```

Untuk membangun dari source, gunakan Rust 1.89+ dan jalankan perintah berikut dari folder `cli-eos` di komputer tujuan.

```sh
cargo install --locked --offline --path . --root "$HOME/.local" &&
"$HOME/.local/bin/eos" setup
```

Jika memperbarui instalasi lama yang binary-nya disalin manual, Cargo mungkin meminta `--force` untuk mengganti binary tersebut. Di Windows, build dari source memakai `cargo install --locked --offline --path .` dan jalankan `eos setup` melalui PowerShell. Alur Windows memerlukan verifikasi pada perangkat Windows.

## Bantuan

`eos help`, `eos -h`, dan `eos --help` menampilkan daftar perintah beserta fungsi dan contoh. Bantuan bisa dibuka sebelum menjalankan `setup`. Untuk melihat opsi satu perintah, gunakan `eos help init` atau `eos init --help`.

## Pemeriksaan dan pembaruan

Jalankan `eos --version` untuk melihat versi, `eos status` untuk status global dan profil aktif, atau `eos doctor` untuk melihat jalur binary dan file skill yang digunakan. Setelah memperbarui binary, jalankan `eos sync` untuk memperbarui skill terkelola. EOS akan melaporkan konflik jika file tersebut telah diedit. Klien dengan akses terminal dapat menjalankan CLI secara langsung.

Mulai versi 0.4.0, `eos update` membangun ulang CLI dari kode lokal dengan Cargo secara offline, memasangnya di lokasi semula (`~/.local/bin` atau `~/.cargo/bin`), lalu menjalankan `eos sync` lewat binary baru. Perbarui dulu kode sumber di komputer. Perintah ini tidak mengunduh rilis. Jika masih memakai versi 0.3.0, ikuti langkah instalasi dari source di atas satu kali.

Secara default EOS memakai folder sumber saat build jika berada di dalam direktori pengguna. Jika folder dipindah atau binary disalin dari komputer lain, tentukan folder sumber EOS tepercaya secara eksplisit.

```sh
eos update --path ~/Documents/Personal/cli-eos
eos doctor
```

## Profil dan handoff

Jalankan `eos init --skills rust --shared` dari proyek atau subfolder repo Git. EOS menyimpan preferensi MCP, skill, dan aturan di `.eos/project.toml`. Opsi `--shared` mengizinkan penyimpanan catatan lewat stdin dengan `eos handoff` dan pembacaan lewat `eos resume`. Kedua perintah memerlukan Python 3.11+ dengan tomllib. Data per proyek tersimpan di `~/.local/share/eos/projects`.

Untuk menguji perubahan CLI, jalankan `cargo test --offline`.
# CLI-eos
