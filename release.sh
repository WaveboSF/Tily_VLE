#!/bin/sh
set -eu
cd "$(dirname "$0")"
version=$(sed -n 's/^version = "\([0-9.]*\)"/\1/p' Cargo.toml)
test -n "$version"
mkdir -p target dist
stage=$(mktemp -d target/source.XXXXXXXX)
root="$stage/Tily_VLE"
mkdir -p "$root/src" "$root/docs" "$root/icons" "$root/tools"
test ! -L docs && test ! -L icons || exit 1
for file in docs/four-corners.png docs/kzones-drag.png .gitattributes Cargo.toml Cargo.lock README.md NOTICE.md LICENSE icons/tily-vle-256.png icons/tily-vle-512.png tily-vle.desktop \
    tools/linux-setup.rs src/main.rs src/storage.rs src/kzones.rs src/language.rs src/designs.rs src/editor.rs src/gallery.rs src/look.rs src/model.rs src/icon_gap.rs src/translations.rs src/placement.rs src/plasma.rs src/tests.rs
do
    test -f "$file" && test ! -L "$file" || exit 1
    install -m644 "$file" "$root/$file"
done
test -f release.sh && test ! -L release.sh || exit 1
test -f tools/build-linux-run.sh && test ! -L tools/build-linux-run.sh || exit 1
install -m755 tools/build-linux-run.sh "$root/tools/"
install -m755 release.sh "$root/release.sh"
printf '%s\n' '/target/' '/dist/' '/releases/' '*.json' '*.log' '.env*' > "$root/.gitignore"
tar --sort=name --format=gnu --owner=0 --group=0 --numeric-owner --mtime=@0 \
    --mode='u+rwX,go+rX,go-w' -czf "$stage/source.tar.gz" -C "$stage" Tily_VLE
output="dist/Tily_VLE-$version-source.tar.gz"
mv -T "$stage/source.tar.gz" "$output"
sha256sum "$output"
