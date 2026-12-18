# Capsule Nexus version 1 proof

## Boundaries

The Nexus core receives and returns generated binary Signal values. It has no
Datom, JSON, command-line, or process dependency. The translator owns the
external herdr JSON and command line. `crates/emission/ethos/emission.ethos`
is an Emission root: its `HerdrCall.{ Program Bounds Herdr }` is bound by
the emitter from `Herdr.{ Session Verb }` and the configuration of this
attempt. `ExternalOutcome` describes what the interpreter observed.
A failed emission lane returns the Nexus's `Unobserved`, not an emission
variant and not a Herdr refusal.

Ethos-zero emits the Rust root names `Input` and `Output` for a Signal, as the
vision calls them, with its `Answering` and `Answerable` traits beside them.
The pinned Ethos Zero does not generate the dispatch from the Emission root to its
variant. The interpreter implements the shared `Emittable` on `HerdrCall`;
one exhaustive match on `Emission` wraps its result.

## Memory

`InMemory` is a process-lifetime proof backend. It is nondurable and offers no
restart recovery. `ethos/memory.ethos` declares the owned-pane and
reconciliation records and the standard `Answer` returned by every change;
the pinned generator output is checked in every Nix test run. Reads return
typed snapshots separately. The `Memory` trait is the persistence boundary. Tests use a
deterministic `RefusingMemory` to prove three facts separately: refusal before
an external attempt, an observed external success followed by Memory refusal,
and uncertainty whose reconciliation marker could not be stored.

A pane is acted on only after Memory proves ownership. Closing a pane closes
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

The Nexus keeps the whole configuration; the translator keeps nothing. One
flat typed `Set` validates and applies one field; refusal preserves the
previous partial snapshot. The Nexus keeps the herdr path, the call timeout
and the output limit beside its start, polling, frame-capacity, transport and
subscriber-capacity limits; the subscriber capacity is the capacity a session's
Publisher is made with, held by the Capsule actor alone: a Configure of it sets
the actor's capacity and resizes every session's Publisher in the actor's turn,
each open stream following it, so a Subscribe that read its configuration
earlier still opens at the capacity held now. One more than the capacity behind
is handed `Lagged` with the panes as they stand and goes on.
The herdr path, the call timeout and the output limit reach the translator
inside each emission (`BindingHerdr for ReadyCoreConfiguration`): a start
runs within the start timeout, every other call within the call timeout.
The proof still refuses `Configure.TextBudget` and parses under its launch
limits. That is an open integration item, not the v0 behavior to ship: the
live parser limit must be changeable without introducing a second keeper.
The Nexus reports the fields it still awaits and becomes ready
only when all of its fields are present and their cross-field constraints
hold. Defaults
are deployment data, not Rust literals. Each attempt captures the fields it
uses without holding Memory across external I/O.

`capsule-pair` takes one inline `Place`, starts both children and gives
each its binary bootstrap. Both receive the same place and admission limits.
The Nexus also receives the translator's kernel identity and an instance ID;
the translator receives the launch text limits. Admission includes the
retry delay for recoverable listener errors. Each process binds two sockets,
public and meta, in that place's runtime directory. The CLI reads its place
name from its configuration, not from an argument or a registry.

The meta surfaces are admitted under bootstrap limits before runtime settings
exist. Public service becomes ready only after the owning process has a
complete valid configuration. The public text and emission lanes share the
public translator socket; meta text has its own translator socket.

## The Nexus sockets speak exchanges

Both Nexus sockets, public and meta, speak `signal`'s exchange layer. The
querying side greets a connection once with the digest of its call contract's
authored source (`crates/wire/ethos/public-call.ethos` or `meta-call.ethos`);
a peer built from another source is refused and the connection closes. After
the greeting there is one `Dispatch::Query`, carrying the public or meta
call with its Caller. `Delivery::End` ends that exchange and the connection;
another query opens another connection.

A one-answer input is answered by one `Delivery::Answer` on its exchange, and
the exchange ends with it. A Subscribe is an exchange that goes on answering,
one Answer per frame of its stream, `Subscribed.Stream<Panes Known>`:
`Opened` first, with the panes the Capsule holds in the session that are not
Dead, whoever owns them; then each pane that moved as `Changed`, its `Known`
whole; and `Lagged` with the panes anew
for a subscriber that fell more than the subscriber capacity behind, which goes
on from them. A refused Subscribe is answered once, `SubscribeRefused`.
A bound caller may observe; acting stays the owner's. An unbound binary
peer is answered `UnboundPeer` without opening a stream or attempting an operation. A subscription withdrawn with its
peer's binding closes its connection; the querying side unsubscribes by
abandoning the exchange or closing the connection.

The Capsule's state is owned by one Kameo actor on the daemon's tokio runtime:
Memory, ownership, reservations and revisions, and for each session that has a
subscriber one `nexus::Publisher` over its panes, which holds the published
state once. Each step an attempt makes on that state is one message; herdr calls
run between the steps on the runtime's blocking pool. The operation that
changes Memory publishes the pane's `Known` whole when Memory answers
`Succeeded` and the Known moved, its label, state or attempt, so a Start's label
reaches every open stream and a pane is told Dead once and leaves the state. The
Publisher is made at a session's first Subscribe and dropped with its last
stream. While it lives, the session's feed observes the session with List's
herdr calls once per polling interval and reconciles what it sees into Memory,
whose changes are published; the feed ends when the Publisher is dropped.

The public socket answers each exchange on a task of its own, so several
connections and their subscriptions run concurrently; a subscription's task is woken by
its stream's next frame or by its closing, never by a timer; the authority is the
connection's, taken from its peer credentials at accept, and each Call's Caller
is checked against it. The greeting must arrive within the transport timeout;
after it a connection may be quiet. The meta socket is served the same way,
its connections side by side on the runtime, each frame within the
bootstrap admission's deadline; its contract has no subscription, so each
Configure is answered once and ended.

This serving is every Nexus's, written once in the nexus repository:
`nexus-serving` holds the listeners, the paired-peer admission, the meta and
public exchange loops and the emission lane, `nexus-exchange` the framing,
the socket names and the lanes, and `nexus-querying` the translator's
querying end. The Capsule writes only its bodies: the meta Call answered by
configuring (`MetaAnswering`), the public Call admitted, attempted and
answered (`PublicServing`), and the peers a meta Configure binds
(`PeerAdmitting`).

The translator's side is every translator's too, written once in the
translator repository: `translator-client` holds the CLIs' text lanes,
the socket of each named after the Nexus in the place's runtime directory,
and `translator-serving` both translator sockets, the Caller from
SO_PEERCRED, text read within a
budget, the Call carried to the Nexus and every answer written back until
the Nexus ends the exchange, the emission lane, the
translator's bootstrap frame and the pair launcher, which writes the core
its `NexusBootstrap` with a fresh instance identifier and ends both
processes when it is told to end, by SIGTERM or SIGINT, or when either
ends. Every exchange ends,
a one-answer exchange after its answer, so a refused Subscribe ends with its
refusal and its CLI exits after printing it. A CLI takes its datom alone,
`capsule '<datom>'` and `capsule-meta '<datom>'`: its place is the one
`$XDG_CONFIG_HOME/nexus/capsule.datom` (`~/.config/nexus/capsule.datom`)
names, `{ <place-name> }`, and a configuration missing, unreadable or
invalid is refused naming the file, exit 2, with nothing sent. 

The shared adapter in `translator-serving` is the text and socket implementation
for both call contracts. Capsule names its component, public call, meta call
and emission there. The envelope and its answer implement `Enveloping` and
`Answered` from `translator-contract`. That library also owns `Emittable`,
with one associated outcome and no translator argument. Capsule implements
it for the native `HerdrCall`; the root delegates to that one variant. The
Herdr interpreter emits a bounded `ProcessCall`, it does not serve a socket.
None of the process or JSON code is enabled by the daemon.

`Unobserved.Unsubmitted` and `Unobserved.Rejected` mean no command ran.
`Unobserved.Unanswered` retains an uncertain creation or pane attempt for
reconciliation. None is treated as Herdr confirming the pane is gone.

## External calls

Each external command bears the checked `Arguable` trait on its own concrete
argument type. The one typed execution path composes that capability with the
one session prefix and decodes through the same concrete command type; there
is no parallel invocation or decoder selection table.
Successful Herdr JSON is decoded only from stdout. A nonzero process result is
decoded only from Herdr's documented stderr error envelope, with no fallback
between the channels. The library's bounded call drains both pipes while retaining at
most the emission's joint output limit. `Subscribe` is routed once into its
dedicated stream, one exchange on the Nexus; it has no parallel one-shot fallback.

Every authored Ethos contract has its own deterministic generated-file check.
The aggregate `generated` check depends on all of those checks; it does not
stand in for any individual comparison.

## External state

The translator maps herdr status to public state as follows: positively
detected readiness is `Idle`; working or blocked is `Busy`; a present pane
without positive readiness is `Open`; absence becomes `Dead` only after a
successful complete snapshot. Failed, malformed, partial, or timed-out listing
is `Refused` or `Uncertain` and never a complete empty snapshot.
