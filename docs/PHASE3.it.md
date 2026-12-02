# Fase 3 — Steering contro l'overthinking: ogni prova, perché, e cosa ha mostrato

🇬🇧 [English](PHASE3.md) · 🇮🇹 Italiano

Stato: **chiusa, risultato negativo** (1 dic 2026). La direzione esiste e controlla quando il modello si ferma, ma sul
benchmark il ragionamento che toglie serviva: l'accuratezza cala; un vettore abbastanza debole conserva l'accuratezza
ma non fa meglio di un budget di ragionamento più corto. Il control vector **non** entra nella configurazione
consigliata e lo stadio D non si fa. Vedi §8. Contesto e motivazioni: [weight-space-programming.it.md](weight-space-programming.it.md).

## In breve

Ornith ragiona bene ma non sa quando fermarsi: trova la risposta e poi continua a scrivere "Wait… Actually, let me
double-check…". La fase 2 ha curato il problema da fuori con un budget di ragionamento: dopo 12.000 token il server
scrive "Time is up". La fase 3 cerca dentro le attivazioni del modello (2.048 numeri per token, in ogni layer) la
**direzione** "continuo a verificare contro consegno" e spinge un po' il modello verso "consegno" mentre lavora
(`--control-vector`). Non c'è addestramento e il file del modello non cambia: è un flag che si può togliere.

I passaggi:

1. Si prendono dai vecchi ragionamenti 200 bivi reali, ognuno con un finale "consegno" e uno "ricontrollo".
2. La differenza media delle attivazioni fra i due finali è la direzione.
3. La direzione passa per tre filtri: una sonda economica (stadio A), un dev set di 21 problemi che non sono nel
   benchmark (stadio B) e solo alla fine il benchmark (stadio C).
4. Facoltativo: la stessa modifica scritta direttamente nei pesi (stadio D).

La domanda: dopo la fase 2 il budget deve ancora chiudere il ragionamento nel 60–68% dei tentativi. Il modello
*vuole* ancora ricontrollare ben oltre i 12.000 token. Possiamo ridurre questa spinta **dentro il modello**, con una
direzione nelle sue attivazioni, senza perdere qualità?

---

## 1. Cosa cambia rispetto alla roadmap

**La metrica di successo.** La roadmap diceva "meno troncamenti della fase 2", ma la fase 2 ne ha già ~0. La metrica
della fase 3 è il **tasso di intervento del budget**: la quota di tentativi in cui il server ha dovuto chiudere il
ragionamento (nel ragionamento compare il messaggio di chiusura "Time is up"). Riferimento di fase 2 (budget 12k,
KV f16): **17/25 (68%) e 15/25 (60%)** nelle sue due run. `scripts/phase3_stats.py` lo calcola per qualsiasi run.

Vincoli: pass@2 medio ≥ 12 su 2 run, pass@1 ≥ 9, ragionamento 3/3 in entrambe le run, stessa velocità. Inoltre un
vettore casuale della stessa norma **non** deve dare lo stesso effetto.

**Un imbuto invece di una griglia di run del benchmark.** Una run del benchmark costa 2–4 ore, quindi ogni
configurazione passa prima per stadi economici:

| Stadio | Cosa misura | Costo per configurazione | Dati |
|---|---|---|---|
| A — sonda | Probabilità che la parola successiva sia un'esitazione ("Wait", "Actually"…) in punti di decisione reali + perplessità su testo scritto da persone | ~6 min | punti di decisione tenuti da parte |
| B — dev set | Tasso di intervento del budget, lunghezza del ragionamento, accuratezza, in generazione vera | ~1,5 h | 21 task **non** presenti nel benchmark |
| C — benchmark | pass@1 / pass@2 sui 17 task, 2 run | ~4,5 h | il benchmark di sempre |

**Scala e layer si scelgono sul dev set, mai sul benchmark**, altrimenti si finirebbe per ottimizzare sui 17 task.

## 2. Il dev set (`bench/overthink/`, 21 task)

- 13 task di ragionamento con risposta esatta: 9 problemi AIME del 2022–2024 (non del 2025, che è nel benchmark) e
  4 problemi MATH di livello 5 (split di train).
- 8 task di coding dal benchmark Aider Polyglot non usati nel benchmark: Python `bowling`, `book-store`, `two-bucket`,
  `react`; JavaScript `poker`, `ocr-numbers`, `rectangles`, `word-search`. Importati con
  `python3 scripts/import_exercises.py <checkout polyglot> - --dev`.
- `python3 bench/run.py --tasks-dir bench/overthink --check-tasks` → 21/21 validi. `ledger` è stato scartato: è un
  esercizio di refactoring e il suo stub passa già i test.

## 3. La direzione

**Coppie di contrasto** (`scripts/mine_contrast.py`). Nei ragionamenti delle fasi 1–2 un *punto di decisione* è un a
capo fra paragrafi seguito da un nuovo controllo ("Wait", "Actually", "Let me double-check": ne ho trovati 9.879) o
da una consegna ("Now let me write the final code", "I'm confident": 756). Le due metà di ogni coppia hanno **lo stesso
prefisso**: l'inizio del prompt del task più i ~1.800 caratteri di ragionamento prima del punto di decisione.
Cambia solo la continuazione:

- positiva: una vera frase di consegna (`Let me write the final files.`);
- negativa: un vero inizio di ricontrollo, tagliato allo stesso numero di token (`Let me reconsider. Actually,`).

`llama-cvector-generator` scarta le righe in cui le due metà sono identiche, quindi conta solo la continuazione.
Positivo = consegna, quindi una scala positiva spinge verso il consegnare. Ci sono 200 coppie prese da 11 task. Altri
6 task (`python-pov`, `javascript-zipper`, `c-wordy`, `frontend-navbar`, `reasoning-aime2025-i-08`, `rust-decimal`)
sono tenuti da parte e forniscono i 120 punti di decisione della sonda.

Due cose scoperte costruendo le coppie:

- **Anche i paragrafi di "consegna" tornano a ricontrollare** nel giro di una frase ("This looks good. Let me double
  check …"). Per questo il lato positivo è solo la prima frase.
- **L'intera coppia deve stare in un solo micro-batch** (`-ub 1024`). Con `-ub 512` il generatore non salva nulla senza
  avvisare e si ferma su un assert; con `-ub 4096` il buffer di calcolo non entra negli 8 GB.

**Il calcolo** (`--method mean`, ~10 minuti per 200 coppie):
```bash
llama-cvector-generator -m Ornith-1.5-35B-A3B-Q4_K_M.gguf -ngl 99 -ncmoe 40 -c 1024 -b 1024 -ub 1024 -t 6 \
  --positive-file results/phase3/pairs/pos-all.txt --negative-file results/phase3/pairs/neg-all.txt \
  --method mean -o results/phase3/vectors/deliver-mean-all.gguf
```

**È stabile?** Calcolate separatamente su due metà delle coppie (task diversi), le due direzioni hanno una
similarità coseno di 0,96–0,98 in ogni layer. Nessun singolo canale domina: i primi 10 su 2.048 pesano il 15–24%
della norma. Un'alta stabilità da sola non prova che sia un *comportamento*: una parte può dipendere dalle parole
diverse. A questo rispondono la sonda e il controllo casuale.

Nota: `llama-cvector-generator` normalizza la direzione di ogni layer a lunghezza 1, quindi la scala è una grandezza
assoluta nello stream residuo.

## 4. Stadio A — la sonda

`scripts/phase3_probe.py` manda al server ognuno dei 120 punti di decisione tenuti da parte e legge la probabilità del
token successivo: esitazione (Wait, Actually, Hmm, Hold, But) contro consegna (Now, Okay, OK, So, Final, This).
Poi `llama-perplexity` su 44k token di testo scritto da persone (soluzioni di riferimento del dev set, soluzioni
ufficiali AIME e MATH) controlla che il modello non sia danneggiato. Una configurazione costa ~6 minuti, con
`RUN=probe` in `scripts/run_config.sh`.

**Sweep 1 — l'ordine di grandezza.** Scale 2, 4, 8, 16 sui layer 10–25: il modello si rompe a ognuna (perplessità da
1,5 a 78.000 e oltre; nessuna risposta). Lo stream residuo di Ornith è piccolo: le scale utili sono sotto 0,1.

**Sweep 3 — layer × scale** (perplessità solo su testo scritto da persone):

| Configurazione | P(esitazione) | P(consegna) | Perplessità |
|---|---|---|---|
| Nessun vettore (baseline) | 0,334 | 0,141 | 1,951 |
| **Casuale**, layer 10–25, scala 0,05 | 0,329 | 0,140 | 1,957 |
| **Casuale**, layer 1–39, scala 0,04 | 0,341 | 0,137 | 1,958 |
| Layer 10–25, scala 0,03 | 0,263 | 0,163 | 1,954 (+0,2%) |
| **Layer 10–25, scala 0,05** | **0,206** | **0,183** | **1,981 (+1,5%)** |
| Layer 10–25, scala 0,07 | 0,150 | 0,202 | 2,015 (+3,3%) |
| Layer 20–35, scala 0,05 | 0,237 | 0,175 | 1,966 (+0,8%) |
| Layer 20–35, scala 0,1 | 0,150 | 0,214 | 2,031 (+4,1%) |
| Layer 1–12, scala 0,05 | 0,250 | 0,173 | 1,967 (+0,8%) |
| Layer 1–12, scala 0,1 | 0,077 | 0,247 | 2,195 (+12,5%) |
| Layer 1–39, scala 0,02 | 0,244 | 0,182 | 1,962 (+0,6%) |
| Layer 1–39, scala 0,04 | 0,137 | 0,231 | 2,015 (+3,3%) |

Cosa dice:

1. **La direzione è specifica.** Vettori casuali della stessa norma non cambiano nulla (0,329 e 0,341 contro 0,334).
   La direzione vera abbassa la probabilità di un'esitazione del 38% a scala 0,05 sui layer 10–25.
2. **L'effetto cresce gradualmente con la scala**, e così il danno. I layer centrali danno il miglior rapporto fra
   effetto e perplessità; i primi layer a 0,1 danneggiano il modello (+12,5%).
3. **Questo misura una parola, non il comportamento.** Se poi il modello consegna prima *e* resta corretto lo dice lo
   stadio B.

Dati grezzi: [`results/phase3/probe/`](../results/phase3/probe/). Uno sweep 2 precedente, con la perplessità misurata
anche sui ragionamenti del modello stesso, è in `ppl-v1/`. Quella misura è stata abbandonata perché i ragionamenti
sono pieni proprio dei "Wait" che il vettore sopprime.

## 5. Stadio B — il dev set

Candidati: layer 10–25 a 0,05 e 0,07 e layer 1–39 a 0,04, più la baseline e un vettore casuale alla scala più forte
(layer 10–25, 0,07). Tutti con la configurazione di riferimento della fase 2 (KV f16, budget 12k, temp 0,6).
Script: [`results/phase3/stageB.sh`](../results/phase3/stageB.sh).

**Giro 1** (una run per configurazione, 30 nov 2026):

| Configurazione | pass@1 | pass@2 | Interventi del budget | Ragionamento medio (caratteri) | Token di completamento medi | Min/task |
|---|---|---|---|---|---|---|
| Nessun vettore (baseline) | 14/21 | 15/21 | **12/27 (44%)** | 19.697 | 7.807 | 4,7 |
| Layer 10–25, scala 0,05 | 11/21 | 14/21 | **4/28 (14%)** | 11.725 | 5.330 | 3,4 |
| Layer 10–25, scala 0,07 | 10/21 | 13/21 | 6/29 (21%) | 8.514 | 4.788 | 3,2 |
| Layer 1–39, scala 0,04 | 12/21 | 13/21 | 6/27 (22%) | 9.025 | 4.921 | 3,0 |
| **Casuale**, layer 10–25, scala 0,07 | 15/21 | 18/21 | 8/27 (30%) | 15.611 | 6.372 | 3,9 |

Cosa dice:

1. **La direzione vera accorcia molto il ragionamento**: dal −40% al −57% di caratteri e dal −28% al −36% di tempo
   per task. A scala 0,05 il budget deve chiudere il ragionamento 3 volte meno spesso.
2. **Più forte non è meglio.** La scala 0,07 e i layer 1–39 accorciano ancora di più il ragionamento ma non riducono
   gli interventi del budget, e perdono più problemi. Il miglior candidato è layer 10–25 a 0,05.
3. **Anche il vettore casuale abbassa gli interventi del budget** (dal 44% al 30%), ma accorcia molto meno il
   ragionamento (−21%) e ha l'accuratezza migliore di tutte (18/21). Questo dice che una run di 21 task è rumorosa:
   la run casuale batte la baseline di 3 problemi in pass@2, cosa che nessuno si aspetta da un vettore casuale.
   Differenze di 1–3 problemi fra run singole non sono una prova.
4. Il candidato ha perso due problemi AIME che la baseline aveva risolto (`aime2023-i-04`, `aime2023-ii-06`). Nel primo
   ha risposto dopo 3,2k token contro i 5,3k della baseline.

**Giro 2** ([`stageB2.sh`](../results/phase3/stageB2.sh)): una seconda run della baseline e del candidato, più il
vettore casuale alla **stessa** scala del candidato (0,05). Serve a separare l'effetto della direzione da quello di
una perturbazione qualsiasi della stessa grandezza. Eseguito dopo lo stadio C, che è stato anticipato.

| Configurazione | Run | pass@1 | pass@2 | Interventi del budget | Ragionamento medio (caratteri) | Min/task |
|---|---|---|---|---|---|---|
| Nessun vettore | 1 | 14/21 | 15/21 | 12/27 (44%) | 19.697 | 4,7 |
| Nessun vettore | 2 | 14/21 | 16/21 | 10/26 (38%) | 18.386 | 4,1 |
| Layer 10–25, 0,05 | 1 | 11/21 | 14/21 | 4/28 (14%) | 11.725 | 3,4 |
| Layer 10–25, 0,05 | 2 | 13/21 | 13/21 | 4/28 (14%) | 10.972 | 3,2 |
| Casuale, layer 10–25, 0,05 | 1 | 14/21 | 18/21 | 8/27 (30%) | 16.819 | 4,1 |
| Casuale, layer 10–25, 0,07 | 1 | 15/21 | 18/21 | 8/27 (30%) | 15.611 | 3,9 |

Cosa dicono i due giri insieme:

1. **L'effetto dipende dalla direzione.** A parità di scala il vettore vero dimezza gli interventi del budget rispetto
   a quello casuale (14% contro 30%, due volte di fila) e accorcia molto di più il ragionamento (−41% contro −11%).
2. **Nemmeno una perturbazione casuale è rumore innocuo**: abbassa un po' gli interventi del budget (dal 41% al 30%) e,
   in queste run, non peggiora l'accuratezza (18/21 due volte).
3. **La direzione vera costa accuratezza**: pass@2 14 e 13 contro 15 e 16 della baseline. Era un segnale d'allarme che
   il rumore delle run singole rendeva facile ignorare; il benchmark l'ha confermato.

## 6. Stadio C — il benchmark

Il candidato (layer 10–25, scala 0,05) sui 17 task del benchmark, 2 run, con la configurazione di riferimento della
fase 2. Si confronta con le due run di fase 2 già esistenti (`results/Ornith-fast__budget12k-kvf16/`: pass@1 9 e 9,
pass@2 12 e 12, interventi del budget 17/25 e 15/25), fatte con la stessa build di llama.cpp.
Script: [`stageC.sh`](../results/phase3/stageC.sh).

Il successo richiede tutte queste condizioni:

- gli interventi del budget scendono più della differenza fra due run identiche;
- pass@2 medio ≥ 12;
- pass@1 ≥ 9;
- ragionamento 3/3 in entrambe le run.

| Configurazione | Run | pass@1 | pass@2 | Interventi del budget | Ragionamento medio (caratteri) | Min/task |
|---|---|---|---|---|---|---|
| Fase 2, nessun vettore | A | 9/17 | 12/17 | 17/25 (68%) | 34.175 | 8,5 |
| Fase 2, nessun vettore | B | 9/17 | 12/17 | 15/25 (60%) | 32.834 | 7,9 |
| **Layer 10–25, 0,05** | 1 | 6/17 | 7/17 | 3/27 (11%) | 12.839 | 4,6 |
| **Layer 10–25, 0,05** | 2 | 8/17 | 10/17 | 3/26 (12%) | 15.866 | 4,8 |
| **Layer 10–25, 0,03** | 1 | 6/17 | 8/17 | 11/28 (39%) | 23.183 | 6,8 |
| **Layer 10–25, 0,03** | 2 | 8/17 | 9/17 | 6/26 (23%) | 19.988 | 5,5 |

La scala 0,03 è stata aggiunta dopo le run a 0,05, per vedere se una spinta più debole conserva parte della velocità
senza la perdita. È stata fissata in anticipo dallo stadio A: un solo valore, non regolato su questi risultati.

Cosa dice:

1. **Entrambe le scale non superano il criterio.** Il pass@2 medio è 8,5 per tutte e due, contro 12 (la fase 2 ha dato
   pass@2 12 e pass@1 9 in ogni ripetizione). La perdita è più grande della differenza fra run identiche.
2. **Il vettore fa ciò per cui è stato costruito**: gli interventi del budget passano dal 60–68% all'11–12% (0,05) o al
   23–39% (0,03), e le run sono 1,4–1,8 volte più veloci.
3. **Più debole non vuol dire proporzionalmente più sicuro.** La scala 0,03 toglie metà del ragionamento rispetto a
   0,05 ma perde altrettanti problemi. Le perdite sono sparse, su task che la fase 2 risolveva in entrambe le run:
   `c-wordy` (perso in tutte e due le run a 0,03), `frontend-todo-app` (0,03), `javascript-zipper`,
   `frontend-data-table`, `frontend-signup-form` e il task ARC (0,05). `python-pov` e `python-sgf-parsing`, risolti una
   volta ciascuno in fase 2, con il vettore non vengono mai risolti. Diversi tentativi sbagliati si fermano dopo
   poche centinaia o poche migliaia di token.
4. A 0,05 il task ARC è stato perso una volta (ragionamento 2/3), e questo viola un altro vincolo.

**Controlli aggiuntivi** ([`stageC3.sh`](../results/phase3/stageC3.sh), 1 dic 2026): un vettore casuale sul benchmark
(il solo dev set non bastava a dire se *qualsiasi* spinta peggiora i task più difficili) e un vettore vero più debole,
0,015.

| Configurazione | Run | pass@1 | pass@2 | Interventi del budget | Ragionamento medio (caratteri) | Min/task |
|---|---|---|---|---|---|---|
| **Casuale**, layer 10–25, 0,03 | 1 | 7/17 | 11/17 | 13/27 (48%) | 29.774 | 7,7 |
| **Layer 10–25, 0,015** | 1 | 8/17 | 13/17 | 8/26 (31%) | 23.051 | 6,4 |
| **Layer 10–25, 0,015** | 2 | 9/17 | 11/17 | 10/25 (40%) | 28.071 | 7,1 |
| *Fase 2, budget 6k, nessun vettore* | A · B | 9 · 9 | 11 · 12 | 76% · 76% | 17.301 · 17.369 | 5,1 · 4,7 |

5. **Il vettore casuale costa al massimo 1 task** (pass@2 11) e accorcia appena il ragionamento (−11%): le perdite a
   0,03 e 0,05 (pass@2 8,5) vengono dalla direzione, non dal fatto di spingere le attivazioni in sé.
6. **A 0,015 l'accuratezza tiene**: pass@2 13 e 11 (media 12, come la fase 2), pass@1 8 e 9 (media 8,5, mezzo task
   sotto il vincolo), ragionamento 3/3. Gli interventi del budget scendono dal 64% al 35% e le run sono ~18% più veloci.
7. **Ma un budget più corto fa lo stesso, più semplicemente.** La fase 2 con budget di 6k dà pass@2 11,5 e pass@1 9 ed
   è ~40% più veloce del riferimento a 12k, senza vettore. Il vettore debole sta fra i due budget sia per accuratezza
   sia per velocità: non aggiunge nulla che il flag del budget non dia già.

*Run grezze: `results/Ornith-fast__p3-cvec-mid-s0.05/`, `results/Ornith-fast__p3-cvec-mid-s0.03/`.*

## 7. Il legame con l'articolo del MIT

La fase 3 nasce da *Sparks of Weight-Space Programming* (Takehi, Teoh, Zhang, Khattab, MIT CSAIL, novembre 2026;
un post di blog, senza revisione paritaria). Analisi completa in
[weight-space-programming.it.md](weight-space-programming.it.md).

| | MIT (Qwen3.5-0.8B) | Qui (Ornith 1.5 35B-A3B) |
|---|---|---|
| Difetto | Loop: il 93% delle risposte arriva al limite di token | Troppi controlli: il budget chiude il ragionamento nel 60–68% dei tentativi |
| Famiglia | Qwen3.5, denso | Qwen3.5 MoE, stessa attenzione ibrida |
| Ipotesi | Il difetto sta in una sola direzione delle attivazioni | Uguale: una direzione "consegnare contro ricontrollare" |
| Dove | MLP dei layer 15 e 19 | Il meglio sui layer 10–25 |
| Addestramento | Nessuno (niente gradienti) | Nessuno (differenze medie e aritmetica) |
| Controllo negativo | Gemma 3 270M, che non ha il difetto: nessun guadagno | Un vettore casuale della stessa norma non deve dare lo stesso effetto |
| Tesi | Togliere un ostacolo fa emergere un'abilità che c'era già | Ornith sa già risolvere i task; vogliamo solo che si fermi prima |

Le differenze:

- **Chi trova la direzione.** Al MIT un altro LLM ha letto i pesi e l'ha trovata da solo. Qui è estratta con un metodo
  standard (coppie di contrasto + `llama-cvector-generator`), come fecero Arditi et al. nel 2024 per il rifiuto.
- **Togliere o aggiungere.** Il MIT **sottrae** la direzione dai pesi in modo permanente. Qui il risultato principale
  **aggiunge** un vettore a runtime ed è reversibile; la modifica dei pesi alla maniera del MIT è lo stadio D.
- **Margine di miglioramento.** Il loro modello era quasi rotto (MATH dall'8% al 48%). Il nostro funziona già, quindi
  il guadagno realistico è la stessa accuratezza in meno tempo.

## 8. Conclusione

- **In Ornith esiste una direzione "consegnare contro ricontrollare"** e si trova con poco: 200 coppie di contrasto,
  10 minuti. È stabile (coseno 0,96–0,98 fra le due metà), specifica (un vettore casuale della stessa norma fa molto
  meno) e controlla quando il modello si ferma: gli interventi del budget scendono dal 60–68% all'11%.
- **Ma i lunghi controlli di Ornith non sono solo spreco.** Toglierne una buona parte (scale 0,03–0,05) fa perdere
  3–4 task del benchmark su 12. A 0,015 l'accuratezza tiene, ma il guadagno (~18% più veloce) è minore di quello che
  dà già un budget di 6k. Un vettore casuale della stessa norma costa al massimo un task, quindi le perdite vengono
  dalla direzione. È il contrario del caso del MIT: lì i loop erano degenerati e nascondevano un'abilità; qui i
  ricontrolli sono in buona parte l'abilità stessa. Con le parole dell'articolo, non c'era un ostacolo da togliere,
  solo un costo.
- **Resta consigliata** la configurazione della fase 2 (`configs/llama-35b-fast.sh`): il budget taglia solo il
  ragionamento oltre i 12k token, lo steering lo taglia ovunque.
- **Lo stadio D non si fa**: scrivere nei pesi una modifica che fallisce già a runtime servirebbe solo a renderla
  permanente.
- **Lezioni di metodo.** Un dev set di 21 problemi con una run per configurazione era troppo rumoroso per vedere una
  perdita di 2 problemi: è servito il benchmark. Una metrica che premia solo "meno ragionamento" è facile da vincere e
  non dice nulla sulla qualità.

Cosa si potrebbe ancora provare (non pianificato): applicare il vettore solo dopo che il ragionamento supera una certa
lunghezza (il budget lo fa già, più semplicemente), oppure una direzione che separi i ricontrolli *inutili* (ripetere
lo stesso controllo) da quelli utili. La fase 4 (dati auto-generati) affronta lo stesso problema dal lato dei dati, e
le soluzioni *corrette* più corte che seleziona insegnano proprio la distinzione che il vettore non sapeva fare.

**Aggiornamento (2 dic 2026):** la seconda idea è stata provata nei pesi come fase 3b, con risultato negativo: vedi
[PHASE3B.it.md](PHASE3B.it.md).
