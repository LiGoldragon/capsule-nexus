#!/usr/bin/env bash
set -euo pipefail

package=${1:?package}
base=$(mktemp -d)
pair=
cleanup() {
  set +e
  [[ -n $pair ]] && kill "$pair" 2>/dev/null
  wait "$pair" 2>/dev/null
  rm -rf "$base"
}
trap cleanup EXIT

export XDG_RUNTIME_DIR=$base/run
export HOME=$base/home
directory=$XDG_RUNTIME_DIR/nexus/one
state=$HOME/.local/state/nexus/one
workspace=$base/workspace
mkdir -p "$directory" "$state" "$workspace"
place="{ one $directory $state }"

{
printf '#!%s\n' "$(command -v bash)"
cat <<'EOF'
set -euo pipefail
case "$3:$4" in
  workspace:create)
    printf '%s\n' '{"id":"cli:workspace:create","result":{"type":"workspace_created","workspace":{},"tab":{},"root_pane":{"pane_id":"w:p","terminal_id":"t","workspace_id":"w","tab_id":"tab","focused":true,"agent_status":"unknown","revision":1}}}'
    ;;
  agent:start)
    sleep .20
    printf '%s\n' '{"id":"cli:agent:start","result":{"type":"agent_started","agent":{"terminal_id":"t","name":"probe","agent":"codex","agent_status":"idle","workspace_id":"w","tab_id":"tab","pane_id":"w:p","focused":true,"interactive_ready":true,"revision":2},"argv":["codex"]}}'
    ;;
  *) exit 19 ;;
esac
EOF
} >"$base/herdr-fixture"
chmod +x "$base/herdr-fixture"

"$package/bin/capsule-pair" "$place" >"$base/pair.log" 2>&1 &
pair=$!
for _ in $(seq 1 100); do
  [[ -S $directory/capsule-meta-translator.sock && -S $directory/capsule-meta.sock ]] && break
  sleep .02
done
[[ -S $directory/capsule-meta-translator.sock ]]
[[ -S $directory/capsule-meta.sock ]]

meta="$package/bin/capsule-meta"
public="$package/bin/capsule"

# A CLI takes its datom alone; its place is its configuration's. With none,
# or one it cannot understand, it refuses naming the file, exit 2, and sends
# nothing.
export XDG_CONFIG_HOME=$base/config
configuration=$XDG_CONFIG_HOME/nexus/capsule.datom
status=0
"$meta" 'Configure.Polling.100' 2>"$base/missing.err" || status=$?
(( status == 2 ))
grep -q "^Missing\..*$configuration" "$base/missing.err"
mkdir -p "$XDG_CONFIG_HOME/nexus"
printf '{ }\n' >"$configuration"
status=0
"$public" 'List.main' 2>"$base/invalid.err" || status=$?
(( status == 2 ))
grep -q "^Invalid\..*$configuration" "$base/invalid.err"
printf '{ one }\n' >"$configuration"
"$meta" "Configure.HerdrPath.$base/herdr-fixture" >/dev/null
"$meta" 'Configure.CallTimeout.50' >/dev/null
"$meta" 'Configure.OutputLimit.1048576' >/dev/null
"$meta" 'Configure.TextBudget.{ 1048576 64 }' >/dev/null
"$meta" 'Configure.StartTimeout.1000' >/dev/null
"$meta" 'Configure.Polling.100' >/dev/null
"$meta" 'Configure.FrameCapacity.8388608' >/dev/null
"$meta" 'Configure.SubscriberCapacity.8' >/dev/null
"$meta" 'Configure.TransportTimeout.50' | grep -q Ready

"$public" "Create.{ main $workspace [] }" | grep -q 'Created.Created'
began=$(date +%s%3N)
"$public" 'Start.{ { main w:p } { probe Codex Configured [] } label }' \
  | grep -q 'Started.Done'
ended=$(date +%s%3N)
(( ended - began >= 150 ))

"$meta" 'Configure.StartTimeout.40' >/dev/null
"$public" 'Start.{ { main w:p } { probe Codex Configured [] } label }' \
  | grep -q Uncertain

nexus_ready() {
  tr '\n' ' ' | grep -Eq '^Configured\.\{.*[[:space:]]Nexus[[:space:]]+Ready[[:space:]]*\}'
}

# Change the executable and cap through the live meta socket. Each new Create
# crosses the same pair; a stale translator setting cannot produce these ids.
sed 's/w:p/w:replacement/g' "$base/herdr-fixture" >"$base/replacement"
chmod +x "$base/replacement"
"$meta" "Configure.HerdrPath.$base/replacement" | nexus_ready
"$meta" 'Configure.HerdrPath.relative' | grep -q ConfigureRefused
"$public" "Create.{ changed $workspace [] }" | grep -q 'w:replacement'
"$meta" 'Configure.OutputLimit.1' | nexus_ready
"$public" "Create.{ limited $workspace [] }" | grep -q Uncertain
"$meta" 'Configure.OutputLimit.1048576' | nexus_ready
"$meta" "Configure.HerdrPath.$base/herdr-fixture" | nexus_ready
"$public" "Create.{ restored $workspace [] }" | grep -q 'w:p'

echo DELAYED_START_OK
echo EMISSION_RECONFIGURATION_OK
