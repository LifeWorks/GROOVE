#!/usr/bin/env bash
# Supply the XKB runtime in the hosted runner's temporary directory.
set -euo pipefail
[[ $(uname -sm) == "Linux aarch64" && "$RUNNER_OS" == Linux ]]
out=$PWD/platform-evidence
mkdir -p "$out"
prefix=$(mktemp -d "$RUNNER_TEMP/studio-xkb.XXXXXXXX")
cd "$prefix"
# Use Ubuntu's signed package lists. No system installation or global configuration.
packages=(libxkbcommon-x11-0 libxkbcommon0 libxcb-xkb1)
if ! apt-get download "${packages[@]}"; then
    mkdir -p lists/partial cache
    opts=(-o "Dir::State::Lists=$PWD/lists" -o "Dir::Cache=$PWD/cache" -o Acquire::Languages=none)
    apt-get "${opts[@]}" update
    apt-get "${opts[@]}" download "${packages[@]}"
fi
for package in ./*.deb; do
    dpkg-deb --extract "$package" runtime
done
lib="$PWD/runtime/usr/lib/aarch64-linux-gnu"
test -e "$lib/libxkbcommon-x11.so.0"
sha256sum ./*.deb | tee "$out/keyboard-packages.sha256"
echo "STUDIO_XKB=$lib" >>"$GITHUB_ENV"
