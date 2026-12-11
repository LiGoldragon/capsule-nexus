# capsule-nexus

Branch `poc/translator-astra` is a proof on the published Capsule v0.10.0,
not a release. The ordinary and meta CLIs still take one Datom each. The
unchanged `translator-client` and `translator-serving` implementations
supply both text sockets, Caller, binary exchange, framing and subscriptions.

**What changes at the emission boundary:** the Nexus, rather than the
translator, answers `Configure.HerdrPath`, `CallTimeout` and `OutputLimit`.
It binds the three current values to every outgoing Herdr command. A
running call retains its snapshot; subsequent requests use the new values.
The generated `HerdrCall` implements `Emittable<Outcome = ExternalOutcome>`.
Its only external effect is a bounded `ProcessCall` with an argv vector.
No socket, parser, process policy or program path is copied per verb.

- [Emission declaration](crates/emission/ethos/emission.ethos) — the internal
  Signal-root stand-in, shared by sender and receiver.
- [Herdr implementation](crates/emission/src/herdr.rs) — command words, argv
  and observed JSON for all eight verbs. Only the translator enables `herdr`.
- [translator-emission](crates/translator-emission/src/lib.rs) — the shared
  trait and process executor, with no Capsule, Herdr, Signal or Datom dependency.
  It lives in the proof workspace, so no change to shared translator main is needed.
- [Paired test](checks/delayed-start.sh) — replaces the live Herdr executable
  and output cap over the actual meta CLI and checks ordinary CLI results.

The emission handler keeps no settings. The **v0 front** still keeps the live
parser budget (`Configure.TextBudget`); the v0 public and meta contracts,
ownership checks and pane operations are not replaced. This proof does not
claim to implement a new Matrix format or the v1 organization runtime.

The current `InMemory` backend is explicitly nondurable and provides no
restart recovery. A Subscribe is answered by a stream: `Opened` with the
session's panes that are not Dead, whoever owns them, then each pane that
moved once as `Changed`, the pane whole with its label and attempt, and `Lagged` with the panes anew for a subscriber that fell behind,
which goes on from them. All subscribers to one session share one Publisher and
one feed; successful disappearance tells `Dead` once; refused or uncertain
observations preserve the last verified state. A Configure of the subscriber
capacity resizes every session's Publisher, and each open stream follows it. A
disconnected reader subscribes again and is given the state.

Build the full check through Nix:

```sh
nix build --no-link .#checks.x86_64-linux.default --option max-jobs 0 -L
```
