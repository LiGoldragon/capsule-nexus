# capsule-nexus

Version 0 proof of the Nexus that owns herdr panes. The public, meta, and
Emission contracts are authored in Ethos and generated without hand-written
wire types. The pure core owns the pane Matrix and outcome transitions; the
translator owns Datom, JSON, and process execution.

`crates/emission/ethos/emission.ethos` is an Emission root: the herdr call
with the shared contract’s `Program` and `Timeout`, and the outcome the translator observed.
The daemon binds those settings at the emission socket. Only the translator
enables the Herdr interpreter; it emits a bounded `ProcessCall` with null
standard input. The shared adapter serves Capsule’s ordinary and meta calls.

The ordinary surface acts only on the panes its caller owns. The meta
surface is the root of the Nexus: beside Configure it carries Create, Start,
Prompt, Press, Close, List and Subscribe, and acts on any pane, whoever owns
it. A pane it creates is recorded under the login its call carries.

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
nix build .#checks.x86_64-linux.default --option max-jobs 0 -L
```
