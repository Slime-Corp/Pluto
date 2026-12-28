#!/usr/bin/env bash
# Fuzzes the targets of frozen/fuzz/ (docs/adr/0048-fuzzing-with-cargo-fuzz-replayed-as-tests.md),
# each for a time and under a memory cap. Run it in `nix develop .#fuzz`:
#
#   scripts/fuzz.sh [--time SECONDS] [--memory MEGABYTES] [TARGET...]
#
# Every target by default (`cargo fuzz list`), 60 seconds and 2,048 MB each. A run
# starts from frozen/fuzz/regressions/<target>/ and grows its corpus in target/fuzz-corpus/, which is
# not committed. An input that fails lands in frozen/fuzz/artifacts/<target>/: shrink it with
# `cargo fuzz tmin --fuzz-dir fuzz <target> <input>` in frozen/, fix its cause with the test that fails
# first, then move it to frozen/fuzz/regressions/<target>/ under a name that says what it found; the
# fuzzed crate's tests replay it from then on.
#
# A fuzz build instruments the whole client: it refuses to start under 20 GB free.
set -euo pipefail
cd "$(dirname "$0")/.."

time=60
memory=2048
wanted=()
while [ $# -gt 0 ]; do
  case "$1" in
    --time) time="$2"; shift 2 ;;
    --memory) memory="$2"; shift 2 ;;
    -*)
      echo "usage: scripts/fuzz.sh [--time SECONDS] [--memory MEGABYTES] [TARGET...]" >&2
      exit 2
      ;;
    *) wanted+=("$1"); shift ;;
  esac
done

failed=()
# The targets build in the workspace they fuzz, frozen/.
mapfile -t targets < <(cd frozen && cargo fuzz list --fuzz-dir fuzz)
selected=()
for target in "${targets[@]}"; do
  if [ ${#wanted[@]} -eq 0 ] || [[ " ${wanted[*]} " == *" $target "* ]]; then
    selected+=("$target")
  fi
done
if [ ${#selected[@]} -eq 0 ]; then
  echo "fuzz: no target named ${wanted[*]}" >&2
  exit 2
fi
free=$(df --output=avail -BG . | tail -1 | tr -dc '0-9')
if [ "$free" -lt 20 ]; then
  echo "fuzz: ${free} GB free, under 20: free some space first (cargo clean)" >&2
  exit 1
fi
for target in "${selected[@]}"; do
  printf '\n== frozen/fuzz: %s, %s s under %s MB\n' "$target" "$time" "$memory"
  corpus="$PWD/target/fuzz-corpus/frozen/$target"
  mkdir -p "$corpus"
  # The first folder takes what the run finds; the regressions are read only.
  if ! (cd frozen && cargo fuzz run --fuzz-dir fuzz "$target" "$corpus" "fuzz/regressions/$target" -- \
    -max_total_time="$time" -rss_limit_mb="$memory" -malloc_limit_mb="$memory"); then
    failed+=("$target")
  fi
done

if [ ${#failed[@]} -gt 0 ]; then
  echo "fuzz: failures in ${failed[*]}; their inputs are in frozen/fuzz/artifacts/" >&2
  exit 1
fi
echo "fuzz: every target ran ${time} s without a failure"
