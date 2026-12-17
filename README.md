# ARA 1175 — Neurodiversity Companion

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

**A gentle spiral for the day's energy — plan, pause, recover.**

Plan the day around energy and sensory load: each activity costs something, rest gives back — the spiral shows where the day stretches. Private and offline.

## What it does

- Scores each activity's load from minutes, energy cost and sensory input
- Balance 0-100 with rest credited back, plus overload warnings
- Spiral hero: heavier activities sit further out, rest pulls you back in
- {"activities":[{"name":"Deep work","kind":"focus","minutes":90,"energy":7,"sensory":3}]} — kind: focus|social|errand|rest|creative; energy/sensory 0-10.

## Demo (offline, fictional data, reference date 2026-12-17)

```console
$ ./bin/ara1175 demo
ARA 1175 — Neurodiversity Companion (demo, 2026-12-17)
- Deep work block    focus     load  8.10  90 min · E7 S3
- Team meeting       social    load  6.80  60 min · E6 S8
- Supermarket run    errand    load  4.95  45 min · E5 S9
- Drawing            creative  load  2.17  50 min · E3 S2
- Evening walk       rest      load  1.20  30 min · E2 S3
- Quiet rest         rest      load  1.00  60 min · E1 S1
balance 58/100 (stretched) · 335 min total · 90 min rest · sensory peak 9/10 · tips: add_break, lower_sensory
Note: it does not diagnose; it only organizes what you record.
```

![print](assets/print.png)

![chart](assets/grafico.svg)

## Run

```console
./bin/ara1175 serve          # http://127.0.0.1:11750/
./bin/ara1175 demo           # offline demo
./bin/ara1175 plan exemplo/dia.json
./bin/ara1175 grafico assets/grafico.svg
./bin/ara1175 --version
make check                  # tests + chart diff + demo + example
```

Open http://127.0.0.1:PORT/ — English by default, EN/PT/ES selector with saved preference. Language: Rust, standard library only, zero dependencies.

## API (local only)

- `GET /api/health` → `{"ok":true,"agente":"ara1175","porta":11750}`
- `GET /api/demo` → demo summary as JSON
- `POST /api/plan` → summary for your JSON input

## Tests

```console
make test
```

Tests cover the core, the trilingual page (same i18n keys in EN/PT/ES, selector, localStorage, English default) and the three READMEs.

## Privacy

Everything runs on your machine at 127.0.0.1:PORT. No account, no cloud, no telemetry, no external requests; your data never leaves the device.

## Honest limits

Honest limits: a local, private organizer based only on what you write down. It does not diagnose anything and does not replace a health, education or support professional; if you are in crisis or at risk, seek qualified help or local emergency services.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE). Changes: [CHANGELOG.md](CHANGELOG.md).
