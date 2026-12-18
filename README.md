# capsule-nexus

Branch `integration/joint-translator`, owned by { Code TranslatorAstra }, integrates
the shared translator with the Capsule Nexus. It is not deployed. The public,
meta and Emission contracts are written in Ethos. The pure core handles pane
state; only the translator enables Herdr's command line, JSON and process execution.

The translator repository serves both text lanes and the emission lane.
Capsule names its two calls and native Emission and implements
`Emittable for HerdrCall`. When an operation emits, the Nexus binds the
configured program and bounds once. The translator builds a typed
`ProcessCall` and decodes Herdr's answer. A lost emission yields
`Unobserved`, distinct from any answer Herdr made.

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
nix build --no-link .#checks.x86_64-linux.default
```
