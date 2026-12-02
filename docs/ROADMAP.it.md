# Roadmap: le fasi del progetto

🇬🇧 [English](ROADMAP.md) · 🇮🇹 Italiano

Obiettivo: portare **Ornith 1.5 35B-A3B** (MoE, ~3B parametri attivi per token) al livello di **Qwen3.8 27B** (denso)
su coding, front-end e ragionamento, **senza perdere la velocità** sull'hardware di casa
(RTX 4060 8 GB, Ryzen 5 7600, 32 GB DDR5).

Regole che valgono per tutte le fasi:

1. **Si cambia una cosa alla volta** e la si misura con lo stesso benchmark (`bench/run.py`).
2. **Solo verifiche oggettive**: test, compilatori, Playwright, axe-core, risposte esatte. Nessun LLM fa da giudice,
   così il modello non impara a compiacere un giudice invece di risolvere il compito.
3. **Ogni risultato finisce in `results/`** con risposte, ragionamento e output dei test, anche quando peggiora.
4. **Autonomo, non indipendente**: il ciclo gira da solo, ma una persona decide cosa lanciare e controlla i risultati.

| Fase | Cosa | Costo | Stato |
|---|---|---|---|
| 1 | Benchmark di base (17 task) | — | ✅ fatto |
| 2 | Configurazione di inferenza: budget di ragionamento, KV-cache, sampling | ore | ✅ fatto |
| 3 | Steering e modifica dei pesi (*weight-space programming*) contro l'overthinking | giorni | ✅ fatta (negativa) |
| 4 | Dati auto-generati: best-of-N filtrato dai test | notti di calcolo | ▶ [esperimento piccolo](PHASE4S.it.md) in corso |
| 5 | Fine-tuning: SFT con rejection sampling, poi DPO | GPU a noleggio | pianificata |

---

## Fase 1 — Benchmark di base ✅

17 task con verifica automatica, quasi tutti pubblici. Il metodo è quello di Aider Polyglot: il modello vede la
consegna e i file da modificare (i test restano nascosti); se i test falliscono vede l'output e ha **un** secondo tentativo.

Risultato (27–28 nov 2026, profilo "fast", Q4_K_M, KV q4_0, temp 0.6): **5/17 al primo tentativo, 11/17 dopo il secondo**.

| Categoria | Pass@1 | Pass@2 |
|---|---|---|
| Ragionamento (3) | 3 | 3 |
| Front-end (5) | 2 | 4 |
| JavaScript (2) | 0 | 2 |
| C (2) | 0 | 1 |
| Python (3) | 0 | 1 |
| Rust (2) | 0 | 0 |

**Diagnosi principale: overthinking.** 11 tentativi su 28 hanno esaurito il limite di 24.000 token mentre il modello
stava ancora ragionando, senza scrivere codice. Non sono loop veri e propri: il modello simula a mano il proprio
codice riga per riga, trova un errore, riscrive la bozza e non consegna mai (circa il 25% delle righe sono ripetute).
Quando invece risponde, spesso sbaglia poco e si corregge bene grazie all'output dei test (da 5 a 11 task risolti).

Tutte le fasi successive partono da questa diagnosi.

---

## Fase 2 — Configurazione di inferenza ✅

Quaderno di laboratorio completo, con ogni run, perché è stato fatto e i suoi risultati: [`PHASE2.it.md`](PHASE2.it.md).

**Ha senso farla?** Sì, ed è la prima cosa da fare. Costa poche ore, non tocca il modello, è reversibile con un flag
e colpisce direttamente il difetto principale: 11 tentativi su 28 non hanno prodotto nessuna risposta. Ogni tentativo
che invece arriva a scrivere codice ha una possibilità di passare. In più, i run diventano più corti, quindi possiamo
ripeterli e misurare il rumore, cosa che con un solo run non sappiamo ancora fare.

Esperimenti, uno alla volta, nell'ordine:

| # | Cambiamento | Flag llama.cpp | Perché |
|---|---|---|---|
| 2.1 | Budget di ragionamento + messaggio di chiusura | `--reasoning-budget 12000 --reasoning-budget-message "Time is up. Write the final files now."` | Il pensiero viene chiuso a forza e il modello deve consegnare. Colpisce il difetto principale. |
| 2.2 | KV-cache più precisa | `-ctk f16 -ctv f16` (o `q8_0`) | Ornith ha attenzione piena in 1 layer su 4: la cache occupa solo ~1 GB a 48k token in f16, quindi la q4_0 risparmia poco e degrada proprio i layer che leggono il contesto. |
| 2.3 | Temperatura | `--temp 1.0` contro `0.6` | Il GGUF dichiara 1.0 come default; 0.6 è il valore consigliato per Qwen. Va misurato, non scelto a sensazione. |
| 2.4 | Budget diversi | 6000 / 12000 / 18000 | Trovare il punto in cui il modello consegna senza perdere qualità. |

Metriche per ogni configurazione:

- pass@1 e pass@2 sui 17 task;
- **tasso di troncamento**: tentativi finiti al limite senza codice (oggi 11/28);
- token e secondi medi per task.

**Rumore.** Un task vale circa 6 punti percentuali. Ogni configurazione si esegue **almeno 2 volte**, e un
cambiamento è un miglioramento solo se supera la differenza tra due run della stessa configurazione.

**Cosa non risolve.** Il budget cura il sintomo (non consegna) ma non la causa (il modello non sa quando fermarsi).
Inoltre può peggiorare i task in cui il ragionamento lungo serviva davvero. Per questo la fase 3 esiste.

**Criterio per passare oltre:** tasso di troncamento sotto il 10% e pass@2 almeno uguale al baseline.

---

## Fase 3 — Steering e modifica dei pesi contro l'overthinking

Ispirata a *Sparks of Weight-Space Programming* (MIT CSAIL, novembre 2026), dove un LLM di frontiera ha tolto i
loop di ragionamento a Qwen3.5-0.8B modificando lo 0,016% dei pesi, senza gradienti. L'analisi completa, con i
motivi per cui potrebbe funzionare o no e il ruolo di **Claude Opus 5.5** come "programmatore dei pesi", è in
[`weight-space-programming.it.md`](weight-space-programming.it.md).

In breve, tre gradini dal più reversibile al più invasivo:

1. **Control vector a runtime** (nessun peso modificato). llama.cpp applica già i control vector all'architettura di
   Ornith (`build_cvec` in `src/models/qwen35moe.cpp`) e ha `llama-cvector-generator`. Si calcola la direzione
   "continua a verificare" confrontando le attivazioni dei ragionamenti troncati con quelle dei ragionamenti brevi e
   riusciti, raccolti nella fase 1, e la si sottrae con `--control-vector-scaled <file> -<scala>`.
2. **Ablazione direzionale nei pesi**: se lo steering funziona, si "cuoce" nei pesi la proiezione che rimuove la
   direzione (`W ← W − d·dᵀ·W`) sulle matrici di uscita dei layer scelti, partendo dai pesi BF16 originali, e poi si
   riquantizza in Q4_K_M con la stessa imatrix.
3. **Modifiche più mirate** (singoli esperti o teste), solo se le prime due mostrano un segnale chiaro.

**Criterio per passare oltre** (rivisto: la fase 2 ha già ~0 troncamenti): meno **interventi del budget** (tentativi
in cui il budget di 12k ha dovuto chiudere il ragionamento) rispetto alla fase 2, **senza** calo di pass@2 e senza
regressioni sui task di ragionamento; inoltre un vettore casuale della stessa norma non deve dare lo stesso effetto.

**Stato: chiusa, risultato negativo** (1 dic 2026). Il gradino 1 è stato fatto con una direzione "consegna" aggiunta
con scala positiva (stessa idea, segno opposto). Porta gli interventi del budget dal 60–68% all'11% ma il pass@2 scende
da 12 a 8,5; a 0,015 l'accuratezza tiene ma un budget di 6k è più veloce. Il criterio non è soddisfatto; i gradini 2–3 non si fanno. Diario: [`PHASE3.it.md`](PHASE3.it.md).

**Fase 3b: chiusa, risultato negativo** (2 dic 2026). Il gradino 2 in forma più mirata: togliere dai pesi (LoRA di
rango 1 sui 50 componenti principali) solo la spinta a ricontrollare *dopo* che la soluzione è completa. Taglia di un
terzo le parole di esitazione, ma il modello ricontrolla altrettanto con altre parole: interventi del budget invariati
(57–67%), pass@2 11–12, run un po' più lente. Il dubbio utile e quello inutile hanno quasi la stessa direzione (coseno
0,84–0,93). Diario: [`PHASE3B.it.md`](PHASE3B.it.md).

---

## Fase 4 — Dati auto-generati

Il modello genera **N soluzioni** (per esempio 4) per molti task con test, di notte. I test le filtrano.
Si conservano:

- le soluzioni che passano, preferendo quelle con il ragionamento **più corto** (per insegnare a consegnare prima);
- le coppie *passa / fallisce* sullo stesso task, che servono per il DPO.

Servono **almeno 300–500 task** con test che non siano nel benchmark, altrimenti si addestra sul compito d'esame.
Fonti: esercizi Exercism non usati nel benchmark, task generati e verificati, progetti reali dello stack Next.js /
Tailwind v4 / R3F. Piano e stime di GPU (circa 9–12 notti, prima il pilota): [`PHASE4.it.md`](PHASE4.it.md) §8.

Strategia, fonti (scaricate e fissate) e come il modello impara anche oltre i propri successi: [`PHASE4.it.md`](PHASE4.it.md).

---

## Fase 5 — Fine-tuning

1. **SFT con rejection sampling** (QLoRA) sulle soluzioni filtrate della fase 4.
2. **DPO** sulle coppie passa/fallisce.

Il training di un 35B non entra in 8 GB di VRAM. Il piano realistico è questo: generazione dei dati, filtro e
valutazione in locale; training su una GPU a noleggio da 48–80 GB per poche ore; il LoRA viene convertito in GGUF
e caricato in locale con `--lora`. Prima si prova l'intera pipeline **in locale su Ornith 9B**, che entra in 8 GB,
per verificare che il metodo funzioni prima di spendere.

Ogni modello addestrato si rimisura con lo **stesso benchmark** della fase 1, che non entra mai nei dati di training.
