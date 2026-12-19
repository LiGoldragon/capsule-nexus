# Upgrades

## 1.3.1 — translator `ff0629a`

**A revision: nothing on the wire or in the file changes, and a 1.3.0 peer
still greets.** The public socket greets with `1933157206963538476` and the
meta socket with `-1905296531735238087`, as in 1.3.0.

- **translator-client 0.10.0, translator-contract 0.7.0 and translator-serving
  0.15.2 at `ff0629a`**, together, in place of `a889e54` (Direction's oorq), so
  every repository of the repin names one translator commit. translator-serving
  0.15.2 changes a doc and a test only. The translator root stays at
  `6c878ba`, the revision the sub-crates name.

## 1.3.0 — the repin of 82n3: Ethos Zero 52.0.1, Signal 18, Nexus 0.18, Translator sub-crates `a889e54` (root 0.14.0 `6c878ba`)

**Move all peers together; a 1.2.5 peer does not greet.** The public socket
greets with `1933157206963538476` and the meta socket with
`-1905296531735238087` (checked by printing
`<capsule::signal::Input as Greeting>::GREETING` and
`<capsule::meta::Input as Greeting>::GREETING` of this build), in place of
`3201765465725208255` and `-5205579676146819623`, which are refused with the
new digest. The greeting is now the `Input`'s digest composed with the
`Output`'s; the per-file `DIGEST` constants are gone.

**The configuration file is read as it is.** Nothing in the Matrix's shape
moves: `Configuration.{ Herdr Latests }` is the same archive, so a file of
1.2.5 reads and no upgrade is written. The configuration signal file's
digest, `<capsule::matrix::Configuration as Contracted>::CONTRACT_DIGEST`
(`5748657824762717695`), is new at this Ethos Zero (1.2.5 generated none for
the Matrix); the file does not carry it. The repin moves the wire and the
greetings, so every member takes a minor version, and no subversion is cut for
the file.

- **ethos-zero 52.0.1 (E, `ffd49c2`)**, the flake input (now named by
  revision, locked to it) and the generated-contract check that regenerates
  each committed contract. All four generated files are regenerated at E:
  every type bears `Contracted`, each `Input` bears `Greeting`, the
  `Configuration` bears a digest, and the emission's seven request structs
  are named `WorkspaceCreate`, `PaneReport`, `AgentStart`, `AgentPrompt`,
  `SendKeys`, `PaneClose` and `AgentList` (they were `…_Data`); the
  daemon and the translator's emitters follow.
- **signal 18.0.0 (S, `1ba7c85`)**, nexus 0.18.0, nexus-exchange and
  nexus-querying 0.12.0, nexus-serving 0.13.0 (N, `b066d9d`), translator
  sub-crates at `a889e54` (in place of T's `e4daca9`, after Direction's
  wjf4): translator-client 0.10.0, translator-contract 0.7.0,
  translator-serving 0.15.1, whose pair launcher waits on its children
  through `tokio::process`; tokio 1.54.2.
- **The translator root is held at `6c878ba` (0.14.0), the revision the sub-crates name.**
  The nexus crates at N, and the translator sub-crates at T, both name the root
  at `6c878ba`; T takes the one translator in its own workspace by a path patch
  a consumer cannot repeat (cargo refuses a patch to another revision of the
  same repository). A graph with the root at `e4daca9` held two translators and did not
  compile (two `Caller`s). The root's source is the same at `6c878ba`, `e4daca9` and `a889e54`;
  only the manifests, the lock and the version differ.
- **harness-nexus-library 1.1.0 (`66a018e`)**, in place of 1.0.2 (`1baa0d9`),
  and **signal-message-nexus `865d0e4`** (`message` 0.2.0, `loom` 1.3.0), in
  place of message-nexus `78a777c`, which no crate is taken from any more.
- datom-codec `f95ddde` and protos `e1d7e96` stay; the lock holds one of each,
  one signal (18.0.0) and one translator.

## 1.2.5 — message-nexus `78a777c`

**A revision: nothing on the wire or in the file changes, and a 1.2.4 peer
still greets.** The public socket greets with `3201765465725208255` and the
meta socket with `-5205579676146819623`, both exactly as in 1.2.4 (checked by
printing `capsule::signal::DIGEST` and `capsule::meta::DIGEST` of this build).
The configuration file is read as it is.

- **message-nexus `78a777cc4d7981faf47106f9f1096bc22d6ca41f`**, in place of
  `2192306`. The `message` and `loom` crates have the same text at both
  revisions, so the greetings did not move.
- The `Cargo.toml` comment on the harness library now names library 1.0.2,
  the revision actually pinned (it still said 1.0.1).
- **Pins.** message-nexus `78a777c`; harness-nexus-library 1.0.2
  (`1baa0d9`), signal `f8483cd`, nexus `7708f8f`, datom-codec `f95ddde`,
  protos `e1d7e96`, translator `ec49803` (shared) and `1c5c8f1` (client,
  serving, contract), as before.

## 1.2.4 — the real message contract and the Loom's library, from message-nexus

**Move all peers together; a 1.2.3 peer does not greet.** The configuration
file is unchanged and is read as it is: nothing in the Matrix moves, so this
is a revision. The public socket greets with `3201765465725208255` and the
meta socket with `-5205579676146819623` (checked by printing
`capsule::signal::DIGEST` and `capsule::meta::DIGEST` of this build), in
place of `-3614506294519479433` and `7445254433655848084`, which are refused
with the new digest.

- **The stand-in crates `crates/message` and `crates/loom` are gone.** The
  contract takes `message` 0.1.0 and `loom` 1.2.0 from message-nexus
  (`github.com/LiGoldragon/message-nexus`, rev
  `2192306ef1e1ab3716307fce382aa509b62f86fa`), Notion message-nexus 0.1.0,
  through the workspace dependencies; its `datom` feature turns on theirs.
- **`Message` is the real one**: `Message.[ Order.Letter Question.Letter
  Verbatim.Letter Paraphrased.Letter Notice.Letter Result.Letter ]`,
  `Letter.{ Sender RequestId String }`, in place of the stand-in's
  `Notice.String` and `Question.String`. A `Prompt` reads
  `Prompt.{ { main 3 } Notice.{ { Loom Spiritual.Higher } k7Ph «The fix is
  landed.» } }`, and the translator writes the Message to the pane as its
  canonical datom, as before; the real Message's canonical text spans five
  lines (the kind, the sender, its aspect, the id, the text), where the
  stand-in's was one. `ThreadName` is unchanged, moved whole.
- **Greetings.** The signal's digest composes `message::signal::DIGEST`,
  which moves with the new `Message` (and composes the Nexus's and the Loom's
  digests); the meta digest composes the signal's and moves with it. The
  generated contract code is unchanged (regenerated with Ethos Zero 41,
  `ab7a180`, byte-identical).
- **Pins.** message-nexus `2192306`; harness-nexus-library 1.0.2
  (`1baa0d9`), signal `f8483cd`, nexus `7708f8f`, datom-codec `f95ddde`,
  protos `e1d7e96`, translator `ec49803` (shared) and `1c5c8f1` (client,
  serving, contract), as before; message-nexus holds the same signal, nexus,
  datom-codec and protos, so the lock keeps one of each.

## 1.2.3 — harness-nexus-library 1.0.2

**A revision: nothing on the wire or in the file changes, and a 1.2.2 peer
still greets.** The public socket greets with `-3614506294519479433` and the
meta socket with `7445254433655848084`, both exactly as in 1.2.2 (checked by
printing `capsule::signal::DIGEST` and `capsule::meta::DIGEST` of this build).
The configuration file is read as it is.

- **harness-nexus-library 1.0.2 (`1baa0d9`)**, in place of 1.0.1 (`276bfa6`).
  Its Ethos is unchanged, so the greetings did not move.

## 1.2.2 — from the tranche 2 audit (A1, Codex finding 13)

**A revision: nothing on the wire or in the file changes, and a 1.2.1 peer
still greets.** The public socket greets with `-3614506294519479433` and the
meta socket with `7445254433655848084`, both exactly as in 1.2.1 (checked by
printing `capsule::signal::DIGEST` and `capsule::meta::DIGEST` of this build).
The configuration file is read as it is.

- **harness-nexus-library 1.0.1 (`276bfa6`)**, the diagram-strict
  `State::after`, in place of 1.0.0 (`27361f3`). Its Ethos is unchanged, so
  the greetings did not move.
- **The effort words are written once, in the contract, ungated** (new
  `crates/contract/src/effort.rs`, plain data: no `herdr`, no `datom`), so the
  Codex Harness Nexus calls them and deletes its copy:
  - `capsule::effort::CODEX_EFFORT_CONFIGURATION_KEY`, `"model_reasoning_effort"`,
    the key Codex reads an effort from, in its `-c` setting and in a thread's
    configuration;
  - `SextupleEffort::word(&self) -> &'static str` and
    `QuintupleEffort::word(&self) -> &'static str`;
  - `SextupleEffort::of_word(&str) -> Option<SextupleEffort>`;
  - `Model::effort(&self) -> SextupleEffort` and
    `Model::effort_word(&self) -> &'static str`.
  The translator's `herdr` module calls the same; its own copies of the words,
  `EVERY_EFFORT`, `Model::effort` and the key are gone. The emitted herdr
  words are the same.

## 1.2.1 — from Notion capsule-nexus 1.6.0

**Move all peers together; a 1.2.0 peer does not greet.** The configuration
file is unchanged and is read as it is: the same values archive to the same
bytes under 1.2.0 and 1.2.1 (checked: the 1.2.0 tool's file for one
configuration is byte-identical to the 1.2.1 tool's, and 1.2.1 reads it), and
the `Configuration` datom is written as before. Nothing converts it.

- **`Latests.⟦Latest⟧` is declared in the signal**, beside `Model` and
  `Latest`, and the Matrix's `Configuration` is `{ Herdr Latests }`
  (`matrix.ethos` imports `signal:[ Herdr Latests ]`), in place of
  `{ Herdr ⟦Latest⟧ }`. In Rust, `Configuration::latest_vector` is
  `Configuration::latests`, a `Latests(pub Vec<Latest>)`.
- **The two lookups are written once, on `Latests`**, in the contract:
  `model_id_of_model_variant(&self, &Model) -> Option<&ModelId>` (a Model's
  id by its variant, its effort not read) and
  `with_latest_replacing_model_variant(&self, Latest) -> Latests` (the Latest
  of that variant replaced, the others retained, the new one pushed).
  `Configuration::model_id` and `Configuration::with_latest` are gone; the
  daemon calls these. The Codex Harness Nexus calls them too, on the
  `Latests` its own Configuration holds.
- **Greetings.** The signal's digest moves with the new type, and the meta
  digest with it. The public socket greets with `-3614506294519479433` and the
  meta socket with `7445254433655848084`. The 1.2.0 greetings
  (`3492370245616432822`, `4982095968807819833`) are refused with the new
  digest.

## 1.2.0 — from Notion capsule-nexus 1.5.0

**Move all peers together; a 1.1 peer does not greet, and a 1.1 configuration
file is not read.** The signal's contract and the Matrix change, and every
member is 1.2.0. No 1.1 store is deployed (the 1.1 line ran only in live
proofs), so nothing converts the old file: write a new one with
`capsule-configuration`.

- **`Latest` is `{ Model ModelId }`**, in place of eight variants paired with
  the eight of `Model`. The models are listed once, in `Model`.
  `EVERY_MODEL`, `Model::is_latest`, `Latest::model_id`'s eight arms and the
  completeness check are gone, with `CompleteConfiguration` and the wire's
  `Incomplete`: the Nexus holds the `Configuration` itself. A Latest is looked
  up by the model's variant alone, its effort not read; `Configure.Latest`
  replaces the Latest of that variant (the others retained, the new one
  pushed). Example: `Configure.Latest.{ Astra.Medium gpt-6.4-astra }`.
- **`Unlaunchable` for a model with no Latest.** The Nexus starts from the
  file with its Herdr and whatever Latests it holds (no file, no start); a
  Start whose model has no Latest is answered `Unlaunchable` before any
  emission.
- **One place for Codex's `Begin` (N5).** `Harness::takes` says that Codex
  takes no id to begin; the Nexus's Start refuses through it, and the
  translator's `launch_words` yields no words for a launch the harness does
  not take, so an AgentStart that carries one answers
  `Rejected(Unadmitted)`. The daemon's unused harness dependency is removed.
- **translator-contract 0.6.0, translator-serving 0.14.0 (translator
  `1c5c8f1`).** herdr's `ProcessCall` carries a `Timeout` and no
  Bounds or OutputLimit sentinel: a return is read to signal's own maximum,
  and one that outgrows it is `Unanswered`. shared-translator stays at
  `ec49803`.
- **`memberChecks` says directly (N6):** each member's check is the base's
  lint build under every feature it has.
- **Greetings.** The public socket greets with `3492370245616432822` and the
  meta socket with `4982095968807819833`. The 1.1.1 greetings
  (`4665067373384797199`, `-5079629120090245485`) are refused with the new
  digest.

## 1.1.2 — the tests live in capsule-nexus-tests

**Nothing changes on the wire or in a running Nexus; every member is 1.1.2.**
Audit 8: a repository's tests live in a test repository of their own, apart
from the code they test, each scenario in its own sandbox.

- **The tests are gone from here.** The contract's `herdr` tests, the
  translator's `configuration` and `translating` tests, the daemon's
  `bootstrap_order` test, the unit tests of the contract, the wire and the
  daemon, the shell checks `paired-relaunch` and `place-preparation`, and the
  live proof `proof/live-capsule.sh` are in
  [capsule-nexus-tests](https://github.com/LiGoldragon/capsule-nexus-tests),
  which runs them through the crates' public surface against 192feab, the
  last commit whose behaviour changed. The dev-dependencies and the test
  targets that served them are removed, and `nexus-querying`, which only they
  used, with them.
- **What stays.** `checks/generated-contract.sh` and the generation
  comparisons (they prove the generated files, not behaviour), fmt, the docs,
  and each member's clippy build under every feature it has.

## 1.1.1 — the signal comes in nothing wrapped

**Move all peers together; a 1.1.0 peer does not greet.** The Matrix format
and the contracts' Ethos are unchanged; every member is 1.1.1 (audit 2).

- **The Capsule's own envelope is gone.** `Call.{ Caller PublicInput }`
  answered `Answered.<output> | Failed.String` no longer stands between the
  translator and the Nexus: the call is `capsule::signal::Input` on the public
  socket and `capsule::meta::Input` on the meta socket, answered by their own
  `Output`. The wire crate's four Ethos files, their four generated modules and
  `exchange.rs` are removed. The translator's `Enveloping` (the caller dropped)
  and `Answered` (always `Ok`) are the identity, in `crates/contract` under
  `herdr`, as Communication Nexus does it.
- **Greetings.** The public socket greets with `4665067373384797199` and the
  meta socket with `-5079629120090245485`: the digests of the signal itself.
  The 1.1.0 greetings (`-4786689020765508702`, `-5702562799808329670`), and
  every earlier one, are refused with the new digest.
- **What remains.** The shared libraries' `Enveloping`, `Answered` and
  `Caller` stay as they are (translator-contract, translator-serving and
  nexus-serving are at their pins): listener, belief-nexus, orchestrate and
  capsule 0.12.8 read the Caller for ownership, so removing them there waits on
  design.

## 1.1.0 — from Notion capsule-nexus 1.4.0

**Move all peers together; a 1.0.x peer does not greet, and a 1.0
configuration file is not read.** The contracts change (Ethos Zero 41,
`ab7a180`, as before) and every member is 1.1.0.

- **A Codex Start with `Begin` is refused `Unlaunchable`**, a new bare output,
  before any emission: Codex takes no id to begin a session (audit 4).
  `Unstarted` keeps only herdr's exit status.
- **Words and values** (audit 9, as Notion 1.4.0 rules): a word of a
  program's own interface (a herdr verb, a harness flag, herdr's 32-character
  name limit, the metadata source) is the translator's, written once in the
  function for that call; the herdr program, its time limit, the session and
  each model's id are data. The example time limit is 60000, under the
  70-second lane deadline.

- **A thread's name is the Loom's `ThreadName`**, `{ Domain Aspect.Faculty }`
  (the stand-in `crates/loom`), in `Start`, `WorkspaceCreate`, `PaneReport`
  and `Known`, in place of `Label`. herdr is given its datom on one line as
  the workspace's `--label` and the pane's `--display-agent`; at `List` the
  label is decoded back, and one that does not decode is `None`.
- **A model carries its effort**, in the range that model has:
  `Fable.ExtraHigh`, `Astra.Ultra` (Astra, Sol and Terra have `Ultra`; the
  others stop at `Max`). `Latest` is one variant per model
  (`Astra.gpt-6.4-astra`), so `ModelIds` and its three eight-arm matches are
  gone. The agent is named `<kind>-<model>-<effort>-<pane id>`
  (`claude-fable-xhigh-w1-p1`), and the effort word is also on the harness's
  command line after `--model <id>`: `--effort <word>` for Claude,
  `-c model_reasoning_effort=<word>` for Codex (words: `low`, `medium`,
  `high`, `xhigh`, `max`, `ultra`). At `List` the model and its effort are
  read back from the name.
- **Herdr is `{ Program Milliseconds }`.** Each herdr call is a
  `translator_contract::ProcessCall` bounded by the Milliseconds; one that
  outlasts them is killed and answers `Unobserved.Unanswered` (audit 3). The
  call's output is not bounded, as no setting gives a limit.
- **Meta gains `Unconfigured`** (audit 7). A `Configure` writes the file
  whole first and only then changes the Matrix, answering `Configured`; if
  the file cannot be written nothing changes and it answers `Unconfigured`.
  `Configure.Latest` replaces the Latest of its model: the others are retained
  and the new one pushed.
- **Docs and scripts** (audit 11 and 12): the stale error-number sentence is
  gone from DESIGN.md; README.md holds a configuration with every model's
  Latest; the package is `capsule-nexus`; the live proof and the paired
  relaunch check write the eight model ids once each.
- **Greetings.** The public socket greets with `-4786689020765508702` and the
  meta socket with `-5702562799808329670`. The 1.0.1 and 1.0.2 greetings
  (`-51456225404318977`, `2503255465091722664`), the 1.0.0 ones and the
  0.12.8 ones are refused with the new digest.
- **The 1.0 configuration file is not read by 1.1.** No deployed 1.0 store
  exists (the 1.0 line ran only in the live proof), so the file is written
  anew with the configuration tool: `capsule-configuration <file> '{ { <herdr>
  <milliseconds> } [ Fable.<id> … Terra.<id> ] }'`.

## 1.0.2 — an emission with no outcome is answered Unobserved

Audit finding 1 and 10. The contract and the greetings are unchanged; the
translator and the Nexus move together only for the translator library.

- **`emit` returns `Result<Outcome, Unobserved>`**, on translator-contract
  0.5.0 and translator-serving 0.13.0 (translator `d59fb48`). A herdr that
  cannot be run reaches the Nexus as `Unobserved.Rejected.Unadmitted`, and an
  unreadable reply or a herdr ended by a signal as `Unobserved.Unanswered`.
  The panic that ended the translator's connection thread (`carried`) is gone.
- **Leftover dependencies removed:** the unused `translator` workspace entry,
  and `tokio` and `mio` in `crates/wire`. `shared-translator` stays at
  `ec49803`, the root crate the nexus crates pin, so the graph holds one.

## 1.0.1 — the Matrix keeps only the Configuration; a refused Start closes its pane

From Notion capsule-nexus 1.2.0.

**Move all peers together; a 1.0.0 peer does not greet.** The contract
changes (Ethos Zero 41, `ab7a180`, as before) and every member is 1.0.1.

- **The Matrix keeps only the Configuration.** `Panes` is gone from the
  Nexus. `List` answers what the translator's `Listing` holds, as it is;
  `Close` touches no Matrix. Herdr is the master of the panes.
- **A refused Start closes its pane.** When `PaneReport` or `AgentStart` is
  refused, the Nexus emits `PaneClose` of the pane `WorkspaceCreate` made,
  whatever that close's outcome, then answers `Unstarted.<the refusal's
  status>`; when an emission after the workspace was made is `Unobserved` it
  closes the pane first, then answers `Unobserved`. Nothing is pressed to get
  past a dialog any more.
- **The model is in the agent's name.** herdr knows the agent by
  `<kind>-<model>-<pane id>` (`claude-haiku-w1-p1`: the model as its
  lowercase word, the pane id lowercased with each character outside
  `[a-z0-9_-]` made `-`, cut to 32). At `List` the translator reads the model
  back: `Known`'s model is `Some` for a name of that shape with a known model
  word, `None` for a harness started outside the Capsule.
- **Launch.** `Start` takes a last field, `Option<Launch>`
  (`Begin.<id>` or `Resume.<id>`, from harness-nexus-library 1.0.0), and
  `AgentStart` carries the `Model` and the `Launch`. After `--model <id>`,
  Claude gets `--session-id <id>` or `--resume <id>`; Codex gets `resume <id>`
  as its last words; a Codex `Begin` is refused `Unlaunchable` (Codex takes no id
  to begin).
  Write `None` for no launch: `Start.{ main «{ Design Capsule }» Claude Fable
  /home/li/primary None }`.
- **Greetings.** The public socket greets with `-51456225404318977` and the
  meta socket with `2503255465091722664`. The 1.0.0 greetings
  (`3670452718644902924`, `3604744331957054185`) and the 0.12.8 ones are
  refused with the new digest.
- **The live proof** configures the Latest of the model it starts, and no
  longer takes dialog keys.

## 1.0.0 — a new contract, from Notion capsule-nexus 1.0.0

**Move all peers together; nothing of 0.12 greets.** The Capsule Nexus is
drawn again whole from Notion capsule-nexus 1.0.0 and the translator Notion
0.2.0, and shares no contract with 0.12.8. Its contracts are authored in this
repository (`crates/contract/ethos/`: `signal`, `meta`, `matrix`,
`emission`) and generated with Ethos Zero 41 (`ab7a180`), with `Message` from
the stand-in `crates/message`. Every member is 1.0.0.

- **Public signal.** `Start.{ Session Label Harness Model Directory }`,
  `Prompt.{ Pane Message }`, `Press.{ Pane ⟦Key⟧ }`, `Close.Pane`,
  `List.Session`; each answered once, or `Unobserved`. `Message` is
  `Notice.String` or `Question.String`.
- **Meta signal.** `Configure.Herdr.String` and
  `Configure.Latest.{ Model ModelId }`: the herdr path, and the model id a
  `Model` variant starts with. One `Latest` for each model; a new one
  replaces the old. A value set on meta is written to the configuration file.
- **Greetings.** The public socket greets with `3670452718644902924` and the
  meta socket with `3604744331957054185`. The 0.12.8 greetings
  (`3954104776897008619`, `-4411439462134814759`) are refused with the new
  digest. The pins are Signal 16.0.0 (`f8483cd`), Nexus `7708f8f`, the
  translator root `ec49803` and translator-contract, serving and client
  `2d7f0e5`, as in 0.12.8.
- **The translator holds every word.** The Nexus makes no string and holds
  no serde, JSON or process; the contract's `herdr` feature, which only the
  translator turns on, holds each emission's herdr call and the reading of
  its reply. A call has no time limit: no setting gives one.
- **Starts from a file.** The Nexus does not start without
  `capsule-configuration.signal` in its place's state directory, an archive
  of `capsule::matrix::Configuration`; write it with the new
  `capsule-configuration <file> '<Configuration datom>'`. It reads nothing
  from the environment.
- **Panes are herdr's.** A `List` makes the session's entries what herdr
  lists, each keeping the model the Nexus knew for its pane; a pane herdr no
  longer lists leaves.

**Removed:** `crates/core`, `crates/core-meta`, `crates/emission` and the
dependencies on signal-capsule-nexus and meta-signal-capsule-nexus, with
every setting but the herdr path (call and start timeouts, output limit,
polling, frame capacity, transport timeout, subscriber capacity, text
budget, peers); ownership and owners; the pending-creation and the
reconciliation records and the managed workspace label; `Create`,
`Subscribe`, the meta pane inputs and the streams; the checks of that
behaviour (`delayed-start`, `meta-connection-isolation`) and
`proof/live-herdr.sh`, replaced by `proof/live-capsule.sh`. There is no
Matrix migration: the Matrix was never kept.

## 0.12.8 — generated public and meta greetings

**Move all binary peers together.** Both sockets now greet with the digest
Ethos Zero 41 emits for the call declaration and its imported wire types.
The public call covers the ordinary contract through its payload. The meta
call covers core-meta, which in turn covers the public meta and ordinary
contracts. Both calls include the shared translator namespace.

A 0.12.7 binary peer and a 0.12.8 daemon (or the reverse) do not greet.
Build the daemon, translator, CLIs and any outside binary caller with the
matching contracts. Ordinary is 6.0.0; meta is 4.0.0. The release uses
Signal 16.0.0 (`f8483cd`), Nexus `7708f8f`, translator root `ec49803`
and translator-contract, serving and client together from `2d7f0e5`.
The public greeting is `3954104776897008619`; the meta greeting is
`-4411439462134814759`. Payload and frame layouts do not change; there is
no Matrix migration. The packaged launcher
also adopts the shared serving API: TERM or INT stops the pair cleanly;
an unexpected child exit remains a failure.

## 0.12.7 — restart a stopped pair in the same place

After TERM or KILL, the pair can reopen its stale sockets without anyone
removing them first. This is a fix at startup, not cleanup at shutdown.
Capsule takes translator-serving 0.9.6 and translator-client 0.7.2 from
`86999b77d274d47d26775b1cc7ebfcffa5a3ac73`. The ordinary (5.0.2) and
meta (3.0.1) contracts use the same Nexus revision as serving. Neither
socket greeting changes; there is no Matrix migration.

## 0.12.6 — pane operations on the meta surface

The meta surface, the root of the Nexus, carries the seven pane inputs
beside Configure, on meta contract 3.0.0: Create, Start, Prompt, Press,
Close, List and Subscribe, each with the ordinary contract’s payload and
answered with its outcome. A meta pane input acts on any recorded pane: the
pane’s owner is not compared, and a meta List answers with every owner’s
panes of the session. A meta Create records the pane under the login the
call’s envelope carries; that login owns it on the ordinary surface. A meta
Subscribe opens the session’s stream.

**Readiness is one, for both surfaces.** It waits on the settings the Nexus
needs to carry out a call, eight: HerdrPath, CallTimeout, OutputLimit,
StartTimeout, Polling, FrameCapacity, TransportTimeout and
SubscriberCapacity. Until they are set a meta pane input is answered
`Unobserved.Unsubmitted` and no Herdr call is made, as the ordinary listener
is not yet open; Configure is answered throughout. TextBudget is kept and
answered but bounds nothing until the live-budget decision (xw0p), so it is
not awaited: it joins readiness when that decision makes it live.

**Both greetings changed.** Each socket now greets with the digest of its
call file and the payload contract it carries: the public call file with the
ordinary contract, the meta call file with the core-meta contract. Until
0.12.5 the digest was of the call file alone, so a changed payload contract
greeted as its predecessor. The meta greeting differs from 0.12.5’s, as its
contract does; the ordinary greeting differs too, by the same rule, though
its contract did not change. A 0.12.5 client and this release do not greet
alike on either socket.

The ordinary surface’s rules are unchanged: it acts only on the panes its
caller owns, on contract 5.0.1. Stored records keep their layout. In the core,
`preflight_owned(pane, owner)` is now `preflight(pane, reach)`, and a
`Reach` is one owner’s panes or every pane. In the daemon the meta socket is
served with a `MetaSurface`, made of the Bootstrap and the Dispatcher;
`MetaAnswering` is its, no longer the Bootstrap’s.

To upgrade: all six members move from 0.12.5; the Matrix format is
unchanged. Rebuild the daemon, the translator and the clients together; the
meta contract and both greetings changed. `capsule-meta` takes the pane inputs as it takes
Configure, a datom alone: `capsule-meta 'List.main'`.

**Host boundary:** the login of a meta call is the one its envelope
carries. nexus-serving binds no kernel credential to a meta call, and
nothing is built for it here: every process that reaches the meta socket is
the root of this Nexus. Who reaches it is the host’s to settle; the note in
meta-signal-capsule-nexus 3.0.0 names what the place and the socket’s
permissions do and do not establish. The Capsule deployment hold still in
force is the live text-budget decision (xw0p).

## 0.12.5 — the default gate checks Rust formatting

`checks.fmt` runs `cargo fmt --all --check` with the workspace’s pinned
toolchain. It can run on its own and is part of `checks.default`. All six
members are formatted; the nine generated Rust files are unchanged. This
revision changes no runtime behavior or stored format.

## 0.12.4 — a session subscription needs no owner

A signal peer without a binding can subscribe to a session. Changing or
removing a binding no longer closes session subscriptions. Create, Start,
Prompt, Press, Close and owner-filtered List still need to identify the
owner: text calls use their login and direct signal calls use their peer
binding. The records and contract vocabulary are unchanged.

The runtime place (0700) is the host’s socket boundary. The paired-only
emission proposal was withdrawn: the shared translator stays on serving
0.9.3, with no bootstrap change. The Capsule deployment hold still in
force is the live text-budget decision (xw0p).

## 0.12.3 — shared translator adapter

Rebuild the pair together. The emission carries the shared contract’s typed
program and execution bounds. Capsule supplies Herdr arguments and decodes
the response; the shared process call runs it with null standard input, one
deadline and one combined output limit. The current contracts are ordinary
5.0.1 and meta 2.0.3, on the same Nexus and translator types as the adapter.
The adapter does not change pane ownership, stored records, the handling of
unobserved calls, or the configuration keeper. See 0.12.4 above for the deployment hold still in force.

## 0.12.2 — Ethos Zero 36 and the single-codec serving train

All six members move from 0.12.0. A failed workspace lookup skips adoption without discarding an otherwise observed pane and agent listing. Rebuild the daemon, translator and clients as a pair: the internal call contracts, bootstrap and exchange framing changed. Capsule now uses ordinary contract 5.0.0 and meta contract 2.0.2 on Signal 13. The Operation declaration is a Library of the same types, still matched by hand. The former Memory root is a Matrix. The pane owner, pending creation and change answer keep their record layouts. 0.12.0 has no on-disk store to reopen.

The Nexus now keeps the Herdr path, process limits and configured text budget. It binds execution settings into each emission; the translator no longer keeps a configuration of its own. **Configure.TextBudget is validated, kept in the daemon’s in-memory configuration store (`ConfigurationStore.partial`) and answered, but does not change parsing limits.** Ordinary and meta text are read under bootstrap limits. Do not deploy this revision pending the live-budget decision (xw0p).

An unbound public peer gets `UnboundPeer`, with no pane operation performed. A failed emission lane answers `Unobserved` with its actual reason: unsubmitted, rejected before execution, or submitted but unanswered. It is neither a Herdr refusal nor an observed success. Each Signal connection now carries one exchange.

**Meta admission changed.** The meta socket admits any peer that can open
it; 0.12.0 admitted only the paired translator. The place directory is
created owner-only (0700). The meta socket itself inherits the process
umask, not an explicit owner-only mode: on Prometheus it was 0755 with
umask 0022 and 0777 with umask 000. Do not rely on the socket inode alone
to restrict access. The translator's public socket has the same directory
trust boundary. Its emission lane accepts calls from any peer that can
open it and runs the program named in the call; 0.12.0 accepted emissions
only from its paired Nexus and used the program configured in the translator.
Keep the runtime place private. The earlier paired-only deployment hold
was withdrawn; see 0.12.4 above.

## 0.12.0 — one version for the whole Nexus; the owner in the pane's record; the Emission root; the configuration keeper

Every member moves to 0.12.0, each written in its own manifest: core and
core-meta from 0.6.0 and 0.4.0, the daemon from 0.9.0, emission from 0.6.0,
the translator and the wire from 0.10.0. One Nexus, one version.

**Pins.** signal-capsule-nexus 4.0.0 (c7268c2) and meta-signal-capsule-nexus
2.0.0 (545e754), both named once in the workspace; the translator takes them
from there. build-base moves to 4c0fca6, whose crate sets no longer list
these contracts. Every other pin stays; ethos-zero stays at 2999292 (30.0.1),
which already reads an Emission root.

**The owner is in the pane's record.** `OwnedPane.{ Owner Pane Workspace
Option<Label> State Attempt }`: a created pane records its owner, taken from
its pending creation's principal (`Owning for translator::Principal`), and
the daemon reads ownership from the record. Its side map of principals is
gone; `Core::preflight_owned` takes the owner and answers a pane another owns
`Unknown`, as before. `Owner.[ Login.UserId Peer.PeerId ]` is declared in
signal-capsule-nexus. Memory's refusal is `MatrixRefusal`, where it was
`MemoryRefusal`, and `StoreRefusal`'s field is `matrix_refusal`. The Memory
format changes, a new subversion; Memory lives as long as the process and is
never written, so there is no store to upgrade.

**The Emission root.** `crates/emission/ethos/emission.ethos` is an Emission
root, no longer a Signal-root stand-in: `Emission::Herdr(Herdr)` is the one
emission, `Outcome::ExternalOutcome` what the translator observed and
`Outcome::LaneFailed` the lane's failure, the outcome past the last emission.
`Input::Emit` and `Output::Emitted` are gone, with the emission's
`Contracted` (the emission lane never greets). The translator implements the
generated `Emittable<Runtime> for Herdr`, where `server::execute` was. The
verb `SendKeys` is `Keys` (`Verb::Keys(Keys_Data)`), and the argument library
names `Keys_Data`.

**The configuration keeper.** A meta answer names its keeper,
`Configured.{ Set Keeper Readiness }` and `Invalid.{ Keeper SettingName
Message }`, `Keeper.[ Nexus Translator ]`, where it named an `Owner`; the
Datom text is unchanged.

**To adopt.** A peer on the earlier contracts no longer greets this Nexus: both
contracts' digests change. The emission lane keeps its archive's layout, one
emission and the same two outcomes in the same order, and the daemon and the
translator move together still, as `capsule-pair` runs them. Every Datom text
a CLI reads or prints is as it was.

## 0.10.0 — the shared layer's 0.3.0: the meta socket on the runtime, the launcher ends its pair when told to

The translator and the wire move to 0.10.0, the daemon to 0.9.0 and
emission to 0.6.0, each taking the nexus crates' 0.3.0 types; core and
core-meta stay.

**Pins.** The nexus crates 0.3.0 at a4bc011 and `translator-client` and
`translator-serving` 0.3.0 at 2739d58; build-base registers them
(39322d5). translator 0.5.2 at 29601a3, nexus 0.9.0, signal 11.2.0 and
both contracts stay.

**The meta socket on the runtime.** The daemon serves each meta connection
on its runtime, as it serves a public one: its accepting thread takes the
paired translator's connection (`Bootstrap::accept_meta`, in place of
`serve_next_meta`) and spawns `MetaConnection::serve`, so meta connections
are served side by side within the bootstrap admission's deadline. The meta
contract has no subscription: `MetaAnswering for Bootstrap` answers each
Call once (`Reply::Once`), its stream's state and change uninhabited
(`std::convert::Infallible`). Every answer, its text and its frames are as
they were.

**The launcher ends its pair when told to.** `capsule-pair` ends the daemon
and the translator when it receives SIGTERM or SIGINT, and still when either
ends.

**Memory.** The Capsule keeps its Memory in process and writes no Memory
file; a Nexus that does takes its path from `nexus_exchange::MemoryPlacing`.

**To adopt.** Nothing changes for a caller: the sockets, the CLIs and every
Datom text are the same. A stop of the pair may now signal its launcher
alone.

## 0.9.0 — the shared layer's 0.2.0: every exchange ends, a CLI takes its datom alone, one Nexus bootstrap, a typed lane failure

The translator and the wire move to 0.9.0, the daemon to 0.8.0 and emission
to 0.5.0; core and core-meta stay.

**Pins.** The nexus crates 0.2.0 at fb3441f and `translator-client` and
`translator-serving` 0.2.0 at 0b44de7; build-base registers them
(82015ff).
translator 0.5.2 at 29601a3, nexus 0.9.0, signal 11.2.0 and both contracts
stay.

**Every exchange ends.** The Nexus ends a one-answer exchange Completed
after its answer, as it ends a subscription; the translator writes each
answer back until the end and then `Ended`, or `Failed` with what ended it,
so a refused Subscribe (`SubscribeRefused`) is answered once and ends, and
the CLI exits after printing it. `PublicTranslating::answers` is gone: the
translator no longer tells a Subscribe from any other query.

**A CLI takes its datom alone.** `capsule '<datom>'` and `capsule-meta
'<datom>'`; the place is the one `$XDG_CONFIG_HOME/nexus/capsule.datom`
names (`~/.config/nexus/capsule.datom` when the variable is unset), `{
<place-name> }`, resolved under `$XDG_RUNTIME_DIR/nexus/`. A configuration
missing, unreadable or invalid is refused naming the file,
`Missing.<path>`, `Unreadable.{ <path> <reason> }` or `Invalid.{ <path>
<reason> }`, exit 2, and nothing is sent; a second argument is a usage
refusal, exit 2.

**One Nexus bootstrap.** `CoreBootstrap` and `crates/wire/ethos/transport.ethos`
are gone, with the wire's `transport_types`: the daemon reads
`nexus_serving::NexusBootstrap`, the same four fields in the same archive,
and the pair launcher in `translator-serving` writes it with a fresh
instance identifier, so `PairLaunching` and the translator crate's
`instance` module are gone. `capsule-place … Core` writes a
`NexusBootstrap`.

**The text budget starts at the bootstrap's.** `CapsuleTranslator` is made
from its `TranslatorBootstrap` (`TryFrom`), its text budget the bootstrap's
text limits, which the launcher takes from the flake's pairing values; the
meta socket's `Configure.TextBudget` sets it after, and the translator's
readiness no longer awaits it. `CapsuleTranslator::default()` is gone; a
test makes one `From` a `ValidTextBudget`.

**The translator's settings in a forwarded readout.** A Nexus setting's
`Configured` readiness carries the translator's own settings still awaited,
first, then the Nexus's: `Ready` only when both are. The meta contract has
no subscription, so the translator announces nothing (`announced` is
`None`).

**A failed lane is typed.** `emission.ethos`'s output gains
`LaneFailed.nexus_exchange:LaneFailure`, and `emission_capsule_nexus::Output`
bears `LaneFailing`. The daemon reads an unsubmitted or declined lane as the
translator unavailable and an unanswered one as uncertain; a lane fault never
reads as an outcome the world answered.

**To adopt.** Write each CLI's place into `nexus/capsule.datom` under the
configuration home, and drop the place argument from every call.

## 0.8.0 — the translator is every translator's

The translator and the wire move to 0.8.0; core, core-meta, daemon and
emission stay.

**Pins.** `translator-client` and `translator-serving` 0.1.0, one revision
of the translator repository (fc03795); build-base registers them
(f00b376). translator 0.5.2 at 29601a3, nexus 0.9.0, the nexus crates at
8976179, signal 11.2.0 and both contracts stay.

**What moved.** `TextClient` and its lanes leave the translator crate for
`translator-client`; the translator sockets, the per-connection serving, the
forwarding of a public Call once or followed and of a meta Call within one
deadline, the emission lane, the text budget, reading the bootstrap and the
pair launcher leave it for `translator-serving`. `TranslatorBootstrap`
leaves `transport.ethos` for `translator-serving`'s Ethos: its text limits
are `TextLimits.{ NodeLimit DepthLimit }`, the archive the old
`BudgetValue` field had, so the frame is the same bytes. The wire keeps
`CoreBootstrap` and no longer depends on the meta contract. The translator
crate keeps its own: `CapsuleTranslator` implementing `Translator`,
`PublicTranslating`, `MetaTranslating`, `EmissionAnswering` and
`PairLaunching`, its settings, the herdr runner and decoders, and the five
binaries, each a few lines over the shared crates. Its `text` feature turns
on `translator-serving/text`. Removed from the translator crate's library:
`TextClient`, `ClientError`, `text_budget`, `maximum_text_budget`, the
`placement` re-export, `server::run`, `server::serve_one`, `Endpoint` and
`ServerError`; use the shared crates' `TextClient`, `ValidTextBudget`,
`TranslatorServing`, `Connection` and `TranslatorError`.

**Behaviour.** Unchanged: the sockets, the lanes, the exchange frames, the
bootstrap frames' archives, the launcher's arguments and every Datom text
are as they were. Client-facing failure text names no component: an
exchange error the translator answers with reads `Nexus exchange error`
where it read `Capsule Nexus exchange error`, a CLI's error reads
`translator client error` where it read `herdr translator client error`,
and the launcher ends with `paired process ended`, where it said `paired
Herdr process ended`, and names a missing `NEXUS_EXECUTABLE` where it named
`CORE_EXECUTABLE`. The translator's stderr lines name it by its title,
`Capsule Nexus translator`.

To deploy: rebuild the daemon, the translator and the CLIs together.

## 0.7.0 — the serving is every Nexus's

wire, daemon and the translator move to 0.7.0; core, core-meta and emission
stay.

**Pins.** `nexus-exchange`, `nexus-querying` and `nexus-serving` 0.1.0, one
revision of the nexus repository; build-base registers them. ethos-zero
30.0.1 (`2999292`) generates and checks the contracts; every committed
generation is unchanged by it. nexus 0.9.0, signal 11.2.0, translator 0.5.2
and both contracts stay.

**What moved.** The exchange helpers, `QueryingConnection`, the lane framing,
`DeadlineStream`, the accept retry and `ValidAdmission` leave the wire crate
for `nexus-exchange` and `nexus-querying`; `Lane`, `Kind`, `SocketNames` and
`Admission` with its three integers leave `transport.ethos` for
`nexus-exchange`'s Ethos, and `transport.ethos` keeps the two bootstrap
frames. `OwnedListener`, `SocketPaths`, the meta-then-public bootstrap,
paired-peer admission, the meta exchange loop, `PublicConnection`, the
subscription closing and the emission lane leave the daemon for
`nexus-serving`. The wire keeps the call contracts, the bootstrap frames and
`CapsuleNexus`, whose name gives the four sockets; the daemon keeps its
configuration, its actor and its bodies: `MetaAnswering` for `Bootstrap`,
`PublicServing` for `Dispatcher`, `PeerAdmitting` for `ConfigurationStore`,
`TransportBounded` for `ReadyCoreConfiguration`. `SocketPaths`,
`AcceptedPublic` and `PublicConnection` are the shared types for the Capsule.

**Behaviour.** Unchanged: the sockets, the exchange layer's frames, the lane
header, the bootstrap frames' archives and every Datom text are as they
were. Only diagnostics on stderr change, where a transport or exchange error
displays as `Nexus transport error` or `Nexus exchange error`; an exchange
error the translator answers with still reads `Capsule Nexus exchange error`.

To deploy: rebuild the daemon and the translator together.

## 0.6.0 — each pane moved is published whole; the subscriber capacity resizes

core, daemon, wire and the translator move to 0.6.0; core-meta and emission
stay at 0.4.0.

**Pins.** signal-capsule-nexus 3.0.0 (`c019`), nexus 0.9.0 (`d020`); build-base
registers them. signal 11.2.0, translator 0.5.2 and meta-signal-capsule-nexus
1.0.1 stay.

**The wire.** A Subscribe's stream is `Subscribed.Stream<Panes Known>`: each
`Changed` carries the pane's `Known` whole, its label and attempt with its
state, so a label given at Start reaches every open stream. A pane is published
whenever its Known moved: a state, a label, or an attempt made Uncertain or
settled. A Known whose state is Dead takes the pane out.

**Configure.** A `SubscriberCapacity` Configure resizes every session's
Publisher in the Capsule actor's turn (`nexus::Publishing::resize`); each open
stream follows the new capacity, one further behind than it is handed `Lagged`
with the panes as they stand, then goes on exact.

## 0.5.0 — Subscribe is answered by a stream from a Publisher

core, daemon, wire and the translator move to 0.5.0; core-meta and emission
stay at 0.4.0.

**Pins.** signal-capsule-nexus 2.0.0 (`49b4`), nexus 0.8.0 (`4765`), kameo
0.22.2 and tokio 1.53.1; build-base `79c4` registers them. signal 11.2.0,
translator 0.5.2 and meta-signal-capsule-nexus 1.0.1 stay.

**The wire.** A Subscribe's answers on its exchange are the frames of
`Subscribed.Stream<Panes Changed>`, each `Output::Subscribed(Frame)`:
`Opened` with the panes the Capsule holds in the session that are not Dead,
whoever owns them; each `Changed.{ Pane State }`; and `Lagged` with the panes
anew for a subscriber more than the subscriber capacity behind, which goes on
from them. There is no acknowledgement frame and no `Output::Changed`; a
refused Subscribe is answered once, `SubscribeRefused.Outcome`. Nothing ends an
exchange `Faulted.Lagged` any more.

**Who may subscribe.** Any admitted caller: the subscription is one for the
session, over every pane in it, whoever owns it. Acting on a pane stays its
owner's.

**The daemon.** The Capsule's state is owned by one Kameo actor, `Capsule`, on
a tokio runtime the daemon starts; the public socket is served on that runtime,
each exchange on a task, its attempt on the blocking pool. Each session with a
subscriber has one `nexus::Publisher` in the Core, made at its first Subscribe
and dropped with its last stream; the operation that changes Memory publishes
the change when Memory answers `Succeeded`. The subscriber queues and writer
threads are gone, and with them the per-subscriber change diffing: a
subscription's task is woken by its stream or its closing. The List-timer feed
stays, one per session while its Publisher lives, at the polling interval as
before, and reaches the Publisher through Memory.

**Operation.** `Subscribing` and `Subscribed` leave `ethos/operation.ethos`: a
subscription opens on the Publisher and changes nothing in Memory.

**Configuration.** `SubscriberCapacity` is the capacity a session's Publisher
is made with; a Publisher already made keeps its capacity until it is dropped.

To deploy: read each Subscribe answer as a frame of `Output::Subscribed`, and
redeploy the daemon and translator together.

## 0.4.0 — the Nexus sockets speak signal's exchange layer

All six packages move to 0.4.0. What a user sees is unchanged: the CLI, the
translator's text and emission lanes and every Datom text are as they were.

**Pins.** signal 11.2.0 (`4f5c`), translator 0.5.2 (`2960`),
signal-capsule-nexus 1.0.1 (`d57c`) and meta-signal-capsule-nexus 1.0.1
(`76b4`), each only following signal; build-base `982f` registers them.

**The wire of both Nexus sockets.** A frame was one bare archive, one Call in
and its Output back, one call per connection, a subscription's Outputs following
until the connection closed. A frame is now one archive of the exchange layer:

- the querying side sends `signal::Dispatch<public_call::Input>` on the public
  socket and `signal::Dispatch<meta_call::Input>` on the meta socket: first
  `Greet` with the call contract's digest, then `Open` with an exchange
  identifier and the Call with its Caller, and `Abandon` to give one up;
- the Nexus sends `signal::Delivery<public_call::Output>` or
  `signal::Delivery<meta_call::Output>`: `Greeted` with its receipt, `Answer`
  with the exchange and the Output, and `End` with the exchange and its
  conclusion;
- one connection carries any number of exchanges; a Subscribe answers its
  acknowledgement, the current state and each change on its one exchange; a
  subscriber whose queue overflows has its exchange ended `Faulted.Lagged`
  where its connection used to close;
- a frame the Nexus cannot read, an exchange opened before the greeting and a
  second greeting are each answered by `End` against the connection, which
  then closes.

The Call, its Caller, both payloads, the transport types and the Emission
contract are unchanged. `crate::exchange` holds the call contracts' digests
(`Contracted` for `public_call::Input` and `meta_call::Input`), the querying
connection and the two frame reads.

**Ethos.** The wire crate's declarations move with it, unchanged, from
`ethos/` to `crates/wire/ethos/`, so the crate reads the call contracts'
sources for their digests.

**API.** `serve_public_once` and `serve_meta_once` are gone:
`PublicConnection::new(stream, authority)` and `PublicConnection::serve` serve
a public connection, and `serve_meta_connection` a meta connection.
`Dispatcher::subscribe_bound` takes the connection and the exchange where it
took a stream; `Dispatcher::subscribe` and `Dispatcher::subscribe_as` are gone.

## 0.3.0 — ethos-zero 30.0.0 and signal 11.1.0

All six packages move to 0.3.0. Behaviour is unchanged.

**Pins.** signal-capsule-nexus 1.0.0 (`537f`), meta-signal-capsule-nexus 1.0.0 (`0a9e`), translator 0.5.1 (`2310`) and signal 11.1.0 (`b145`); datom-codec 09a0526 and protos c93b598 stay. The generator is ethos-zero 30.0.0 (`b97d`).

**Generated names.** Every Signal's roots are `Input` and `Output` where they were `Query` and `Response`, here and in both contracts, and each generates `Answering` and `Answerable` beside them. `Outcome::AttemptInProgress` carries `Pane` directly.

**Ethos.** A Signal may no longer import names `Input` and `Output`, so `public-call.ethos` and `meta-call.ethos` import their payloads as `PublicInput`/`PublicOutput` and `MetaInput`/`MetaOutput`, and `Call_Data`'s field is `public_input` or `meta_input` where it was `input`. The payload Libraries name `signal_capsule_nexus:Input`/`Output` and `core_meta_capsule_nexus:Input`/`Output` and import nothing. Variant names, order and payloads are unchanged, so the rkyv archive and the Datom text of every frame are unchanged.

## 0.2.0 — Protos 0.33.0 and the nexus place layout

All six packages move to 0.2.0.

**Pins.** signal-capsule-nexus 0.2.0 (`7c72`), meta-signal-capsule-nexus 0.2.1 (`5b89`), translator 0.3.1 (`1b0e`), signal 10.3.0 (`7afb`), datom-codec 0.33.0 (`eabe`) and protos 0.33.0 (`3c7a`); the generator is ethos-zero 19.2.0 (`5a5d`). The lock holds one source of each. The generated emission and transport projections add derives only. `ReaderBudget` is built with `try_from`.

**Where a place lives.** The translator this body used before, `3a43`, named the place `MetaflowName` and resolved its runtime and state below `metaflow/<name>`; the translator it now selects, `1b0e` (0.3.1, in the line that began with translator 0.2.0), names it `PlaceName` and resolves below `nexus/<name>`. The sandboxed checks and fixtures use the `nexus` layout.

**Automatic place preparation.** The launcher (`capsule-pair`) and the direct daemon (`capsule-nexus-daemon`) both call translator's `prepare_for_start` on the place they are given: the launcher after validating the place and before its directory checks and before it starts either child, the daemon before it opens any socket or state. For a standard place, whose state is `<root>/nexus/<name>`, this

- moves a sole legacy state directory `<root>/metaflow/<name>` to `<root>/nexus/<name>` with a single rename, keeping every byte;
- creates the runtime and state directories that are missing, at mode 0700;
- takes one exclusive lock per place, `<root>/nexus-place-locks/<name>`, so two starts of the same place serialize; the lock file stays;
- refuses to start, and changes nothing, when both `<root>/metaflow/<name>` and `<root>/nexus/<name>` exist. Resolve it by hand: keep one directory, set the other aside, and start again. The refusal names both paths.

If the move succeeds and creating the runtime then fails, the state is already in place; start again after fixing the cause, and nothing is moved twice. A symlink, a directory owned by another user, or one writable by group or others in place of a place directory is refused; mode 0755 directories created by earlier versions are accepted. A place with an explicit state path outside `<root>/nexus/<name>` only has its directories created and is never migrated.

A failed preparation stops the launcher or the daemon before any child is started or socket opened. The exclusion serializes the preparation step of one place, from the existence checks to the end of the directory creations; it is released before the launcher starts its children and the daemon opens its sockets, so it does not serialize whole starts, does not own the place while it runs and does not stop other writers.

**Operators.** Nothing is moved until a build with this change starts a place. A host that still has state under `metaflow/<name>` gets it moved at that start; a host already on `nexus/<name>` is unchanged. The name `main` under the shared `nexus/` directory may belong to another nexus on a host; use a distinct place name.
