# ARA 1175 — Compañero de Neurodiversidad

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

**Una espiral amable para la energía del día: planificar, pausar, recuperar.**

Planifica el día en torno a energía y carga sensorial: cada actividad cuesta algo, el descanso devuelve; la espiral muestra dónde se estira el día. Privado y sin conexión.

## Qué hace

- Puntúa la carga de cada actividad por minutos, coste de energía y estímulo sensorial
- Equilibrio 0-100 con descanso acreditado y avisos de sobrecarga
- Espiral protagonista: lo pesado queda fuera, el descanso te trae de vuelta
- {"activities":[{"name":"Trabajo profundo","kind":"focus","minutes":90,"energy":7,"sensory":3}]} — kind: focus|social|errand|rest|creative; energy/sensory 0-10.

## Demo (sin conexión, datos ficticios, fecha de referencia 2026-12-17)

```console
$ ./bin/ara1175 demo
ARA 1175 — Compañero de Neurodiversidad (demo, 2026-12-17)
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

## Cómo ejecutar

```console
./bin/ara1175 serve          # http://127.0.0.1:11750/
./bin/ara1175 demo           # offline demo
./bin/ara1175 plan exemplo/dia.json
./bin/ara1175 grafico assets/grafico.svg
./bin/ara1175 --version
make check                  # tests + chart diff + demo + example
```

Abre http://127.0.0.1:PORT/ — inglés por defecto, selector EN/PT/ES con preferencia guardada. Language: Rust, standard library only, zero dependencies.

## API (solo local)

- `GET /api/health` → `{"ok":true,"agente":"ara1175","porta":11750}`
- `GET /api/demo` → demo summary as JSON
- `POST /api/plan` → summary for your JSON input

## Pruebas

```console
make test
```

Las pruebas cubren el núcleo, la página trilingüe (mismas claves i18n en EN/PT/ES, selector, localStorage, inglés por defecto) y los tres README.

## Privacidad

Todo corre en tu máquina en 127.0.0.1:PORT. Sin cuenta, sin nube, sin telemetría, sin peticiones externas; tus datos no salen del dispositivo.

## Límites honestos

Límites honestos: organizador local y privado, basado solo en lo que registras. No diagnostica nada y no sustituye a un profesional de salud, educación o apoyo; en crisis o riesgo, busca ayuda cualificada o emergencias locales.

## Licencia

MIT © 2026 allyxzs — see [LICENSE](LICENSE). Changes: [CHANGELOG.md](CHANGELOG.md).
