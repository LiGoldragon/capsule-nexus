#!/usr/bin/env bash
# The live proof of the Capsule Nexus 1.1.1, on a Herdr of its own.
#
#   proof/live-capsule.sh <package-dir> <herdr-path> <directory> [<harness> <model.effort>]
#
# <package-dir> is the built package (`nix build .#default`): its bin/ holds
# capsule, capsule-meta, capsule-pair and capsule-configuration. <herdr-path>
# is the herdr the Nexus is configured with and the one this script runs.
# <directory> is where the agent works. <harness> and <model.effort> are the
# Start's (Claude and Haiku.Low when not given). A Start herdr refuses closes
# its pane, so nothing is pressed to get past a dialog. A herdr call may take
# CAPSULE_HERDR_MILLISECONDS (60000 when not given).
#
# This starts a real agent in a pane and prompts it once, a billed turn. It never names the session `default` and never touches another
# session: the session is four random lowercase letters, a name no existing
# session of this herdr holds, and the herdr configuration home is a
# temporary directory, so no session of yours is even visible to it. On exit,
# whatever happened, the pair is stopped and the session is stopped and
# deleted.
set -euo pipefail

package=${1:?usage: live-capsule.sh <package-dir> <herdr-path> <directory>}
herdr=${2:?herdr path}
directory=${3:?directory}
harness=${4:-Claude}
model=${5:-Haiku.Low}
milliseconds=${CAPSULE_HERDR_MILLISECONDS:-60000}

base=$(mktemp -d)
export XDG_RUNTIME_DIR=$base/run
export XDG_STATE_HOME=$base/state
export XDG_CONFIG_HOME=$base/config
mkdir -p "$XDG_RUNTIME_DIR" "$XDG_STATE_HOME" "$XDG_CONFIG_HOME/nexus"

# A session name no session holds: four random lowercase letters, never
# `default`, and one whose server is not running.
session=
for _ in $(seq 1 20); do
  candidate=$(LC_ALL=C tr -dc 'a-z' </dev/urandom | head -c 4 || true)
  [[ $candidate != default ]] || continue
  if [[ $("$herdr" --session "$candidate" status server) == *'status: not running'* ]]; then
    session=$candidate
    break
  fi
done
[[ -n $session ]] || { echo "no free session name" >&2; exit 1; }

runtime_place=$XDG_RUNTIME_DIR/nexus/$session
state_place=$XDG_STATE_HOME/nexus/$session
mkdir -p "$runtime_place" "$state_place"
printf '{ %s }\n' "$session" >"$XDG_CONFIG_HOME/nexus/capsule.datom"

server_pid=
pair_pid=
cleanup() {
  status=$?
  set +e
  if [[ -n $pair_pid ]]; then
    kill "$pair_pid" 2>/dev/null
    wait "$pair_pid" 2>/dev/null
  fi
  "$herdr" session stop "$session" >/dev/null 2>&1
  [[ -n $server_pid ]] && wait "$server_pid" 2>/dev/null
  "$herdr" session delete "$session" >/dev/null 2>&1
  rm -rf "$base"
  exit "$status"
}
trap cleanup EXIT

say() { printf '%s\n' "$*"; }
ask() { # ask <command> <datom>: runs it, prints the datom and its answer, keeps the answer
  local answer
  answer=$("$package/bin/$1" "$2")
  say "$1 '$2'"
  say "  $answer"
  reply=$answer
}

# The Herdr of its own.
"$herdr" --session "$session" server >"$base/herdr.log" 2>&1 &
server_pid=$!
server_running() {
  [[ $("$herdr" --session "$session" status server 2>/dev/null) == *'status: running'* ]]
}
for _ in $(seq 1 100); do
  server_running && break
  sleep .1
done
server_running || { echo "the herdr server did not start" >&2; cat "$base/herdr.log" >&2; exit 1; }

# The Nexus, from its configuration file. The id of each Model is written
# here once; the one this run starts is read from what is written.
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
model_head=${model%%.*}
model_id=
for model_pair in "${model_ids[@]}"; do
  latest+=" ${model_pair%%=*}.${model_pair#*=}"
  [[ ${model_pair%%=*} != "$model_head" ]] || model_id=${model_pair#*=}
done
[[ -n $model_id ]] || { echo "unknown model: $model" >&2; exit 1; }
"$package/bin/capsule-configuration" "$state_place/capsule-configuration.signal" \
  "{ { $herdr $milliseconds } [$latest ] }"
place="{ $session $runtime_place $state_place }"
"$package/bin/capsule-pair" "$place" >"$base/pair.log" 2>&1 &
pair_pid=$!
for _ in $(seq 1 200); do
  [[ -S $runtime_place/capsule.sock && -S $runtime_place/capsule-translator.sock ]] && break
  kill -0 "$pair_pid" 2>/dev/null || { cat "$base/pair.log" >&2; exit 1; }
  sleep .05
done
[[ -S $runtime_place/capsule.sock ]] || { cat "$base/pair.log" >&2; exit 1; }

ask capsule-meta "Configure.Latest.$model_head.$model_id"
agent_status() {
  "$herdr" --session "$session" agent list | python3 -c '
import json, sys
pane = sys.argv[1]
for agent in json.load(sys.stdin)["result"]["agents"]:
    if agent["pane_id"] == pane:
        print(agent["agent_status"])
        break
' "$pane_id"
}
ask capsule "Start.{ $session { Test Spiritual.Capsule } $harness $model $directory None }"
if [[ $reply == Started.* ]]; then
  pane=${reply#Started.}
  # The pane is `{ <session> <id> }`; herdr knows it by its id.
  pane_id=$(sed -E 's/^\{ *[^ ]+ +(.*[^ ]) *\}$/\1/' <<<"$pane" | sed 's/«//g; s/»//g')
  ask capsule "List.$session"
  [[ $reply == *"$pane_id"* ]] || { echo "the listing does not hold the pane" >&2; exit 1; }
else
  echo "the start was not answered Started: $reply" >&2
  exit 1
fi

# One prompt, and the wait until herdr lists the agent idle again: first
# until it works (it may be done before a poll sees it), then until it rests.
ask capsule "Prompt.{ $pane Notice.«Reply with one word, nothing more: ready.» }"
[[ $reply == Prompted ]] || { echo "the prompt was not answered Prompted" >&2; exit 1; }
for _ in $(seq 1 60); do
  [[ $(agent_status) == idle ]] || break
  sleep .5
done
rested=
for _ in $(seq 1 360); do
  if [[ $(agent_status) == idle ]]; then
    rested=yes
    break
  fi
  sleep .5
done
say "the agent is listed idle again: ${rested:-no, not within three minutes}"
[[ -n $rested ]] || exit 1
# What the pane shows now, read from herdr and not written to: the prompt as
# the translator wrote it, and the model's answer.
say "the pane, its last lines:"
"$herdr" --session "$session" pane read "$pane_id" | grep -v '^[[:space:]]*$' | tail -n 12 | cut -c1-100

ask capsule "Press.{ $pane [ Escape ] }"
[[ $reply == Pressed ]] || { echo "the press was not answered Pressed" >&2; exit 1; }
ask capsule "Close.$pane"
[[ $reply == Closed ]] || { echo "the close was not answered Closed" >&2; exit 1; }
ask capsule "List.$session"
if [[ $reply == *"$pane_id"* ]]; then
  echo "the pane is still listed after Close" >&2
  exit 1
fi
say "LIVE_CAPSULE_PROOF_OK"
