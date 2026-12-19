# Capsule Nexus 1.3.0

## One Nexus, one translator

The Nexus is a Matrix and the answers over it. It matches on the variants of
its contracts and makes no string: the contract's strings (a session, a
thread's name, a directory, a model id, a herdr program) pass through it unworked. Every
effect is an emission sent to its translator, which holds every word herdr is
called by and every word it answers with.

```mermaid
flowchart LR
    w["the world: datom, herdr"] <--> t["the translator"]
    t <-- "signal, emissions" --> n["the Nexus: the Matrix"]
```

The contracts are `crates/contract/ethos/{signal,meta,matrix,emission}.ethos`,
generated together into `crates/contract/src/generated/`. The `Message` they
carry is the message contract's, `message::signal::Message.[ Order.Letter
Question.Letter Verbatim.Letter Paraphrased.Letter Notice.Letter
Result.Letter ]` with `Letter.{ Sender RequestId String }`, and the
`ThreadName` is the Loom's library's, `loom::ThreadName.{ Domain Aspect }`:
both the crates of signal-message-nexus (`865d0e4`: `message` 0.2.0 and `loom`
1.3.0), where the Loom's library is held until the Loom has a repository. The
`Launch` comes from harness-nexus-library 1.1.0 (`66a018e`), the real harness
library.

## The signal comes in nothing wrapped

Between the translator and the Nexus the call is the signal itself:
`capsule::signal::Input` on the public socket and `capsule::meta::Input` on
the meta socket, each answered by its own `Output`. The Capsule has no
envelope of its own and no `Failed.String`. The shared translator library
still asks every Nexus for an `Enveloping` and an `Answered`; the Capsule's
are the identity (`enveloped` drops the caller and returns the input;
`answered` is always `Ok`), implemented in `crates/contract` under `herdr`,
where the generated types are owned. Each socket greets with the digest of
its contract: the public one with
`<signal::Input as Greeting>::GREETING`, the meta one with
`<meta::Input as Greeting>::GREETING`, each composed of its `Input`'s and its
`Output`'s `Contracted` digests. The Nexus never reads a caller.

## The Matrix

One value behind a mutex: the `Configuration` (the `Herdr`, a program and the
milliseconds a call of it may take, and the `Latests` it holds, each `Latest` a `Model`
and its id), and nothing else. Herdr is the master of the
panes: the Nexus holds none. A `List` answers what the translator's `Listing`
holds, as it is; the model of each agent is read back from the name herdr
knows it by (below). A `Close` touches no Matrix.

## Each input, its emissions

| Input | Emissions, in order | Answer | Where it stops |
|---|---|---|---|
| `Start` | `WorkspaceCreate`, `PaneReport`, `AgentStart` | `Started.Pane` | `Unstarted.n`; a refusal at `PaneReport` or `AgentStart`, or an emission left `Unobserved`, first emits `PaneClose` of the pane `WorkspaceCreate` made, whatever that close's outcome, so a refused Start leaves no pane |
| `Prompt` | `AgentPrompt` | `Prompted` | `Unprompted.n` |
| `Press` | `SendKeys` | `Pressed` | `Unpressed.n` |
| `Close` | `PaneClose` | `Closed` | `Unclosed.n` |
| `List` | `AgentList` | `Listed` | `Unlisted.n` |

An emission the lane to the translator cannot complete is answered
`Unobserved`, with what the lane says. The integer is herdr's exit status
and nothing else: herdr that cannot be run, a reply that cannot be read, a
herdr ended by a signal and a herdr that outlasts its milliseconds are
`Unobserved`, not an integer.

`AgentStart` carries the Start's `Model` (with its effort) and its
`Option<Launch>`. The translator names the agent
`<kind>-<model>-<effort>-<pane id>`: the model as the lowercase head of its
datom (`Fable.ExtraHigh` is `fable`), the effort as the harness's own word
(`low`, `medium`, `high`, `xhigh`, `max`, `ultra`), the pane id lowercased
with each character outside `[a-z0-9_-]` made `-`, cut to herdr's 32
characters. The same effort word goes on the harness's command line after
`--model <id>`: `--effort <word>` for Claude, `-c model_reasoning_effort=<word>`
for Codex; the Launch follows: for Claude, `Begin` is `--session-id <id>` and
`Resume` is `--resume <id>`; for Codex, `Resume` is `resume <id>` and `Begin`
writes nothing, as Codex takes no id to begin: `Harness::takes` is the one
place that says so, and a Start it refuses is `Unlaunchable`, before any
emission. The thread's name is given to
herdr written as its datom on one line (`{ Capsule Spiritual.Design }`), as
`--label` of the workspace and `--display-agent` of the pane's metadata.
`AgentPrompt` gives herdr the `Message` written as its canonical datom, the
kind, then the sender, the id and the text, as the prompt of `agent prompt`;
the canonical text expands vertically, so the prompt spans lines:

```datom
Notice.{
  { Loom
    Spiritual.Higher }
  k7Ph
  «The fix is landed.» }
```

## Sockets, bounds, configuration

The shared serving does both sockets. The public socket's transport bounds
are the pair's admission (its deadline and frame capacity), as the meta
socket's are; no meta setting holds them, and no stream is carried, so State
and Change are `Infallible`. Nobody is kept out of the public socket.

The one setting on the meta socket is `Configure`: `Herdr` or `Latest` (a new
`Latest` replaces the old of its model's variant: the others are retained and
the new one is pushed). A `Latest` is looked up by the variant of its model
alone, its effort not read; `Latests`, in the contract beside `Model` and
`Latest`, holds both (`model_id_of_model_variant`,
`with_latest_replacing_model_variant`), written once for every Nexus that
brings it in. The Nexus reads `capsule-configuration.signal` in its place's
state directory once, at start, before it binds, and exits non-zero without
it, and starts with whatever `Latest`s it holds; a Start whose model has none
is answered `Unlaunchable` before any emission, reading nothing from the
environment. A `Configure` writes the changed configuration whole first,
beside the file and then renamed, and only then changes the Matrix,
answering `Configured`. If the file cannot be written nothing changes and the
answer is `Unconfigured`.

## The translator

`CapsuleTranslator` serves the two calls and the emission through the shared
translator serving. Under `herdr` the contract implements `Emittable` for each
emission and for the `Emission` enum: one herdr call each, `<Herdr> --session
<session> <verb…>`, made as a `translator_contract::ProcessCall` and emitted.
The call is bounded by the `Herdr`'s milliseconds: a herdr that outlasts them
is killed and the emission is `Unobserved.Unanswered`. No limit is set on
herdr's output: a return is read to signal's own maximum (translator-contract
0.6.0), and one that outgrows it is `Unobserved.Unanswered`. Herdr's
reply is read into types of the contract's herdr module (`HerdrAgents`, and
the workspace's root pane), turned into the outcome and dropped.

## External state

Herdr 0.9.5. Its listing tells an agent's kind (`agent`), its `name`, its
pane and the thread's name reported with `pane report-metadata
--display-agent`; it tells no model of its own. The model and its effort are
read from the name: `Known`'s model is `Some` when the name is
`<kind>-<model>-<effort>-…` with a known model head and an effort that model
has, `None` for a harness started outside the Capsule. The thread's name is
read by decoding the reported label as a `ThreadName`; a label that does not
decode is `None`. An agent is listed only if its kind is `claude` or `codex`.
