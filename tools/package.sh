#!/usr/bin/env bash
set -euo pipefail
version=$(python3 -c 'import tomllib; print("v" + tomllib.load(open("Cargo.toml","rb"))["package"]["version"])')
[[ "$version" == "${1:?expected version tag}" ]] || { echo "Tag must match $version" >&2; exit 1; }
mkdir -p dist
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
name="originai-$version"
root="$tmp/$name"
mkdir -p "$root"/{linux-x86_64,arm64-v8a,armeabi-v7a,android-x86_64,include}
cp include/originai.h include/originai_v3.h include/originai_v4.h include/originai_v5.h include/originai_v6.h include/originai_v7.h include/originai_v8.h include/originai_v9.h include/originai_v10.h include/originai_dictionary_v11.h include/originai_v11.h include/originai_v12.h include/originai_v13.h include/originai_v14.h include/originai_v15.h include/originai_v16.h include/originai_v17.h include/originai_v18.h include/originai_v19.h include/originai_v20.h "$root/include/"
cp docs/api-contract.md docs/android-performance.md "$root/"
cp target/release/{liboriginai.so,originai-cli} "$root/linux-x86_64/"
cp target/aarch64-linux-android/release/liboriginai.so "$root/arm64-v8a/"
cp target/armv7-linux-androideabi/release/liboriginai.so "$root/armeabi-v7a/"
cp target/x86_64-linux-android/release/liboriginai.so "$root/android-x86_64/"
(cd "$root" && sha256sum */* *.md > SHA256SUMS)
tar -C "$tmp" -czf "dist/$name.tar.gz" "$name"
mkdir "$tmp/verify"
tar -C "$tmp/verify" -xzf "dist/$name.tar.gz"
(cd "$tmp/verify/$name" && sha256sum --check SHA256SUMS)
(cd dist && sha256sum "$name.tar.gz" > "$name.tar.gz.sha256" && sha256sum --check "$name.tar.gz.sha256")
