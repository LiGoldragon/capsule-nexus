# capsule-nexus

The Capsule Nexus 1.3.0: the Nexus that serves the panes of a Herdr session,
and the translator that is the only part to speak to herdr. Drawn again whole
from Notion capsule-nexus 1.0.0, and moved to Notion capsule-nexus 1.5.0;
nothing of 0.12 is kept but the shared serving.

```sh
capsule 'Start.{ main { Capsule Spiritual.Design } Claude Fable.ExtraHigh /home/li/primary None }'
capsule 'Prompt.{ { main 3 } Notice.{ { Loom Spiritual.Higher } k7Ph «The fix is landed.» } }'
capsule 'Press.{ { main 3 } [ Escape ] }'
capsule 'List.main'
capsule 'Close.{ main 3 }'
capsule-meta 'Configure.Herdr.{ /example/bin/herdr 60000 }'
capsule-meta 'Configure.Latest.{ Astra.Medium gpt-6.4-astra }'
```

## The workspace

| Crate | What it holds |
|---|---|
| (dependency) | `message`: `message` 0.2.0, from signal-message-nexus (`865d0e4`), the message contract, whose `Message.[ Order.Letter Question.Letter Verbatim.Letter Paraphrased.Letter Notice.Letter Result.Letter ]`, `Letter.{ Sender RequestId String }`, the contract carries |
| (dependency) | `harness`: harness-nexus-library 1.1.0 (`66a018e`), the real harness library, whose `Launch.[ Begin.SessionId Resume.SessionId ]` the contract carries |
| (dependency) | `loom` 1.3.0: the Loom's library, `ThreadName.{ Domain Aspect }`, held in signal-message-nexus (`865d0e4`) until the Loom has a repository |
| `crates/contract` | `capsule-contract` (lib `capsule`): the public `signal`, the `meta` signal, the `matrix` and the `emission`, each generated whole from its Ethos, and each call itself; under `herdr`, every word herdr is called by and the translator's identity envelope for the signal (nothing wrapped) |
| `crates/wire` | the Nexus's name and sockets, the configuration file's name and its reading and writing |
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
  '{ { /path/to/herdr 60000 } [ { Fable.ExtraHigh claude-fable-5-2 }
      { Opus.High claude-opus-5-5 } { Astra.Medium gpt-6.3-astra } ] }'
capsule-pair '{ main <runtime> <state> }'
```

The first field is the herdr program and the milliseconds a call of it may
take, and the list holds the `Latest`s the Nexus is to know, each a `Model`
and its id, looked up by the model's variant alone (its effort is not read).
The Nexus starts with whatever `Latest`s the file holds; a Start whose model
has none is answered `Unlaunchable` before any emission. A `Configure` on the meta socket writes
the changed configuration to the file, whole, and only then changes the
Nexus; a configuration that cannot be written is answered `Unconfigured` and
changes nothing.

## Proof

`nix build .#checks.x86_64-linux.default --option max-jobs 0 -L` runs the
generation comparisons, fmt, clippy and the docs. The tests are not here:
they live in [capsule-nexus-tests](https://github.com/LiGoldragon/capsule-nexus-tests),
which tests this Nexus at the commit it pins, and holds the live proof
(`proof/live-capsule.sh`), run by hand on a herdr of its own.
