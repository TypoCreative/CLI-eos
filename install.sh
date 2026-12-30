#!/bin/sh
# Install a prebuilt EOS CLI from GitHub Releases without Rust or sudo.
set -eu

fail() {
    printf 'Instalasi EOS gagal. %s\n' "$1" >&2
    exit 1
}

download() {
    curl -q --proto '=https' -fsSL --retry 2 "$@"
}

cleanup() {
    rm "$work/SHA256SUMS" "$work/$asset" "$work/eos" 2>/dev/null || :
    rmdir "$work"
}

install_eos() {
    case "$(uname -s)/$(uname -m)" in
        Darwin/arm64) target=aarch64-apple-darwin ;;
        Darwin/x86_64) target=x86_64-apple-darwin ;;
        Linux/aarch64|Linux/arm64) target=aarch64-unknown-linux-gnu ;;
        Linux/x86_64) target=x86_64-unknown-linux-gnu ;;
        *) fail "Belum ada paket untuk sistem ini. Gunakan Cargo." ;;
    esac

    bin=${EOS_BIN_DIR:-"$HOME/.local/bin"}
    if [ -z "${EOS_BIN_DIR:-}" ] && [ "$(command -v eos || :)" = "$HOME/.cargo/bin/eos" ]; then
        bin="$HOME/.cargo/bin"
    fi
    case "$bin" in /*) ;; *) fail "EOS_BIN_DIR perlu jalur absolut." ;; esac
    dest="$bin/eos"
    # Recognize the managed skill marker without running an unrelated binary.
    if [ -e "$dest" ] || [ -L "$dest" ]; then
        if [ -L "$dest" ] || [ ! -f "$dest" ] || ! LC_ALL=C grep -aqF 'EOS skill v1' "$dest"; then
            fail "Periksa $dest. EOS tidak akan menimpa file ini."
        fi
    fi

    releases=https://github.com/TypoCreative/CLI-eos/releases
    tag=${EOS_VERSION:-}
    if [ -z "$tag" ]; then
        url=$(download -o /dev/null -w '%{url_effective}' "$releases/latest")
        tag=${url##*/}
    fi
    case "$tag" in *[!v0-9.]*) fail "Gunakan format EOS_VERSION=v0.5.0." ;; esac
    printf '%s\n' "$tag" | grep -Eq '^v[0-9]+\.[0-9]+\.[0-9]+$' ||
        fail "Versi rilis tidak valid. Gunakan format EOS_VERSION=v0.5.0."

    mkdir -p "$bin"
    asset="eos-$target.tar.gz"
    work=$(mktemp -d "$bin/.eos-install.XXXXXXXX")
    trap cleanup EXIT
    trap 'exit 1' HUP INT TERM
    base="$releases/download/$tag"
    printf 'Mengunduh EOS %s untuk %s...\n' "$tag" "$target"
    download -o "$work/SHA256SUMS" "$base/SHA256SUMS"
    download -o "$work/$asset" "$base/$asset"
    expected=$(awk -v file="$asset" '$2 == file || $2 == "*" file {print $1}' "$work/SHA256SUMS")
    if command -v sha256sum >/dev/null 2>&1; then
        actual=$(sha256sum "$work/$asset")
    else
        actual=$(shasum -a 256 "$work/$asset")
    fi
    [ "$expected" = "${actual%% *}" ] || fail "Checksum SHA-256 paket tidak cocok."

    tar -xzOf "$work/$asset" eos > "$work/eos"
    chmod 755 "$work/eos"
    [ "$("$work/eos" --version)" = "eos ${tag#v}" ] || fail "Versi CLI berbeda dari rilis."
    "$work/eos" setup
    mv -f "$work/eos" "$dest"
    "$dest" doctor
    if [ "$(command -v eos || :)" != "$dest" ]; then
        printf 'Tambahkan baris ini ke profil shell, lalu buka terminal baru.\nexport PATH="%s:$PATH"\n' "$bin"
    fi
}

install_eos
