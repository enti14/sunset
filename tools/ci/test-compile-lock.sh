#!/usr/bin/env bash
# Serialize the two large test compiles, preserving the configured compiler cache wrapper.
set -euo pipefail
# Cargo retries E2BIG with newline-delimited response files; inspect without rewriting argv.
classify_args=()
for arg in "$@"; do
  if [[ "$arg" == @* && -f "${arg#@}" ]]; then
    while IFS= read -r line || [ -n "$line" ]; do
      classify_args+=("$line")
    done < "${arg#@}"
  else
    classify_args+=("$arg")
  fi
done
crate_name= previous= test_unit=false
for arg in "${classify_args[@]}"; do
  if [ "$previous" = --crate-name ]; then crate_name=$arg; fi
  case "$arg" in
    --crate-name=*) crate_name=${arg#--crate-name=} ;;
    --test) test_unit=true ;;
  esac
  previous=$arg
done
command=("$@")
if [ -n "${SUNSET_TEST_RUSTC_WRAPPER:-}" ]; then
  command=("$SUNSET_TEST_RUSTC_WRAPPER" "$@")
fi
heavy=false
case "$crate_name" in
  sunset_mod_dimension_game|sunset_hot_paths_game|sunset_game|sunset_official) heavy=true ;;
  sunset_client|sunset_client_lib|sunset_client_gameplay|sunset_gameplay|sunset_gameplay_common|sunset_client_render)
    if $test_unit; then heavy=true; fi ;;
esac
lock_file="${RUNNER_TEMP:?}/sunset-lib-test-compile.lock"
if $heavy; then
  # Keep the lock in flock's parent, not in compiler/cache daemon descendants.
  exec flock -x -o "$lock_file" "${command[@]}"
fi
if [ "${SUNSET_TEST_LOCK_SHARED_OTHERS:-}" = 1 ]; then
  # On 16 GiB hosted runners, small compiles share the lock so heavy units run alone.
  exec flock -s -o "$lock_file" "${command[@]}"
fi
exec "${command[@]}"
