#!/bin/sh
# Puts the pinned Rattle source and compiler beside this checkout, for GitHub Actions.
# The compiler is an unofficial prebuilt copy. Both hashes are checked, and the compiler's
# hash equals that of a rebuild from the pinned source (records/rattle-run-results.md).
set -eu
cd "$(dirname "$0")/.."
commit=$(cat RATTLE_COMMIT)
archive=rattle-3237c14-linux-x86_64.tar.gz
[ -d ../rattle ] || git clone -q https://github.com/anthropics/rattle ../rattle
git -C ../rattle checkout -q "$commit"
curl -fsSL -o "/tmp/$archive" "https://github.com/rattle-school/rattle-toolchain/releases/download/3237c14-1/$archive"
echo "f7617c3ebba78de26fa8404bbdf28a98fce983dd30350ae16591f0786d5bc47f  /tmp/$archive" | sha256sum -c -
tar -xzf "/tmp/$archive" -C /tmp rattle-3237c14-linux-x86_64/rattle/build/rattle rattle-3237c14-linux-x86_64/rattle/build/notices
echo "f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0  /tmp/rattle-3237c14-linux-x86_64/rattle/build/rattle" | sha256sum -c -
mkdir -p ../rattle/rattle/build
cp -r /tmp/rattle-3237c14-linux-x86_64/rattle/build/. ../rattle/rattle/build/
echo "$commit" > ../rattle/rattle/build/commit
[ ! -d printshop ] || ln -sfn "$(cd ../rattle && pwd)" printshop/rattle
