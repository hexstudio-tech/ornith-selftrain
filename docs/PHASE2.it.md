# Fase 2 — Configurazione di inferenza: ogni test, perché, e cosa ha mostrato

🇬🇧 [English](PHASE2.md) · 🇮🇹 Italiano

Stato: **conclusa** (29 nov 2026), 10 run. Configurazione consigliata: [sezione 4](#4-conclusione-della-fase-2-).
Questa pagina è il quaderno di laboratorio completo della fase 2, aggiornato man mano che i run finiscono.

L'idea della fase 2 è semplice. I **test non cambiano mai**: sempre gli stessi 17 task del benchmark della fase 1.
Cambia solo la **configurazione del modello** (i flag del server llama.cpp). Se il punteggio si muove, è merito o
colpa della configurazione.

---

## 1. Il metro di misura: il benchmark da 17 task

Ogni task ha un controllo automatico: test unitari, compilatore, un browser vero o una risposta esatta. Nessuno,
né una persona né un'altra IA, dà un voto.

| Gruppo | Task | Perché è nel benchmark |
|---|---|---|
| Front-end (5) | navbar, pricing-grid, todo-app, signup-form, data-table | È l'uso reale principale di questo modello. Playwright apre la pagina in un Chromium vero e controlla il comportamento (click, tastiera, layout mobile/desktop); axe-core controlla l'accessibilità (WCAG 2 A/AA). |
| Python (3) | forth, pov, sgf-parsing | Esercizi difficili dal benchmark pubblico Aider Polyglot. |
| JavaScript (2) | alphametics, zipper | Stessa fonte. |
| Rust (2) | decimal, doubly-linked-list | Stessa fonte. Il linguaggio più severo: o compila ed è corretto, o niente. |
| C (2) | react, wordy | Percorso C di Exercism, compilato con `-Wall -Werror`. |
| Ragionamento (3) | AIME 2025 I n. 5 e n. 8, ARC-AGI-1 `0c786b71` | Matematica e logica pura, senza codice. La risposta è giusta o sbagliata. |

**Come si svolge un task (metodo Aider).** Il modello riceve la consegna e i file da completare; i test restano
nascosti, come per un programmatore vero. Scrive la soluzione, i test vengono eseguiti. Se falliscono, vede l'errore
e ha **un** altro tentativo. Da qui i due numeri:

- **Pass@1**: risolto al primo colpo, cioè quanto è bravo da solo;
- **Pass@2**: risolto dopo la correzione, cioè quanto sa correggersi, che è quello che succede in un agente come opencode.

**Anche i test sono testati.** `python3 bench/run.py --check-tasks` esegue ogni task sulla soluzione di riferimento
(deve passare) e sullo stub vuoto (deve fallire). 17/17 validi. Senza questo controllo potremmo misurare un test
rotto invece del modello.

Dettagli del benchmark: [README.it.md](../README.it.md#il-benchmark-fase-1).

---

## 2. Le configurazioni provate

Tutti i run: Ornith 1.5 35B-A3B Q4_K_M, profilo "fast" (`-ncmoe 36`, contesto 49.152, flash attention, temp 0.6,
top-p 0.95, top-k 20), RTX 4060 8 GB + Ryzen 5 7600 + 32 GB DDR5, limite di 24.000 token per risposta
(ragionamento compreso). Ogni configurazione della fase 2 gira su un `llama-server` dedicato, avviato e spento da
[`scripts/run_config.sh`](../scripts/run_config.sh), così la configurazione di tutti i giorni non viene mai toccata:

```bash
MSG=$'\n\nTime is up. Stop thinking and write the final answer now.'
scripts/run_config.sh budget12k        --reasoning-budget 12000 --reasoning-budget-message "$MSG"
scripts/run_config.sh budget12k-kvf16  --reasoning-budget 12000 --reasoning-budget-message "$MSG" -ctk f16 -ctv f16
```

Lo script mette prima i flag di base e per ultimi quelli dell'esperimento; llama.cpp tiene l'ultimo valore, quindi
`-ctk q4_0 … -ctk f16` nella riga di comando significa f16.

### 2.0 Baseline: Ornith esattamente come lo si usa ogni giorno (fase 1)

KV-cache q4_0, nessun limite al ragionamento. **Perché:** è il punto di partenza; ogni miglioramento si misura
rispetto a questo.

**Cosa ha mostrato:** 5/17 pass@1, 11/17 pass@2, e il difetto principale: **in 11 tentativi su 29 il modello non ha
scritto nessun codice**. Continuava a ricontrollare il proprio codice riga per riga fino al limite di 24.000 token
(overthinking).

### 2.0b Test preliminare (pochi minuti)

Un run minuscolo con `--reasoning-budget 300`. **Perché:** prima di spendere ore, verificare che il budget di
ragionamento funzioni davvero su questo modello e che il modello scriva una risposta dopo essere stato interrotto.

**Cosa ha mostrato:** funziona, con un bug: il messaggio di chiusura si attaccava a metà parola ("Since 1Time is up").
Risolto facendo iniziare il messaggio con due a capo (il `$'\n\n…'` qui sopra). Verificato anche che la KV in f16
entra in memoria (5,5–5,7 GB di VRAM).

### 2.1 Budget di ragionamento 12k: 2 run

`--reasoning-budget 12000` più un messaggio di chiusura. Dopo 12.000 token di ragionamento il server chiude il
pensiero e dice al modello "Il tempo è scaduto, scrivi la risposta". **Perché:** colpisce direttamente il difetto
principale. Se il modello è costretto a consegnare, ogni tentativo ha almeno una possibilità di passare. 12.000
lascia circa 12.000 token per il codice.

### 2.2 Budget 12k + KV-cache f16: 2 run

Come 2.1, più `-ctk f16 -ctv f16`: la memoria del contesto a precisione piena invece che compressa a 4 bit.
**Perché:** Ornith usa l'attenzione completa solo in 1 strato su 4, con 2 teste KV, quindi la sua cache è minuscola
(~20 KB per token, ~1 GB a 48k in f16). q4_0 fa risparmiare poca memoria e può peggiorare proprio gli strati che
rileggono il contesto (la consegna, l'output dei test al secondo tentativo). La domanda: la precisione piena è
gratis, e aiuta?

### Perché ogni configurazione gira due volte

Il modello non risponde mai due volte allo stesso modo: lo stesso task può passare una volta e fallire quella dopo.
Un task vale ~6 punti. Una differenza conta come reale **solo se è più grande della differenza tra due run della
stessa configurazione**. Senza la ripetizione scambieremmo la fortuna per un progresso, e infatti i due run identici
a 12k hanno dato 13 e 10.

---

## 3. Risultati finora

| Configurazione | Run | Pass@1 | Pass@2 | Tentativi tagliati a 24k | Durata del run | Velocità |
|---|---|---|---|---|---|---|
| Baseline | 1 | 5/17 (29%) | 11/17 (65%) | 11 / 29 | 3,9 h | 31,6 tok/s |
| Budget 12k | 1 | 9/17 (53%) | 13/17 (76%) | 0 / 25 | 2,4 h | 34,8 tok/s |
| Budget 12k | 2 | 8/17 (47%) | 10/17 (59%) | 0 / 26 | 2,2 h | 34,6 tok/s |
| Budget 12k + KV f16 | 1 | 9/17 (53%) | 12/17 (71%) | 1 / 25 | 2,4 h | 34,7 tok/s |
| Budget 12k + KV f16 | 2 | 9/17 (53%) | 12/17 (71%) | 0 / 25 | 2,2 h | 35,2 tok/s |

Per task (`1` = pass@1, `2` = pass@2, `✗` = fallito):

| Task | Baseline | 12k n.1 | 12k n.2 | 12k+f16 n.1 | 12k+f16 n.2 |
|---|---|---|---|---|---|
| c-react | 2 | 1 | ✗ | ✗ | 1 |
| c-wordy | ✗ | 1 | 1 | 1 | 1 |
| frontend-data-table | ✗ | 1 | 1 | 1 | 2 |
| frontend-navbar | 1 | 1 | 2 | 1 | 1 |
| frontend-pricing-grid | 1 | 2 | 1 | 1 | 1 |
| frontend-signup-form | 2 | 2 | 1 | 2 | 1 |
| frontend-todo-app | 2 | 1 | 2 | 1 | 2 |
| javascript-alphametics | 2 | 2 | ✗ | ✗ | 2 |
| javascript-zipper | 2 | 1 | 1 | 1 | 1 |
| python-forth | ✗ | ✗ | ✗ | ✗ | ✗ |
| python-pov | 2 | ✗ | ✗ | 2 | ✗ |
| python-sgf-parsing | ✗ | 2 | ✗ | 2 | ✗ |
| reasoning-aime2025-i-05 | 1 | 1 | 1 | 1 | 1 |
| reasoning-aime2025-i-08 | 1 | 1 | 1 | 1 | 1 |
| reasoning-arc-0c786b71 | 1 | 1 | 1 | 1 | 1 |
| rust-decimal | ✗ | ✗ | ✗ | ✗ | ✗ |
| rust-doubly-linked-list | ✗ | ✗ | ✗ | ✗ | ✗ |

Risposte grezze, ragionamenti, output dei test e file finali di ogni tentativo:
[`results/Ornith-fast__budget12k/`](../results/Ornith-fast__budget12k/) e
[`results/Ornith-fast__budget12k-kvf16/`](../results/Ornith-fast__budget12k-kvf16/).

### Cosa dicono i numeri (2.1 e 2.2, quattro run)

1. **Il budget elimina il difetto principale.** I tentativi tagliati al limite senza codice passano da 11 su 29 a 0
   in ogni run. L'unico taglio nel run f16 è un caso diverso: su `rust-doubly-linked-list` il modello aveva già
   chiuso il ragionamento e stava scrivendo un file lungo quando ha superato i 24.000 token totali.
2. **Il pass@1 migliora chiaramente**: 9, 8, 9, 9 contro 5, in tutti e quattro i run. È più del rumore.
3. **Il pass@2 non è un guadagno dimostrato**: 13, 10, 12, 12 contro 11 (media 11,75). Due run identici differiscono
   fino a 3 task, quindi si può dire solo "pari o leggermente meglio".
4. **Punti forti e deboli stabili.** Ragionamento 3/3 e front-end 5/5 in tutti e quattro i run con budget (front-end 4/5 nel baseline).
   Rust 0/2 e `python-forth` falliscono sempre, ora **con codice sbagliato**, non senza codice: è una capacità che
   manca, e un budget non la può aggiungere (fasi 4–5).
5. **Velocità.** Il budget non rallenta la generazione; i run interi finiscono ~40% prima (da 13,6 a ~8,2 minuti
   per task) perché non si sprecano più risposte da 24.000 token. La KV f16 non costa velocità (~35 tok/s, come
   q4_0) e usa ~0,2 GB di VRAM in più. I token/s sono più alti del baseline soprattutto perché le risposte sono più
   corte (la generazione rallenta man mano che il contesto cresce).
6. **Il budget scatta quasi sempre.** In 15–17 tentativi su ~25 per run il ragionamento è arrivato a 12.000 token ed
   è stato chiuso dal messaggio. I tentativi chiusi forzatamente passano meno spesso (21 su 63, 33%) di quelli chiusi
   spontaneamente (26 su 38, 68%), ma il dato è confuso: i task difficili sono proprio quelli che arrivano al budget.
   Per questo conta il test 2.4 (altri budget).
7. **KV f16 contro q4_0: nessuna differenza misurabile di qualità.** Pass@1 9, 9 (f16) contro 9, 8 (q4_0); pass@2
   12, 12 contro 13, 10. f16 sembra un po' più stabile, ma due run non bastano a dimostrarlo. Non costa velocità e
   usa ~0,2 GB di VRAM in più, quindi la teniamo: **budget 12k + KV f16 è la nuova configurazione di riferimento**
   per 2.3 e 2.4.

---

## 3b. Esperimenti 2.3 e 2.4 (28–29 nov 2026, sei run)

Tutti sulla nuova configurazione di riferimento, **KV f16**, due run ciascuno:

```bash
F="-ctk f16 -ctv f16"
scripts/run_config.sh budget6k-kvf16        --reasoning-budget 6000  --reasoning-budget-message "$MSG" $F
scripts/run_config.sh budget18k-kvf16       --reasoning-budget 18000 --reasoning-budget-message "$MSG" $F
scripts/run_config.sh budget12k-kvf16-temp1 --reasoning-budget 12000 --reasoning-budget-message "$MSG" $F --temp 1.0
```

### Tutte le configurazioni a confronto (due run ciascuna, KV f16 se non indicato)

| Configurazione | Pass@1 | Pass@2 | Tagliati a 24k | Minuti per task | Durata del run | Velocità |
|---|---|---|---|---|---|---|
| Baseline (q4_0, nessun budget, 1 run) | 5 | 11 | 11 / 29 | 13,6 | 3,9 h | 31,6 tok/s |
| Budget 12k, KV q4_0 | 9 · 8 | 13 · 10 | 0 · 0 | 8,6 · 7,9 | 2,4 · 2,2 h | 34,7 tok/s |
| **Budget 12k** | **9 · 9** | **12 · 12** | 1 · 0 | 8,5 · 7,9 | 2,4 · 2,2 h | 35,0 tok/s |
| Budget 6k | 9 · 9 | 11 · 12 | 0 · 0 | 5,1 · 4,7 | 1,4 · 1,3 h | 35,2 tok/s |
| Budget 18k | 6 · 8 | 12 · 12 | 1 · 0 | 10,7 · 10,1 | 3,0 · 2,9 h | 35,3 tok/s |
| Budget 12k, temp 1.0 | 6 · 5 | 10 · 9 | 0 · 0 | 8,3 · 8,9 | 2,4 · 2,5 h | 35,3 tok/s |

Per task (`1` = pass@1, `2` = pass@2, `✗` = fallito):

| Task | 6k n.1 | 6k n.2 | 18k n.1 | 18k n.2 | 12k temp 1.0 n.1 | 12k temp 1.0 n.2 |
|---|---|---|---|---|---|---|
| c-react | ✗ | 1 | 2 | ✗ | ✗ | ✗ |
| c-wordy | 1 | 1 | 2 | 2 | 1 | 2 |
| frontend-data-table | 2 | 1 | 2 | ✗ | ✗ | 2 |
| frontend-navbar | 1 | ✗ | 1 | 1 | 1 | ✗ |
| frontend-pricing-grid | 1 | 1 | 1 | 1 | 1 | 1 |
| frontend-signup-form | 2 | 2 | 2 | 1 | 2 | 1 |
| frontend-todo-app | 1 | 1 | 1 | 2 | 2 | 2 |
| javascript-alphametics | 1 | ✗ | ✗ | 1 | 2 | ✗ |
| javascript-zipper | 1 | 1 | 1 | 1 | 2 | 2 |
| python-forth | ✗ | ✗ | 2 | 2 | ✗ | ✗ |
| python-pov | ✗ | 2 | 2 | ✗ | ✗ | ✗ |
| python-sgf-parsing | ✗ | 2 | ✗ | 2 | ✗ | ✗ |
| reasoning-aime2025-i-05 | 1 | 1 | 1 | 1 | 1 | 1 |
| reasoning-aime2025-i-08 | 1 | 1 | 1 | 1 | 1 | 1 |
| reasoning-arc-0c786b71 | 1 | 1 | ✗ | 1 | 1 | 1 |
| rust-decimal | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ |
| rust-doubly-linked-list | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ |

Dati grezzi: [`results/Ornith-fast__budget6k-kvf16/`](../results/Ornith-fast__budget6k-kvf16/),
[`results/Ornith-fast__budget18k-kvf16/`](../results/Ornith-fast__budget18k-kvf16/),
[`results/Ornith-fast__budget12k-kvf16-temp1/`](../results/Ornith-fast__budget12k-kvf16-temp1/).

### Cosa dicono i numeri

1. **La temperatura 1.0 è peggio: è il risultato più netto della fase 2.** Pass@1 6 e 5 contro 9 e 9 a temp 0.6,
   pass@2 10 e 9 contro 12 e 12. Entrambi i run stanno sotto ogni run a temp 0.6, quindi è oltre il rumore. Il
   default del GGUF (1.0) è la scelta sbagliata per questo benchmark; **teniamo 0.6**.
2. **Un budget più grande (18k) non aiuta.** Stesso pass@2 (12, 12) di 12k, meno successi al primo colpo (6, 8) e run
   ~30% più lenti. Con più spazio il modello torna a ricontrollare a lungo; il task ARC, sempre risolto prima, è
   fallito una volta. Un taglio al limite di 24k (`rust-doubly-linked-list`, mentre scriveva il codice dopo 18k di
   ragionamento).
3. **Un budget più piccolo (6k) non costa quasi niente.** Pass@1 9, 9 come 12k, pass@2 11, 12 contro 12, 12 (entro il
   rumore), e run ~40% più veloci di 12k (~5 minuti per task, 1,4 h per run): **circa 2,8 volte più veloce del
   baseline e con risultati migliori**. A 6k il budget chiude quasi ogni tentativo (38 su 50).
4. **Essere interrotti non è, di per sé, il problema.** A 6k i tentativi chiusi forzatamente passano il 42% delle
   volte (16 su 38), più che a 12k (33%) e a 18k (28%). Al limite falliscono i task difficili; più tempo per pensare
   non li salva.
5. **Stabili ovunque:** ragionamento (3/3 in 10 run su 11) e front-end (5/5 in 6 run con budget su 8 a temp 0.6, 4/5 negli altri due).
   **Mai risolti:** entrambi i task Rust e `python-forth`, in tutti gli 11 run. È una capacità che manca: fasi 4–5.

---

## 4. Conclusione della fase 2 ✅

**Configurazione consigliata** (da aggiungere al profilo "fast"):

```bash
-ctk f16 -ctv f16 --temp 0.6 \
--reasoning-budget 12000 --reasoning-budget-message $'\n\nTime is up. Stop thinking and write the final answer now.'
```

Il profilo "fast" usato ogni giorno ora usa esattamente questa configurazione (29 nov 2026):
[`configs/llama-35b-fast.sh`](../configs/llama-35b-fast.sh).

- **12k** è la scelta per la qualità: risultati migliori e più stabili (pass@1 9 · 9, pass@2 12 · 12).
- **6k** è la scelta per la velocità: stesso pass@1, al massimo un task in meno al pass@2, ~40% più veloce. Per l'uso
  interattivo in opencode, dove l'attesa conta, è un'alternativa molto ragionevole.

Rispetto al baseline: pass@1 da 5 a 9 (+4 task, riproducibile), pass@2 da 11 a 12 (entro il rumore), tentativi senza
codice da 11 su 29 a ~0, run 1,6 volte più veloci (2,8 con 6k), con lo stesso modello, gli stessi pesi e la stessa VRAM.

**Criterio per passare alla fase 3**: tasso di troncamento sotto il 10% (raggiunto: 0–4%) e pass@2 almeno pari al
baseline (raggiunto). **La fase 2 è conclusa.**

**Cosa la fase 2 non ha risolto**, ed è da qui che parte la fase 3: il budget cura il sintomo. Il modello *vuole*
ancora ragionare ben oltre 12.000 token (il budget chiude ~60% dei tentativi), e Rust e `python-forth` falliscono in
ogni configurazione. La fase 3 ([weight-space programming](weight-space-programming.it.md)) prova a ridurre
l'overthinking *dentro* il modello, e il suo punto di partenza è ora la configurazione qui sopra, non la fase 1.

### Limiti noti

- 2 run per configurazione sono il minimo. Differenze di 1 task (6k contro 12k al pass@2) non significano niente.
- Il baseline è stato eseguito una volta sola: potrebbe essere stato fortunato o sfortunato di ±2 task.
- Il limite di 24.000 token per risposta è rimasto fisso in ogni run, come parte del benchmark. Penalizza un po' il
  budget 18k (restano 6.000 token per il codice).
- Problema estetico nel `summary.md`: la nota del server mostra il messaggio di chiusura su righe separate, perché il
  messaggio inizia apposta con due a capo.
