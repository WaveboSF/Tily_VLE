#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\([0-9.]*\)"/\1/p' Cargo.toml)
[[ -n $version && $(uname -sm) == 'Linux x86_64' ]]
dir="$PWD/releases/$version"
name="Tily_VLE-$version-linux-x86_64.tar.gz"
out="Tily_VLE-$version-Setup-amd64.run"
export TILY_ARCHIVE="$dir/$name"
TILY_DIGEST=$(awk -v file="$name" '$2 == file { print $1 }' "$dir/SHA256SUMS")
[[ $TILY_DIGEST =~ ^[0-9a-f]{64}$ ]] || { echo "Missing or ambiguous checksum for $name" >&2; exit 1; }
export TILY_DIGEST
(cd "$dir" && printf '%s  %s\n' "$TILY_DIGEST" "$name" | sha256sum --check -)
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=home --remap-path-prefix=$HOME/.cargo/registry/src=crates --remap-path-prefix=$PWD=tily-vle --remap-path-prefix=$CARGO_TARGET_DIR=target"
args=(--locked --offline --release --features linux-setup --bin tily-setup)
case "${1:-}" in
    --zig)
        cargo zigbuild "${args[@]}" --target x86_64-unknown-linux-gnu.2.31
        exe="$CARGO_TARGET_DIR/x86_64-unknown-linux-gnu/release/tily-setup" ;;
    "") cargo build "${args[@]}"; exe="$CARGO_TARGET_DIR/release/tily-setup" ;;
    --test) exec cargo test "${args[@]}" ;;
    *) echo "Usage: $0 [--zig|--test]" >&2; exit 2 ;;
esac
stage=$(mktemp -d "$dir/.setup.XXXXXXXX")
trap 'rm -f -- "$stage/$out" "$stage/$out.sha256"; rmdir "$stage"' EXIT
install -m755 "$exe" "$stage/$out"
(cd "$stage" && sha256sum "$out" > "$out.sha256")
mv -T "$stage/$out" "$dir/$out"
mv -T "$stage/$out.sha256" "$dir/$out.sha256"
(cd "$dir" && sha256sum -c "$out.sha256")
