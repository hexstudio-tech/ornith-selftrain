# Fase 2 — Configurazione di inferenza: ogni test, perché, e cosa ha mostrato

🇬🇧 [English](PHASE2.md) · 🇮🇹 Italiano

Stato: **in corso** (28 nov 2026). Gli esperimenti 2.1 e 2.2 sono finiti (4 run); 2.3 e 2.4 sono in corso.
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

## 4. Ancora da fare nella fase 2

| # | Test | Perché |
|---|---|---|
| 2.3 | Temperatura 1.0 contro 0.6 (su budget 12k + f16, 2 run) | Il GGUF dichiara 1.0 come default; 0.6 è il valore consigliato per Qwen. Misurare, non indovinare. |
| 2.4 | Budget 6k e 18k (con f16, 2 run ciascuno) | 12k era una prima stima, e scatta nella maggior parte dei tentativi. Trovare il punto in cui il modello ha abbastanza tempo per ragionare ma non abbastanza per perdersi. |

**Criterio per passare alla fase 3** (dalla [roadmap](ROADMAP.it.md)): tasso di troncamento sotto il 10% (raggiunto:
0–4%) e pass@2 almeno pari al baseline (raggiunto in media, entro il rumore). La fase 2 si chiude comunque con 2.3 e
2.4, per scegliere la configurazione migliore da cui partire con la fase 3.

**Risultato atteso della fase 2:** una configurazione del server consigliata per l'uso quotidiano, con i numeri che
la giustificano. La fase 3 proverà poi a correggere l'overthinking *dentro* il modello invece di limitarlo
dall'esterno ([weight-space programming](weight-space-programming.it.md)).

### Limiti noti

- 2 run per configurazione sono il minimo, non molti. Anche la stima del rumore è approssimativa.
- Il baseline è stato eseguito una volta sola: potrebbe essere stato fortunato o sfortunato di ±2 task.
- Problema estetico nel `summary.md`: la nota del server mostra il messaggio di chiusura su righe separate, perché il
  messaggio inizia apposta con due a capo.
