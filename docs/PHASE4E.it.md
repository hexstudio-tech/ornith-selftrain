# Fase 4, passo successivo: gli errori di Ornith e gli indizi per correggerli

🇬🇧 [English](PHASE4E.md) · 🇮🇹 Italiano

Stato: **errori analizzati, prova degli indizi conclusa** (4 dic 2026, risultati in fondo). Gli errori vengono dalla prima run d'esame del modello
addestrato ([PHASE4S.it.md](PHASE4S.it.md)); la seconda chiude anch'essa a 13 su 18
(falliti: Bash, `c-react`, `python-forth` e i due Rust) e i suoi errori non sono analizzati qui.

## In breve

- Nella prima run il modello addestrato fallisce 5 task su 18. Correggendo solo i punti sbagliati **passano tutti e 5**; in 4 su 5
  l'algoritmo c'è e sono sbagliati i dettagli.
- L'idea da provare: invece di mostrargli la soluzione, dargli un **indizio** su dove guardare ("controlla la riga 186"),
  vedere se si corregge da solo, e addestrarlo su quelle correzioni.
- Gli indizi che finiscono nell'addestramento vengono **solo dai task di addestramento**, mai dall'esame (§3).
- Per misurare ci sono **8 task nuovi**, scritti per questo progetto: [`bench/exam2/`](../bench/exam2/) (§4).

## 1. I 5 task falliti

Ogni diagnosi è stata verificata applicando la correzione alla soluzione di Ornith (secondo tentativo) e rilanciando i test
veri. Le righe si riferiscono ai file in `results/Ornith-fast__p4s-lora-9k-a/`.

| Task | Cosa sbaglia | Indizio: dove guardare, non come correggere | Con la correzione |
|---|---|---|---|
| `rust-decimal` | Zero + x prende il segno dello zero (riga 186). Due zeri con un numero diverso di decimali non risultano uguali (riga 249) | "Riga 186: che segno ha il risultato se il primo numero è zero? Riga 249: cosa succede confrontando `0` con `0.00`?" | ✅ passa |
| `python-forth` | Il nome della parola definita non è più in maiuscolo (riga 141): nel primo tentativo era giusto, l'ha **rotto correggendo altro**. Messaggio d'errore diverso da quello atteso (riga 128) | "Riga 141: le parole non distinguono maiuscole e minuscole. Riga 128: leggi nel test il messaggio atteso" | ✅ passa |
| `python-pov` | Solo i testi di due messaggi d'errore (righe 57, 59 e 74) | "Confronta i tuoi messaggi con quelli attesi dai test, uno per uno" | ✅ passa |
| `bash-prune-snapshots` | Manca un `fi` (riga 196); la condizione `-n` è al contrario e salta tutti i file (righe 109, 190, 213); un'opzione assente dà `10#` vuoto (righe 69–71); nomi con spazi spezzati (riga 125); cartelle che iniziano con `-` (riga 103) | Un indizio per ciascuno dei 5 punti | ✅ passa, ma servono tutti |
| `rust-doubly-linked-list` | Ha **cancellato `mod pre_implemented;`**, che il file di partenza gli dava. Rimettendola compila, ma restano errori veri: `next` e `prev` scambiati negli inserimenti (righe 209–214 e 244–249) e il cursore che, muovendosi, sposta la testa della lista (righe 141 e 158). Dopo un inserimento il cursore va sul nodo nuovo invece di restare dov'era | "Confronta l'inizio del tuo file con quello di partenza", poi un indizio per ogni errore | ✅ passa, ma servono tutte e 4 |

Altri 4 task sono falliti al primo tentativo e il modello li ha corretti da sé al secondo: `javascript-zipper` (ciclo nel verso sbagliato,
riga 18), `frontend-signup-form` (il CSS `display: flex` annulla `hidden`), `javascript-alphametics` (divide su `=` invece di
`==` e non ha il caso finale), `python-sgf-parsing` (più valori per la stessa proprietà).

## 2. Cosa hanno in comune

1. **Sbaglia l'ultimo pezzo, non l'idea.** Segni, zeri, messaggi, una parola chiave mancante.
2. **Gli errori sono a strati.** In `rust-decimal` il primo tentativo non compila perché manca `#[derive(Debug)]`.
   Aggiungendo solo quella riga restano gli stessi 3 test falliti del secondo tentativo: erano già lì, nascosti dall'errore di
   compilazione. Con 2 tentativi il modello non arriva mai al secondo strato.
3. **Riscrivendo tutto il file perde pezzi.** In tutte le run del progetto, 25 tentativi su 52 di `rust-doubly-linked-list`
   cancellano `mod pre_implemented;`.
4. **In Rust il problema è compilare.** Nei 20 task di addestramento, 40 tentativi Rust falliti su 51 non compilano. L'errore
   più comune è un trait che manca (E0277, in 23 tentativi), poi metodi inesistenti (E0599, 11), lifetime (E0310, 7) e
   operatori su riferimenti (E0369, 7).
5. **Due task sono in parte ingiusti.** `python-forth` e `python-pov` vogliono messaggi d'errore esatti che le istruzioni non
   dicono: si scoprono solo leggendo i test falliti. I task nuovi (§4) dichiarano ogni testo che controllano.

## 3. L'esperimento degli indizi

**Perché non la soluzione intera.** Nella prima prova le soluzioni mostrate hanno dato 12 successi su 12, ma nessuno
utilizzabile: il ragionamento citava "the worked example" da 18 a 94 volte. Un indizio corto lascia il lavoro al modello, e
dovrebbe lasciare meno tracce. È un'ipotesi da verificare.

| Passo | Cosa | Su quali task |
|---|---|---|
| A. Funzionano? | Si riparte dal tentativo fallito e si danno errori dei test + indizio. **Controllo:** la stessa cosa senza indizio, con gli stessi tentativi | i 9 task sbagliati almeno una volta nella prima run, **solo come diagnosi**: 3 prove per parte, 2 tentativi |
| B. Dati | Visto il passo A, **senza indizi**: il modello base riparte da 30 conversazioni fallite, con 3 tentativi in più ([`repairs.sh`](../results/phase4/lora2/repairs.sh)). Le 18 correzioni utilizzabili già raccolte sono tutte nel LoRA 1 | solo addestramento |
| B2. Altri dati | 43 task Rust di addestramento mai usati, 3 campioni, 2 tentativi ([`collect.sh`](../results/phase4/lora2/collect.sh)) | solo addestramento |
| C. LoRA 2 | Stesso addestramento, con i 42 esempi di prima più quelli nuovi: 162 esempi da 60 task, 141 in Rust ([`train.sh`](../results/phase4/lora2/train.sh)) | – |
| D. Misura | Per ora solo la LoRA 2, due run, solo sui 20 task di `bench/exam3/` ([`measure.sh`](../scripts/measure.sh), lo stesso script per ogni modello). Gli errori che restano diventano la LoRA 3 | esame, `bench/exam2/`, `bench/exam3/` e gli 11 task Rust di `bench/heldout/` |

Il passo A è concluso (3-4 dicembre): [`run.sh`](../results/phase4/hints/run.sh), indizi in
[`exam-a.json`](../results/phase4/hints/exam-a.json), codice in `scripts/hint_repair.py`. Usa lo stesso modello che ha fatto gli
errori (LoRA 1). Per i 5 task falliti si riparte dal secondo tentativo, per gli altri 4 dal primo. L'indizio funziona se il gruppo
con indizio corregge chiaramente più casi del controllo; se vale la pena addestrarci lo dice quante correzioni non lo citano.

Regole decise prima di vedere i numeri:

- **Gli errori dell'esame non entrano nel LoRA.** Se ci entrassero, quei 18 task direbbero solo se li ha imparati a memoria, e
  si perderebbe il confronto con tutte le fasi precedenti. Si usano errori **dello stesso tipo** commessi sui task di
  addestramento.
- **Il controllo senza indizio è obbligatorio.** Senza, non si distingue l'effetto dell'indizio da quello di un tentativo in più.
- **L'indizio dice dove e che cosa osservare**, mai il codice corretto.

## 4. I task nuovi (`bench/exam2/`)

Scritti da zero, quindi il modello non può averli già visti. Ognuno ha una soluzione di riferimento che passa e un punto di
partenza che fallisce. Non sono mai usati per addestrare: `scripts/build_sft.py` si rifiuta.

| Task | Cosa si scrive | Tipo di errore che mette alla prova |
|---|---|---|
| `rust-interval-set` | insieme di intervalli con `\|`, `&`, `-` | trait e derive mancanti, operatori su riferimenti |
| `rust-text-cursor` | cursore che modifica un testo, con annulla | prestiti `&mut`, caratteri e byte |
| `rust-rule-engine` | motore di regole con closure | lifetime e closure in `Box`, tipi senza trait |
| `rust-iter-runs` | tre metodi per ogni iteratore | bound generici, pigrizia |
| `rust-time-span` | durate come `1h30m`, con errori precisi | trait standard, messaggi ed errori |
| `python-text-macros` | macro di testo, espanse quando si definiscono | maiuscole/minuscole, ordine delle espansioni |
| `javascript-json-path` | leggere e cambiare dati senza modificarli | verso del percorso, casi limite |
| `bash-env-merge` | unire file `.env` senza eseguirli | virgolette, opzioni assenti, nomi con spazi |

**Limiti.** 8 task sono pochi: il numero di riferimento sarà la somma di più run, non un task in più o in meno. E sono stati
scritti conoscendo gli errori di Ornith, quindi dicono se quei difetti migliorano, non quanto è bravo in generale.

## 5. Altri 20 task nuovi (`bench/exam3/`)

Scritti da zero il 5 dicembre per vedere più chiaramente se la LoRA 2 migliora, soprattutto in Rust. Nessuno è usato per
addestrare (`scripts/build_sft.py` si rifiuta). Difficoltà media: ognuno chiede di rispettare una specifica precisa, con
errori e casi limite descritti, non un algoritmo raro. Le categorie in cui Ornith passa già tutto (C, ragionamento) sono
lasciate fuori; il frontend ha un solo task.

| Lingua | Task | Cosa mettono alla prova |
|---|---|---|
| Rust (12) | `lru-cache`, `polynomial`, `expr-eval`, `bit-set`, `tree-map`, `task-plan`, `csv`, `semver`, `text-wrap`, `generic-matrix`, `event-bus`, `rate-limiter` | prestiti e `Option<Box<_>>`, trait e operatori su riferimenti, generici con vincoli, closure in `Box<dyn FnMut>`, iteratori con lifetime, errori con `Display`, caratteri e byte |
| Python (3) | `ini-config`, `cron-next`, `json-patch` | regole precise, ordine degli errori, non modificare l'input |
| JavaScript (2) | `query-string`, `mini-template` | casi limite, chiavi pericolose, ricerca nei contesti |
| Bash (2) | `log-report`, `todo` | opzioni, nomi strani, file non leggibili, niente modifiche in caso di errore |
| Frontend (1) | `tabs` | tastiera, ARIA, cronologia, accessibilità |

Per ognuno la soluzione di riferimento passa i test e il punto di partenza fallisce (`bench/run.py --check-tasks`). Non sono
ancora stati provati con Ornith: la difficoltà vera si vedrà dalla prima run del modello base.

## Risultati del passo A (4 dic 2026)

Prove riuscite entro il secondo tentativo, 3 per task e per gruppo:

| Task | Senza indizio | Con indizio |
|---|---|---|
| rust-decimal, python-forth, python-pov, frontend-signup-form, javascript-alphametics, javascript-zipper | 18/18 | 18/18 |
| bash-prune-snapshots | 0/3 | 1/3 |
| python-sgf-parsing | 1/2 (una prova nulla) | 1/3 |
| rust-doubly-linked-list | 0/3 | 0/3 |
| **Totale** | **19/26** | **20/27** |

- **L'indizio non corregge chiaramente più casi.** Sulle 26 coppie valide il risultato è 19 a 19. Al primo tentativo: 17 a 17.
- La prova nulla (`python-sgf-parsing__plain2`) è una richiesta scaduta dopo 40 minuti senza risposta. Lo script la conta come fallita
  (19/27). Le due prove precedenti erano già molto lente; la causa non è verificata.
- **In `rust-doubly-linked-list` aiuta a compilare:** 6 tentativi su 6 con l'indizio, 2 su 6 senza. Poi il programma quasi sempre
  va in crash per memoria liberata due volte; il migliore passa 17 test su 19.
- **In `bash-prune-snapshots`** l'ultimo tentativo fallito si ferma sempre sullo stesso test, la cartella che inizia con `-`, anche
  quando l'indizio indica quella riga.
- Solo 3 correzioni su 20 con indizio non citano mai il revisore: le altre non sono utilizzabili così come sono per l'addestramento.
