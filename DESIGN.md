# Capsule Nexus version 1 proof

## Boundaries

The Nexus core receives and returns generated binary Signal values. It has no
Datom, JSON, command-line, or process dependency. The translator owns the
external herdr JSON and command line. `crates/emission/ethos/emission.ethos`
is an Emission root. Its HerdrCall carries a command and the execution
settings captured for it. Its ExternalOutcome records what the translator
observed; a lane failure is returned separately as Unobserved. The operations
and their outcomes are plain Library types, matched by the daemon.

## Matrix

`InMemory` is a process-lifetime proof backend. It is nondurable and offers no
restart recovery. The Matrix in `ethos/memory.ethos` declares the owned-pane and
reconciliation records and the standard `Answer` returned by every change;
the pinned generator output is checked in every Nix test run. Reads return
typed snapshots separately. The `Memory` trait is the persistence boundary. Tests use a
deterministic `RefusingMemory` to prove three facts separately: refusal before
an external attempt, an observed external success followed by Memory refusal,
and uncertainty whose reconciliation marker could not be stored.

A pane is acted on only after Memory proves ownership. Each `OwnedPane`
record names its `Owner`, a text caller by its login or a signal peer by its
Peer entry, taken from the principal of the creation it was made by; whose a
pane is, for acting and for listing, is read from that record alone. Closing a pane closes
that pane only. A successful complete list may mark an absent owned pane dead;
a refusal or uncertainty changes no pane to dead. Labels are stored unchanged
in Memory and joined onto public observations there; external observations do
not carry labels.

Each public `Known` carries `State` and `Attempt` as separate facts. `State`
describes the observed pane; `Attempt.Settled` or `Attempt.Uncertain` describes
the one bounded record of the latest attempt. An uncertain attempt therefore
does not invent a pane state, and a later successful reconciliation settles
the attempt independently of the observed state it supplies.

Create is reconciled before it has a pane identity. The launcher gives each
core process a fresh random `InstanceId`; the core pairs it with a monotonic
`Sequence` and stores the resulting `PendingCreation` before emitting. The
translator writes that identifier into the one managed workspace label. A
lost Create result leaves the single pending record actionable. A later
complete workspace snapshot and the same observation cycle's complete pane
snapshot adopt only an exact one-workspace, one-pane join, then consume the
pending record. Ambiguous, malformed, absent, and unrelated observations
leave it pending. This proof Memory remains nondurable, so restart recovery is
outside the proof's guarantee.

## Outcomes repaired from the draft

The vision draft used one broad `Outcome` and did not express the point where
an external effect succeeded but its Memory write failed. The checked contract
keeps one shared `Outcome` and adds `StoreRefused` with a phase:

- `BeforeEmission` — Memory refused before an external attempt.
- `Observed` — the exact successful effect is carried as evidence.
- `Uncertain` — the external effect may have happened and its reconciliation
  marker could not be stored.

Symbolic herdr error codes remain strings. An optional process exit status is
separate. Internal failures never receive invented exit codes.

## Configuration and placement

The Nexus owns the configuration. A meta Configure validates one Set;
refusal preserves the previous snapshot. A ready configuration supplies
the Herdr program, the call and Start timeouts, the output limit, polling,
frame and transport bounds, and the subscriber capacity. Changing the latter
also resizes existing session publishers. The Capsule stores a configured
text budget, but the train serving still parses each request under the
limits in the translator bootstrap.

The pair launches at one Place. Its meta socket is available before the
Nexus is ready; the public Nexus listener opens when the required fields
are set. Each emission carries its execution settings across the socket;
no configuration lock is held during the external call.

## The meta surface is the root

The meta contract carries, beside Configure, the seven pane inputs of the
ordinary contract, with its payloads and its outcomes. A meta pane input
runs the attempt an ordinary one runs, with a wider reach: an owner reaches
the panes recorded under it, the root every recorded pane. A meta Start,
Prompt, Press or Close acts on a pane whoever owns it, and a meta List
answers with every owner’s panes of the session; a pane with no record is
Unknown on both surfaces. A meta Create records the pane under the login the
call’s envelope carries, and that login owns it on the ordinary surface. A
meta Subscribe opens the session’s stream, as an ordinary one does.

Readiness is one, for both surfaces: the eight settings the Nexus needs to
carry out a call. Until they are set there is no Herdr to call: a meta pane
input is answered `Unobserved.Unsubmitted` and nothing is emitted, as the
ordinary listener is not yet open. Configure is answered throughout. The
text budget is kept and answered but bounds nothing yet, so it is not
awaited.

The login of a meta call is the one its envelope carries. nexus-serving
binds no kernel credential to a meta call and the Capsule builds nothing in
its place: who reaches the meta socket is the host’s to settle.

## The Nexus sockets speak exchanges

Both Nexus sockets speak one exchange per connection. The querying side
greets with the digest of the call file and the payload contract it
carries, the ordinary contract on the public socket and the core-meta
contract on the meta socket, and sends the Call with its Caller. A one-shot query ends after its answer; a subscription receives its
stream on that connection. The session stream needs no owner: it opens for
an unbound observer and continues when peer bindings change. On the
ordinary socket a direct signal peer needs a binding only for a pane
operation or owner-filtered List; without it the answer is UnboundPeer.

The Capsule's state is owned by one Kameo actor on the daemon's tokio runtime:
Memory, each pane's owner in its record, reservations and revisions, and for
each session that has a subscriber one `nexus::Publisher` over its panes, which
holds the published state once. Each step an attempt makes on that state is one message; herdr calls
run between the steps on the runtime's blocking pool. The operation that
changes Memory publishes the pane's `Known` whole when Memory answers
`Succeeded` and the Known moved, its label, state or attempt, so a Start's label
reaches every open stream and a pane is told Dead once and leaves the state. The
Publisher is made at a session's first Subscribe and dropped with its last
stream. While it lives, the session's feed observes the session with List's
herdr calls once per polling interval and reconciles what it sees into Memory,
whose changes are published; the feed ends when the Publisher is dropped.

The shared nexus-serving layer serves public and meta connections on the
runtime. Capsule supplies the principal for an admitted exchange and the
body of the query. The shared translator-serving layer reads text within
the bootstrap budget, attaches the Caller, and writes the answers back.
Capsule names two call envelopes and one emission in its translator. The
ordinary and meta envelopes implement `Enveloping`; their answers implement
`Answered`. Capsule retains the conversion between its public meta contract
and the daemon’s core-meta contract. There is no second serving loop.
The CLIs take a datom alone and use the place named in the component's
configuration file. The pair launcher ends both processes when either exits.

## External calls

Each external command bears the checked `Arguable` trait on its own concrete
argument type. The one typed execution path composes that capability with the
one session prefix and decodes through the same concrete command type; there
is no parallel invocation or decoder selection table.
Successful Herdr JSON is decoded only from stdout. A nonzero process result is
decoded only from Herdr's documented stderr error envelope, with no fallback
between the channels. The Herdr interpreter emits the shared contract’s bounded `ProcessCall` with
`StandardInput::Null`. It captures stdout and stderr within one output limit.
Ethos Zero generates the carrier’s associated outcome but no body for the
root dispatch. The one handwritten arm wraps the carrier’s observed outcome. `Subscribe` is routed once into its
dedicated stream, one exchange on the Nexus; it has no parallel one-shot fallback.

Ethos Zero generates one crate’s declarations together. A call’s digest
therefore reaches its payload through the local Rust module; the generated
payload in turn incorporates its external contract. The argument Library
names its four native command carriers at `:crate:`: these types belong to
the local Emission, not an imported Signal or Library. They are not extra
wire-digest edges.

Every authored Ethos contract has its own generated-file comparison.
The aggregate `generated` check depends on all of those checks; it does not
stand in for any individual comparison.

## External state

The translator maps herdr status to public state as follows: positively
detected readiness is `Idle`; working or blocked is `Busy`; a present pane
without positive readiness is `Open`; absence becomes `Dead` only after a
successful complete snapshot. Failed, malformed, partial, or timed-out listing
is `Refused` or `Uncertain` and never a complete empty snapshot.
