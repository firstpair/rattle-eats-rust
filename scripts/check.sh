#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
mkdir -p build
rustc --edition=2021 examples/counter/src/main.rs -o build/counter
rustc --edition=2021 examples/report.rs -o build/report
test "$(build/counter)" = "$(printf 'tea: 2\nmilk: 0')"
test "$(build/report)" = "$(printf 'coffee 1\ntea 2')"
for file in tests report quota_oracle; do
  rustc --edition=2021 --test examples/$file.rs -o build/check-$file
  build/check-$file
done
lean examples/Counter.lean
rustc --edition=2021 --crate-name quota --crate-type lib \
  examples/quota_oracle.rs -o build/libquota.rlib
rustc --edition=2021 examples/till/src/main.rs \
  --extern quota=build/libquota.rlib -o build/till
test "$(build/till)" = "$(printf 'accepted 255\nfull')"
