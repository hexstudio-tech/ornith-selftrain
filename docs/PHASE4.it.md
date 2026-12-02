# Fase 4 — Dati auto-generati: la strategia

🇬🇧 [English](PHASE4.md) · 🇮🇹 Italiano

Stato: **in preparazione** (1 dic 2026). Le fonti sono scaricate e fissate a una versione precisa (§2); i task sono
importati (416 per l'addestramento in `bench/phase4/`, 68 per la valutazione in `bench/heldout/`, §7.2) e tutti
superano la validazione (`results/phase4/check-*.log`). Non è ancora stato generato nulla. La fase 5 (fine-tuning) usa questi dati; il come è in §4–§5.

## In breve

Le fasi 3 e 3b hanno cercato l'overthinking *dentro* il modello per spegnerlo. La direzione "continua a ricontrollare"
esiste, ma il dubbio utile e quello inutile la condividono (cosine 0,84–0,93 nella fase 3b): togliendola si tolgono
entrambi. Al modello non manca un componente, manca il senso di **quando** fermarsi, e quello si impara dagli esempi.

Quindi la fase 4 costruisce esempi:

1. **Raccolta:** il modello risolve 416 task con verifica automatica, 2–4 volte ciascuno (§8), di notte; i test dicono
   quali tentativi sono giusti.
2. **Selezione:** si tengono i tentativi giusti, preferendo i corti, e si tagliano i ricontrolli inutili dopo il punto
   in cui la soluzione era già completa (la regola della fase 3b, `scripts/mine_postsolution.py`).
3. **Oltre i propri successi:** sui task che sbaglia gli si dà un aiuto o gli errori dei test, si tiene ciò che poi
   funziona e lo si addestra senza l'aiuto (§4.3).

La fase 5 addestra un LoRA su questi esempi e lo misura sullo **stesso benchmark**, che non entra mai nei dati.

## 1. Regole

- **Mai l'esame.** Nessun task può sovrapporsi a `bench/tasks/` (benchmark) o `bench/overthink/` (dev set).
  L'importatore lo controlla per nome e per hash del contenuto, e altrimenti rifiuta il task.
- **Solo verifica automatica.** Ogni task ha test (codice) o una risposta intera esatta (matematica). Niente è
  valutato a mano o da un altro modello.
- **Non troppo facili.** Difficoltà Exercism ≥ 3, MATH livelli 3–5. Un task che il modello passa sempre o sbaglia
  sempre insegna poco; il pilota (§3) misura il mix.
- **Si conserva tutto.** Come in ogni fase, tutti i tentativi, anche i peggiori, finiscono in `results/`.

## 2. Fonti (scaricate e fissate)

Tutte in `sources/` (~105 MB, **non committate**: file di terzi). `scripts/fetch_sources.sh` ripristina esattamente
gli stessi file dai commit fissati se la cartella va persa; dopo il download verifica ogni commit.

| Fonte | Cartella locale | Versione fissata | Cosa contiene | Utilizzabili per la fase 4 | Licenza |
|---|---|---|---|---|---|
| [exercism/python](https://github.com/exercism/python) | `sources/exercism-python` | `479f11b44b02` | 142 esercizi con test e soluzione di riferimento | 69 con difficoltà ≥ 3 | MIT |
| [exercism/javascript](https://github.com/exercism/javascript) | `sources/exercism-javascript` | `e9f371a689e9` | 140 | 105 | MIT |
| [exercism/rust](https://github.com/exercism/rust) | `sources/exercism-rust` | `3ecbfa8c936c` | 106 | 78 | MIT |
| [exercism/c](https://github.com/exercism/c) | `sources/exercism-c` | `fd2897b35350` | 85 | 67 | MIT |
| [Aider-AI/polyglot-benchmark](https://github.com/Aider-AI/polyglot-benchmark) | `sources/polyglot-benchmark` | `7e0611e77b54` | il sottoinsieme più difficile di Exercism; fonte di benchmark e dev set | solo per controllare le sovrapposizioni | MIT |
| [EleutherAI/hendrycks_math](https://huggingface.co/datasets/EleutherAI/hendrycks_math) (MATH, Hendrycks et al. 2021) | `sources/hendrycks-math` | `21a5633873b6` | 7.500 problemi train + 5.000 test con soluzione svolta | 3.382 problemi train di livello 3–5 con risposta intera | MIT |

I conteggi degli esercizi utilizzabili vengono dal `config.json` di ogni corso (esclusi quelli deprecati), prima di
togliere i ~17 già presenti nel benchmark o nel dev set. `sources/hendrycks-math/math.jsonl` contiene gli stessi dati,
un problema per riga JSON (convertito una volta con pyarrow, così l'import non richiede librerie extra).

**Selezione prevista:** ~300 task di codice (tutti gli esercizi Exercism utilizzabili) + 150–200 problemi MATH train,
bilanciati per materia e livello. Lo split **test** di MATH non si usa mai per l'addestramento.

**Perché non task scritti da noi (per ora):** un errore in un test scritto qui insegnerebbe al modello una risposta
sbagliata, mentre i test di Exercism sono verificati da migliaia di utenti. Task originali per lo stack Next.js /
Tailwind v4 / R3F arrivano dopo, solo quando la pipeline funziona, perché test affidabili per la UI costano molto.

## 3. Raccolta

- **Import:** `python3 scripts/import_exercises.py --phase4 sources` (corsi Exercism completi) e
  `python3 scripts/import_math.py sources/hendrycks-math/math.jsonl` (MATH) → `bench/phase4/` e `bench/heldout/`,
  stesso formato di `bench/tasks/`. Validazione come per il benchmark: la soluzione di riferimento passa, lo
  scheletro vuoto fallisce (`results/phase4/check.sh` → `bench/run.py --tasks-dir bench/<cartella> --check-tasks`).
- **Generazione:** `bench/run.py --tasks-dir bench/phase4 --samples N`: N campioni indipendenti per task
  (cartelle `<task>__s<k>`), ognuno con il secondo tentativo dopo l'output dei test come nel benchmark (i percorsi
  "errore → correzione" del §4.3.2 si raccolgono così gratis). `--resume` fa ripartire una notte interrotta senza
  rifare i campioni finiti. Con `scripts/run_config.sh`: `TASKS_DIR=bench/phase4 BENCH_ARGS="--samples 2 ..."`.
- **Dati:** per ogni tentativo restano nella cartella della run il prompt esatto (`attemptN.prompt.md`), il
  ragionamento, la risposta, i file e l'output dei test. `scripts/phase4_export.py RUN_DIR...` li riunisce in
  `results/phase4/*.jsonl`, un record per tentativo: task, campione, prompt, ragionamento, risposta, esito, intervento
  del budget, lunghezza, punto di completamento e `sft_ok` (la regola del §7.1). Stampa anche i numeri del pilota.
  Non scarta nulla: la selezione si fa nella fase 5. Verifica: `python3 scripts/phase4_export.py --self-check`.
- **Prima una notte pilota:** vedi §8.

## 4. Come il modello impara dai dati (fase 5)

### 4.1 Imitare i propri lavori migliori (SFT con rejection sampling)

Si addestra solo sui tentativi che passano, preferendo i più corti. Si aggiungono le **tracce tagliate**: il
ragionamento fino al punto di completamento, poi subito la risposta finale. I ricontrolli prima di quel punto (che
contengono tutti quelli utili) restano; quelli dopo (inutili per costruzione) spariscono. Nella fase 3b erano il 24%
del ragionamento dei tentativi riusciti.

### 4.2 Questo sì, questo no (DPO)

Coppie sullo stesso task:
- **giusto contro sbagliato**: cosa evitare;
- **giusto corto contro giusto lungo**: entrambi corretti, si preferisce quello che si ferma prima.

Le fasi 3/3b toglievano il dubbio ovunque. Qui il modello vede il dubbio mantenuto prima della soluzione e tolto dopo,
quindi può imparare la differenza di *momento*.

### 4.3 Oltre i propri successi

Imparare solo dai successi rende il modello più efficiente in ciò che sa già fare, non migliore in ciò che non sa
fare. Quattro modi per superare il limite, dal più economico:

1. **Aiuto, poi addestramento senza aiuto (razionalizzazione, come in STaR, Zelikman et al. 2022).** Su un task
   fallito si mostra al modello la soluzione di riferimento (`.meta/example.*` di Exercism, soluzione svolta di MATH)
   o un indizio parziale e gli si chiede il ragionamento che ci arriva. Se il risultato passa, si addestra **togliendo
   l'aiuto**. Gratis, in locale, tutto il materiale è già in `sources/`.
2. **Imparare dagli errori con i test.** Dopo un fallimento si mostra l'output dei test che falliscono e il modello
   corregge il codice (quello che fa già il tentativo 2 del benchmark). I percorsi riusciti "errore → leggo l'errore
   → correggo" diventano dati: impara a verificare sui fatti invece di dubitare a vuoto.
3. **Ripetere a giri (expert iteration).** Dopo ogni addestramento si raccoglie di nuovo: il modello ora risolve alcuni
   task che prima sbagliava, e diventano nuovi esempi. Ogni giro sposta un po' più in là il suo limite.
4. **Un insegnante più bravo (solo se serve).** Un modello più grande risolve ciò che Ornith sbaglia; i test filtrano;
   Ornith impara da lui. La licenza dell'insegnante deve permettere di addestrare sulle sue risposte (molti modelli
   aperti MIT/Apache lo permettono; molte API commerciali lo vietano). Meglio un insegnante della stessa famiglia e le
   sue risposte più corte, altrimenti il modello piccolo fatica a imitarlo.

Il reinforcement learning con i test come premio (stile GRPO) è l'opzione più potente e più costosa (molte ore di GPU
a noleggio): ultimo passo, solo se 1–3 funzionano.

**Piano:** 1 + 2 + 3 da subito; 4 solo per un gruppo di task ancora sbagliati dopo due giri.

**Attenzione agli esempi con aiuto:** sapere dove arrivare accorcia il ragionamento, ma può anche far saltare alla
risposta "dal nulla". A ogni giro si leggono ~10 tracce con aiuto a campione e si scartano quelle che citano la
soluzione senza ricavarla; altrimenti il modello impara a saltare i passaggi, non a ragionare meglio.

### 4.4 Meccanica

- Un **LoRA** (poche decine di MB sopra il modello, lo stesso meccanismo di `--lora-scaled` della fase 3b): si può
  togliere, il modello originale resta intatto.
- 8 GB di VRAM non bastano per addestrare il 35B. Prima tutta la pipeline **in locale su Ornith 9B**; se funziona,
  una GPU a noleggio da 48–80 GB per poche ore per il 35B; il LoRA viene convertito in GGUF e caricato in locale.

## 5. Soglie e criterio di successo

- **Prima della fase 5:** ≥ 300 task con almeno un tentativo giusto, ≥ 100 coppie DPO, un campione di ~10 tracce
  tagliate e ~10 tracce con aiuto letto e giudicato corretto.
- **Successo di un LoRA addestrato:** sul benchmark (2 run), pass@2 ≥ 12 e pass@1 ≥ 9 (livello fase 2) **e** meno
  interventi del budget / ragionamento più corto della fase 2, **e** sul set di valutazione separato (§7.2) un
  miglioramento maggiore della differenza fra due run del modello base. Altrimenti il LoRA si scarta.

## 6. Rischi

- **Troppo facili o troppo difficili:** pochi task misti → poche coppie DPO. Il pilota lo misura prima delle notti lunghe.
- **Tracce con aiuto che saltano passaggi:** campione manuale a ogni giro (§4.3).
- **Tagliare un ricontrollo che contava:** per costruzione la soluzione non è più cambiata dopo il punto di
  completamento, ma la regola dipende dal confronto delle righe di codice; verificato a campione.
- **Fughe verso l'esame:** controllo delle sovrapposizioni nell'importatore; benchmark e dev set non entrano mai nei dati.

## 7. Decisioni prima del pilota

Tre punti che il piano dei paragrafi precedenti non copriva. Vanno decisi prima della notte pilota, perché cambiano
quali dati si raccolgono o come si misurano.

### 7.1 Le tracce in cui interviene il budget

**Il problema.** Con la configurazione della fase 2, nel 60–68% dei tentativi il ragionamento non finisce da solo: il
budget di 12k token lo chiude e inserisce il messaggio *"Time is up. Stop thinking and write the final answer now."*.
Molte di queste tracce poi passano i test. Se si addestrano così come sono, il modello vede un ragionamento che si
ferma solo quando arriva l'interruzione e impara proprio il difetto che vogliamo togliere: ragionare finché qualcuno
non lo ferma.

**La regola.** Una traccia con intervento del budget entra nello SFT solo se il **punto di completamento** (il punto
in cui la soluzione finale era già scritta nel ragionamento, calcolato come in `scripts/mine_postsolution.py`) viene
**prima** dell'interruzione. In quel caso la si taglia lì e si attacca subito la risposta finale, senza il messaggio
del budget: è la stessa traccia tagliata del §4.1. Se il punto di completamento non c'è o viene dopo
l'interruzione, la traccia resta in `results/` ma non entra nello SFT. Può ancora servire nel DPO come esempio
"lungo" contro una soluzione giusta più corta.

**Cosa si misura nel pilota:** quante tracce giuste sopravvivono alla regola. Se sono troppo poche (meno di metà),
si rivede il budget della raccolta (§7.3).

### 7.2 Un secondo set di valutazione

**Il problema.** Il benchmark ha 17 task: un task vale circa 6 punti percentuali e due run identiche della fase 2
differiscono di 1–2 task. Un LoRA che migliora di 1–2 task non si distingue dal rumore, quindi la fase 5 rischia di
non poter dire se ha funzionato.

**La soluzione.** Una parte dei task importati viene messa da parte **prima** di raccogliere qualsiasi dato e non
entra mai nell'addestramento: `bench/heldout/`, 68 task (47 di codice, 21 MATH), circa il 14% del totale.

- **Codice:** la divisione è per *esercizio*, non per task. Un esercizio va in `heldout` con tutte le sue lingue
  (circa 1 su 8, scelto dall'hash del nome, quindi riproducibile). Altrimenti il modello potrebbe imparare
  `rust-bowling` e venire valutato su `python-bowling`, che è lo stesso problema.
- **MATH:** un problema per ogni combinazione materia × livello (7 × 3 = 21).
- Le regole del §1 valgono anche qui: nessuna sovrapposizione con benchmark o dev set.

Si usa con `bench/run.py --tasks-dir bench/heldout`: due run del modello base prima dell'addestramento per misurarne
il rumore, poi le stesse run per ogni LoRA. Con 68 task un task vale circa 1,5 punti, e il rumore atteso è molto più
piccolo rispetto al guadagno che si vuole vedere. Il benchmark di 17 task resta il riferimento storico, confrontabile
con le fasi 1–3.

### 7.3 Il budget della raccolta: 6k o 12k

Misurato sulle run della fase 2 del benchmark con `scripts/phase4_export.py` (2 run per budget, 34 campioni):

| Budget | Min/campione | Riusciti al 1° tentativo | Tentativi riusciti | Utilizzabili (§7.1) | **Utilizzabili per ora** |
|---|---|---|---|---|---|
| 6k | 4,9 | 18/34 | 23 | 16 (70%) | **5,8** |
| 12k | 8,2 | 18/34 | 24 | 21 (88%) | 4,5 |
| 18k | 10,4 | 14/34 | 24 | 23 (96%) | 3,9 |

- La regola del §7.1 scarta poco: a 12k tiene l'88% dei tentativi riusciti, a 6k il 70%.
- **A 6k le tracce utili per ora sono il 30% in più**, e sono più corte, che è proprio quello che vogliamo insegnare.
- Il rischio: i task che hanno bisogno di ragionare a lungo, a 6k non producono mai dati, e il modello non imparerebbe
  nulla proprio dove è più debole.

**Decisione:** il pilota confronta i due budget **sugli stessi task** (2 campioni a 6k, 2 a 12k). Se a 6k la resa
utile per ora resta più alta anche sugli esercizi della fase 4, la raccolta parte a 6k e i task che a 6k non vengono
mai risolti si ripetono a 12k (§8, giro 2).

## 8. Piano operativo

**Prima di questo piano** si fa l'esperimento piccolo su 20 task, a budget 9k: [PHASE4S.it.md](PHASE4S.it.md). Pilota e
giri completi aspettano il suo risultato.

Le stime vengono dalle run della fase 2 sul benchmark: per campione circa 5,5 min (6k) o 9,4 min (12k) per un task di
codice con il secondo tentativo, circa 2,5 min per un problema MATH. Gli esercizi della fase 4 sono in media più
facili di quelli del benchmark, quindi sono stime per eccesso; il pilota dà quelle vere. Una "notte" qui vale circa
12 ore di GPU, che è condivisa con altri progetti su questa macchina.

| # | Passo | GPU | Stima | Stato |
|---|---|---|---|---|
| 0 | Task importati e validati, `--samples`, esportatore | no | — | ✅ fatto |
| 1 | **Pilota**: `results/phase4/pilot.sh`, 27 task, 2 campioni a 6k + 2 a 12k | sì | ~11 h, 1 notte | pronto |
| 2 | Decisioni dal pilota (sotto) | no | — | |
| 3 | **Giro 1**: tutti i 416 task, 2 campioni, al budget scelto | sì | 56 h (6k) – 86 h (12k): 5–7 notti | |
| 4 | **Riferimento sul set separato**: 2 run del modello base su `bench/heldout/`, configurazione della fase 2 | sì | ~16 h, 1–2 notti | |
| 5 | **Giro 2**, mirato (sotto) | sì | ~2–3 notti | |
| 6 | **Giro con aiuto** (§4.3.1) sui task ancora mai risolti; serve un'opzione nuova in `run.py` | sì | ~1–2 notti | da scrivere |
| 7 | Dataset SFT e DPO, lettura a campione di ~10 tracce tagliate e ~10 con aiuto (§5) | no | — | da scrivere |

**Il pilota** (passo 1) usa 5 esercizi per lingua e un problema MATH per materia, scelti dall'hash del nome. Misura,
separatamente per 6k e 12k: resa, task misti, interventi del budget, tentativi utilizzabili secondo il §7.1, minuti per
campione e tracce utili per ora.

**Le decisioni dopo il pilota** (passo 2):

- **Budget del giro 1:** 6k se la resa utile per ora è più alta senza perdere task risolti; altrimenti 12k (§7.3).
- **Il mix è giusto?** Se più di metà dei task è sempre risolta, i task facili si campionano una volta sola; se più
  di metà non è mai risolta, il giro con aiuto (passo 6) diventa la priorità.
- **Durata vera:** con i minuti per campione misurati si ricalcola il calendario dei passi 3–6.

**Il giro 2** (passo 5) spende la GPU solo dove serve, in base al giro 1:

| Esito del giro 1 (2 campioni) | Cosa si fa | Perché |
|---|---|---|
| 2 su 2 riusciti | niente | ci sono già esempi per lo SFT (si tiene il più corto) e coppie corto/lungo |
| 1 su 2 | +2 campioni | è un task misto: più coppie giusto/sbagliato per il DPO |
| 0 su 2 (giro 1 a 6k) | 2 campioni a 12k | forse serve ragionare più a lungo |
| 0 su 2 a 12k | va al giro con aiuto (passo 6) | il modello da solo non ci arriva |

Il riferimento sul set separato (passo 4) si può spostare, purché venga fatto prima di misurare il primo LoRA. Va
misurato con la configurazione consigliata (fase 2, budget 12k) anche se la raccolta usa 6k, perché è quella con cui il
modello si usa davvero.

Mentre la GPU lavora, in parallelo sulla CPU: l'opzione per il giro con aiuto, lo script che costruisce i dataset
SFT/DPO dal file jsonl, e la preparazione della fase 5 su Ornith 9B.

Totale stimato: **circa 9–12 notti di GPU** prima della fase 5. Il pilota dirà quanto si scende.
