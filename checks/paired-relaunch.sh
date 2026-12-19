#!/usr/bin/env bash
set -euo pipefail

package=${1:?package}
base=$(mktemp -d)
milliseconds=60000
# The id of each Model is written here once; the one the meta call sets is
# read from what is written.
model_ids=(
  Fable=claude-fable-5-2
  Opus=claude-opus-5-5
  Sonnet=claude-sonnet-5-5
  Haiku=claude-haiku-5-5
  Astra=gpt-6.3-astra
  Sol=gpt-6.2-sol
  Luna=gpt-6-luna
  Terra=gpt-6.1-terra
)
latest=
haiku_id=
for model_pair in "${model_ids[@]}"; do
  latest+=" ${model_pair%%=*}.${model_pair#*=}"
  [[ ${model_pair%%=*} != Haiku ]] || haiku_id=${model_pair#*=}
done
launchers=()

cleanup() {
  set +e
  for launcher in "${launchers[@]:-}"; do
    [[ -n $launcher ]] && kill "$launcher" 2>/dev/null
  done
  wait 2>/dev/null
  rm -rf "$base"
}
trap cleanup EXIT

start_pair() {
  local generation=$1
  export XDG_RUNTIME_DIR=$base/$generation/run
  export HOME=$base/$generation/home
  export XDG_CONFIG_HOME=$base/$generation/config
  mkdir -p "$XDG_CONFIG_HOME/nexus"
  printf '{ one }\n' >"$XDG_CONFIG_HOME/nexus/capsule.datom"
  directory=$XDG_RUNTIME_DIR/nexus/one
  state=$HOME/.local/state/nexus/one
  mkdir -p "$directory" "$state"
  "$package/bin/capsule-configuration" "$state/capsule-configuration.signal" \
    "{ { /bin/true $milliseconds } [$latest ] }"
  place="{ one $directory $state }"
  "$package/bin/capsule-pair" "$place" >"$base/$generation.log" 2>&1 &
  pair_pid=$!
  launchers+=("$pair_pid")
  child_pids=()
  for _ in $(seq 1 100); do
    read -r -a child_pids <<<"$(cat "/proc/$pair_pid/task/$pair_pid/children" 2>/dev/null || true)"
    [[ ${#child_pids[@]} -eq 2 && -S $directory/capsule-meta-translator.sock ]] && break
    sleep .05
  done
  [[ ${#child_pids[@]} -eq 2 ]]
  [[ -S $directory/capsule-meta-translator.sock ]]
  "$package/bin/capsule-meta" "Configure.Latest.Haiku.$haiku_id" \
    | grep -q Configured
}

stop_one_and_require_survivor_exit() {
  local first=${child_pids[0]} survivor=${child_pids[1]}
  kill "$first"
  if wait "$pair_pid"; then
    echo 'paired launcher unexpectedly succeeded after a child exited' >&2
    return 1
  fi
  for _ in $(seq 1 100); do
    kill -0 "$survivor" 2>/dev/null || return 0
    sleep .02
  done
  echo 'paired launcher left its survivor running' >&2
  return 1
}

start_pair first
old_children=("${child_pids[@]}")
stop_one_and_require_survivor_exit

start_pair second
for old in "${old_children[@]}"; do
  for fresh in "${child_pids[@]}"; do
    [[ $old != "$fresh" ]]
  done
done
stop_one_and_require_survivor_exit

echo PAIRED_RELAUNCH_OK
