# Fase 4 — Dati auto-generati: la strategia

🇬🇧 [English](PHASE4.md) · 🇮🇹 Italiano

Stato: **pianificata** (1 dic 2026). Le fonti sono scaricate e fissate a una versione precisa (§2); non è ancora stato
generato nulla. La fase 5 (fine-tuning) usa questi dati; il come è in §4–§5.

## In breve

Le fasi 3 e 3b hanno cercato l'overthinking *dentro* il modello per spegnerlo. La direzione "continua a ricontrollare"
esiste, ma il dubbio utile e quello inutile la condividono (cosine 0,84–0,93 nella fase 3b): togliendola si tolgono
entrambi. Al modello non manca un componente, manca il senso di **quando** fermarsi, e quello si impara dagli esempi.

Quindi la fase 4 costruisce esempi:

1. **Raccolta:** il modello risolve ~450–500 task con verifica automatica, 4 volte ciascuno, di notte; i test dicono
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

- **Import:** `scripts/import_exercises.py` esteso ai corsi completi → `bench/phase4/` (stesso formato di
  `bench/tasks/`), più un importatore per i problemi MATH. Validazione come per il benchmark: la soluzione di
  riferimento passa, lo scheletro vuoto fallisce (`bench/run.py --tasks-dir bench/phase4 --check-tasks`).
- **Generazione:** `bench/run.py --tasks-dir bench/phase4` con la configurazione della fase 2 (KV f16, temp 0,6,
  budget 12k), N = 4 tentativi per task, `--resume` perché una notte possa fermarsi e riprendere.
- **Dati:** un record per tentativo in `results/phase4/*.jsonl`: task, prompt, ragionamento, risposta, esito,
  lunghezza, intervento del budget, punto di completamento.
- **Prima una notte pilota:** 30–40 task. Misura la **resa** (task con ≥ 1 tentativo giusto), i **task misti** (≥ 1
  giusto e ≥ 1 sbagliato: gli unici che danno coppie giusto/sbagliato) e i minuti per task, per sapere quante notti
  serve la raccolta completa (stima: ~85 task a notte, 4–6 notti).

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
  interventi del budget / ragionamento più corto della fase 2. Altrimenti il LoRA si scarta.

## 6. Rischi

- **Troppo facili o troppo difficili:** pochi task misti → poche coppie DPO. Il pilota lo misura prima delle notti lunghe.
- **Tracce con aiuto che saltano passaggi:** campione manuale a ogni giro (§4.3).
- **Tagliare un ricontrollo che contava:** per costruzione la soluzione non è più cambiata dopo il punto di
  completamento, ma la regola dipende dal confronto delle righe di codice; verificato a campione.
- **Fughe verso l'esame:** controllo delle sovrapposizioni nell'importatore; benchmark e dev set non entrano mai nei dati.
