# ARA 1175 — Companheiro de Neurodiversidade

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

**Uma espiral gentil para a energia do dia — planejar, pausar, recuperar.**

Planeje o dia em torno de energia e carga sensorial: cada atividade custa algo, o descanso devolve — a espiral mostra onde o dia estica. Privado e offline.

## O que faz

- Pontua a carga de cada atividade por minutos, custo de energia e estímulo sensorial
- Equilíbrio 0-100 com descanso creditado e avisos de sobrecarga
- Espiral-herói: atividades pesadas ficam mais fora, o descanso traz de volta
- {"activities":[{"name":"Trabalho profundo","kind":"focus","minutes":90,"energy":7,"sensory":3}]} — kind: focus|social|errand|rest|creative; energy/sensory 0-10.

## Demo (offline, dados fictícios, data de referência 2026-12-17)

```console
$ ./bin/ara1175 demo
ARA 1175 — Companheiro de Neurodiversidade (demo, 2026-12-17)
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

## Como rodar

```console
./bin/ara1175 serve          # http://127.0.0.1:11750/
./bin/ara1175 demo           # offline demo
./bin/ara1175 plan exemplo/dia.json
./bin/ara1175 grafico assets/grafico.svg
./bin/ara1175 --version
make check                  # tests + chart diff + demo + example
```

Abra http://127.0.0.1:PORT/ — inglês por padrão, seletor EN/PT/ES com preferência salva. Language: Rust, standard library only, zero dependencies.

## API (só local)

- `GET /api/health` → `{"ok":true,"agente":"ara1175","porta":11750}`
- `GET /api/demo` → demo summary as JSON
- `POST /api/plan` → summary for your JSON input

## Testes

```console
make test
```

Os testes cobrem o núcleo, a página trilíngue (mesmas chaves i18n em EN/PT/ES, seletor, localStorage, inglês padrão) e os três READMEs.

## Privacidade

Tudo roda na sua máquina em 127.0.0.1:PORT. Sem conta, sem nuvem, sem telemetria, sem requisições externas; seus dados não saem do aparelho.

## Limites honestos

Limites honestos: organizador local e privado, baseado só no que você registra. Não diagnostica nada e não substitui profissional de saúde, educação ou apoio; em crise ou risco, procure ajuda qualificada ou emergência local.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE). Changes: [CHANGELOG.md](CHANGELOG.md).
