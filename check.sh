#!/bin/sh
# Compile every Rust example and run the tests in those that have them.
out=$(mktemp -d); failed=0; n=0
for f in examples/ch*/*.rs; do
    n=$((n+1))
    if grep -q '#\[test\]' "$f"; then
        rustc --edition 2024 --test "$f" -o "$out/t" 2>"$out/log" && "$out/t" >"$out/log" 2>&1
    else
        rustc --edition 2024 "$f" -o "$out/x" 2>"$out/log"
    fi || { echo "FAIL $f"; cat "$out/log"; failed=$((failed+1)); }
done
rm -rf "$out"
echo "$n files checked, $failed failed"
[ "$failed" -eq 0 ]
