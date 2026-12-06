# ornith-selftrain

🇬🇧 [English](README.md) · 🇮🇹 Italiano

Un modello locale piccolo può **addestrarsi da solo a diventare migliore**, in modo autonomo, su un PC di casa?

Questo progetto prova a portare [Ornith 1.5 35B-A3B](https://huggingface.co/ornith-ai/Ornith-1.5-35B-A3B) (un modello
Mixture-of-Experts con ~3B parametri attivi per token) al livello di **Qwen3.8 27B** (denso), o oltre, su coding,
front-end e ragionamento, mantenendo il suo vantaggio di velocità su hardware modesto.

"Autonomo" qui significa: il ciclo *genera → verifica → riaddestra* gira da solo, mentre una persona decide cosa
lanciare e controlla i risultati. Non indipendente: una persona resta al comando.

## Roadmap

| Fase | Cosa | Stato |
|---|---|---|
| 1 | Benchmark di base: 17 task verificati automaticamente, quasi tutti pubblici | ✅ fatto |
| 2 | Configurazione di inferenza: budget di ragionamento, precisione della KV-cache, sampling ([quaderno di laboratorio](docs/PHASE2.it.md)) | ✅ fatto |
| 3 | Steering e modifica dei pesi contro l'overthinking ([weight-space programming](docs/weight-space-programming.it.md), con Claude Opus 5.5 come "programmatore dei pesi"; diari: [3](docs/PHASE3.it.md), [3b](docs/PHASE3B.it.md)) | ✅ fatto (risultato negativo) |
| 4 | Dati di training auto-generati: soluzioni best-of-N filtrate dai test, mai da un LLM giudice ([strategia](docs/PHASE4.it.md)). Prima un [esperimento piccolo su 20 task](docs/PHASE4S.it.md), soprattutto Rust; poi [gli errori e gli indizi](docs/PHASE4E.it.md) e [la LoRA 2 contro il base](docs/PHASE4F.it.md) | ▶ in corso |
| 5 | Fine-tuning (SFT con rejection sampling, poi DPO su coppie passa/fallisce), rimisurato sul benchmark | pianificata |

Dettagli, obiettivi e criteri di passaggio di ogni fase: [docs/ROADMAP.it.md](docs/ROADMAP.it.md).

La verifica è **solo oggettiva**: test unitari, compilatori, Playwright e axe-core. Nessun LLM fa da giudice, così il
modello non può imparare a compiacere un giudice invece di risolvere il compito.

## Il benchmark (fase 1)

17 task, tutti verificati automaticamente. I task di coding seguono il metodo di
[Aider Polyglot](https://aider.chat/docs/leaderboards/): il modello vede la consegna e i file da modificare (i test
restano nascosti), restituisce i file interi e i test vengono eseguiti; se falliscono, vede l'output dei test e ha
**un** altro tentativo. Riportiamo pass@1 e pass@2 (dopo il secondo tentativo).

| Categoria | Task | Fonte | Verificato con |
|---|---|---|---|
| Python | `forth`, `pov`, `sgf-parsing` | Aider Polyglot (Exercism) | pytest |
| JavaScript | `alphametics`, `zipper` | Aider Polyglot (Exercism) | jest |
| Rust | `decimal`, `doubly-linked-list` | Aider Polyglot (Exercism) | cargo test |
| C | `react`, `wordy` | Exercism, percorso C | Unity + `-Wall -Werror` |
| Front-end | `navbar`, `pricing-grid`, `todo-app`, `signup-form`, `data-table` | originali (questo repo) | Playwright + axe-core (WCAG 2 A/AA) |
| Ragionamento | AIME 2025 I n. 5 e n. 8; ARC-AGI-1 eval `0c786b71` | pubblici | risposta esatta |

Perché questi: i task pubblici si possono confrontare con ciò che altri riportano sugli stessi esercizi, e chiunque
può rieseguirli. Non esiste un benchmark front-end pubblico che sia insieme oggettivo e piccolo, quindi i 5 task
front-end sono originali: HTML/CSS/JS puro con specifiche precise su comportamento, layout responsive, uso da
tastiera e accessibilità.

Ogni task include una soluzione di riferimento. `--check-tasks` dimostra che ogni task è valido: la soluzione di
riferimento passa, lo stub fallisce.

## Risultati

Baseline, 27–28 nov 2026: **Ornith 1.5 35B-A3B** (Q4_K_M, profilo llama.cpp "fast", KV-cache q4_0, temp 0.6,
ragionamento attivo) su RTX 4060 8 GB + Ryzen 5 7600 + 32 GB DDR5, ~28 token/s.
Tabella completa: [`results/Ornith-1.5-35B-A3B-fast/20261127-2109/summary.md`](results/Ornith-1.5-35B-A3B-fast/20261127-2109/summary.md).

| Categoria | Task | Pass@1 | Pass@2 |
|---|---|---|---|
| Ragionamento | 3 | 3 | 3 |
| Front-end | 5 | 2 | 4 |
| JavaScript | 2 | 0 | 2 |
| C | 2 | 0 | 1 |
| Python | 3 | 0 | 1 |
| Rust | 2 | 0 | 0 |
| **Totale** | **17** | **5 (29%)** | **11 (65%)** |

Cosa mostra il baseline:

- **L'overthinking è il fallimento principale.** 11 tentativi su 28 hanno raggiunto il limite di 24k token mentre il
  modello stava ancora ragionando, senza scrivere codice. Sono finiti così tutti i tentativi su `python-sgf-parsing` e
  su entrambi i task Rust. Non sono semplici loop: il modello "esegue" a mano il proprio codice riga per riga, trova un
  errore, riscrive la bozza e non consegna mai (~25% di righe ripetute).
- **Si corregge bene con il feedback dei test**: da pass@1 a pass@2 si passa da 5 a 11. La maggior parte dei fallimenti
  al primo tentativo era piccola (2 test jest falliti su 9 in `alphametics`, 2 su 19 in `zipper`).
- **Il ragionamento è solido** (3/3), e breve quando funziona (2k–8k token).
- **La contaminazione è visibile**: su `c-react` il ragionamento ricorda a memoria l'header originale di Exercism.

Prossimo obiettivo: farlo consegnare prima, prima con un budget di ragionamento (fase 2), poi con lo steering (fase 3).

**La fase 2, conclusa** (tutti i dettagli in [docs/PHASE2.it.md](docs/PHASE2.it.md)): un budget di ragionamento di
12.000 token porta i tentativi tagliati senza codice da 11/29 a 0, il pass@1 da 5 a 9 (riproducibile su 10 run), e rende i
run 1,6 volte più veloci. Il pass@2 passa da 11 a 12, entro il rumore (due run identici differiscono fino a 3 task). La
temperatura 1.0 è nettamente peggio di 0.6; un budget di 18k non aiuta; un budget di 6k dà quasi gli stessi risultati,
ancora ~40% più veloce. Consigliato: KV f16, temp 0.6, budget 12k (o 6k per la velocità).

**Fase 3, chiusa con risultato negativo** ([docs/PHASE3.it.md](docs/PHASE3.it.md)): una direzione "consegna invece
di ricontrollare" trovata nelle attivazioni del modello e aggiunta a runtime con `--control-vector`. È reale e
specifica (un vettore casuale fa molto meno) e porta gli interventi del budget dal 60–68% all'11%, ma il ragionamento
che toglie serviva: il pass@2 del benchmark scende da 12 a 8,5 (scale 0,05 e 0,03, due run ciascuna). A 0,015
l'accuratezza tiene, ma l'accelerazione (~18%) è minore di quella di un budget di 6k. Resta consigliata la
configurazione della fase 2.

Risposte grezze, ragionamenti, output dei test e file finali di ogni tentativo sono in [`results/`](results/).

## Configurazione consigliata (risultato della fase 2)

La configurazione uscita dalla fase 2, pronta all'uso: [`configs/llama-35b-fast.sh`](configs/llama-35b-fast.sh).
Rispetto al solito profilo "fast" Q4_K_M cambia tre cose:

| Flag | Prima | Ora | Perché |
|---|---|---|---|
| KV-cache | `-ctk q4_0 -ctv q4_0` | `-ctk f16 -ctv f16` | Stessa velocità, ~0,2 GB di VRAM in più, risultati più stabili |
| Budget di ragionamento | nessuno | `--reasoning-budget 12000` + messaggio di chiusura | Niente più risposte senza codice; pass@1 da 5 a 9 |
| Temperatura | 0.6 | 0.6 (invariata) | 1.0, il default del GGUF, è nettamente peggio |

Per più velocità nell'uso interattivo, `--reasoning-budget 6000`: risultati quasi uguali, ~40% più veloce.
Il messaggio di chiusura inizia apposta con due a capo, così non si attacca all'ultima parola del ragionamento.
Misure e motivazioni: [docs/PHASE2.it.md](docs/PHASE2.it.md).

Opzionale, dalla fase 3: `STEER=1 configs/llama-35b-fast.sh` aggiunge un control vector "consegna" debole (scala 0,015,
layer 10–25). Il modello si ferma da solo più spesso (il budget interviene nel 35% dei casi invece del 64%), le run
sono ~18% più veloci e il pass@2 resta invariato su 2 run. Dettagli: [docs/PHASE3.it.md](docs/PHASE3.it.md).

## Come eseguirlo

Requisiti: Python 3.10+, Node 18+, Rust (`cargo`), `gcc` + `make` e un qualsiasi endpoint compatibile con OpenAI
(llama.cpp `llama-server`, vLLM, Ollama, ...).

```bash
cd bench && npm install && npx playwright install chromium --only-shell && cd ..
python3 bench/run.py --check-tasks                       # valida il benchmark stesso
python3 bench/run.py --base-url http://127.0.0.1:8002/v1 --model Ornith-1.5-35B-A3B-fast
python3 bench/run.py --tasks python-forth,frontend-navbar  # un sottoinsieme
```

L'harness non invia parametri di sampling: usa i default del server, annotati nel `summary.md` di ogni risultato.
I risultati finiscono in `results/<modello>/<data>/`.

## Limiti (da leggere prima di citare i numeri)

- **Dal 2 dic 2026 `bench/tasks/` contiene anche `bash-prune-snapshots`** (18 task). I numeri delle fasi 1–3 sono sui 17 originali.
- **17 task sono pochi**: un task vale ~6 punti. Serve a seguire i progressi di una configurazione nel tempo, non a
  fare classifiche tra modelli.
- **Contaminazione**: i task pubblici (Exercism, AIME 2025, ARC-AGI) potrebbero essere nei dati di training di qualunque modello.
- Un sottoinsieme di Aider Polyglot non è la classifica completa da 225 esercizi; i numeri non sono direttamente confrontabili.
- Un solo run per task. Il rumore di campionamento è reale: ripetere i run prima di trarre conclusioni da piccole differenze.
- Ogni risposta ha un limite di 24.000 token (ragionamento compreso). Una risposta che arriva al limite senza codice
  conta come tentativo fallito.

## Licenza

Libero da usare, copiare, modificare e condividere per qualsiasi scopo **non commerciale** (uso personale, studio,
ricerca, didattica, organizzazioni non profit). L'uso commerciale non è consentito.

| Cosa | Licenza |
|---|---|
| Codice (`bench/`, `scripts/`, `configs/`) e task front-end originali | [PolyForm Noncommercial 1.0.0](LICENSE) |
| Documentazione e testi (`README*.md`, `THIRD_PARTY*.md`, `docs/`, `results/`) | [CC BY-NC 4.0](LICENSE-DOCS) |
| Task di terzi (Exercism, ARC-AGI, AIME) | le loro licenze, vedi [THIRD_PARTY.it.md](THIRD_PARTY.it.md) |

Due licenze perché ognuna è pensata per il suo tipo di contenuto: PolyForm per il software, Creative Commons per i
testi. Le licenze non commerciali non sono "open source" nel senso dell'OSI. Le copie ottenute prima del 28 nov 2026
(commit `5e1b758`) restano sotto licenza MIT.

I testi legali in `LICENSE` e `LICENSE-DOCS` sono in inglese: sono le versioni ufficiali, le uniche che fanno fede.
