# capsule-nexus

The Capsule Nexus 1.0.1: the Nexus that serves the panes of a Herdr session,
and the translator that is the only part to speak to herdr. Drawn again whole
from Notion capsule-nexus 1.0.0, and moved to Notion capsule-nexus 1.2.0;
nothing of 0.12 is kept but the shared serving.

```sh
capsule 'Start.{ main «{ Design Capsule }» Claude Fable /home/li/primary None }'
capsule 'Prompt.{ { main 3 } Notice.«The fix is landed.» }'
capsule 'Press.{ { main 3 } [ Escape ] }'
capsule 'List.main'
capsule 'Close.{ main 3 }'
capsule-meta 'Configure.Latest.{ Astra gpt-6.4-astra }'
```

## The workspace

| Crate | What it holds |
|---|---|
| `crates/message` | `message`: the stand-in for the message contract, `Message.[ Notice.String Question.String ]` |
| `crates/harness` | `harness`: the stand-in for the harness library, `SessionId.String` and `Launch.[ Begin.SessionId Resume.SessionId ]` |
| `crates/contract` | `capsule-contract` (lib `capsule`): the public `signal`, the `meta` signal, the `matrix` and the `emission`, each generated whole from its Ethos; under `herdr`, every word herdr is called by |
| `crates/wire` | the call envelopes, the Nexus's name and sockets, the configuration file's name and its reading and writing |
| `crates/daemon` | the Nexus: the Matrix (the Configuration alone) behind a mutex, answered over the two sockets, every effect an emission |
| `crates/translator` | `CapsuleTranslator` and the bins `capsule`, `capsule-meta`, `capsule-translator`, `capsule-pair`, `capsule-place` and `capsule-configuration` |

The Nexus makes no string and works on none, and holds no serde, no JSON and
no process: it links the contract without `herdr`. The translator links it
with `herdr`, which turns each emission into one herdr process call and
reads herdr's reply into an outcome.

## Starting it

The Nexus does not start without its configuration: an archive of
`capsule::matrix::Configuration` in `capsule-configuration.signal`, in the
place's state directory. Write it with the translator's tool, then start the
pair:

```sh
capsule-configuration "$state/capsule-configuration.signal" \
  '{ /path/to/herdr [ { Haiku claude-haiku-5-5 } ] }'
capsule-pair '{ main <runtime> <state> }'
```

A `Configure` on the meta socket changes the configuration and writes the
file again, whole.

## Proof

`nix build .#checks.x86_64-linux.default --option max-jobs 0 -L` runs the
members' tests, the generation comparisons, fmt, clippy and the docs.
`proof/live-capsule.sh <package-dir> <herdr-path> <directory>` is the live
proof, on a herdr of its own; it starts a real agent and prompts it once.
