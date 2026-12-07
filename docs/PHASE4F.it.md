# Fase 4: la LoRA 2 contro il modello base sui 20 task nuovi

🇬🇧 [English](PHASE4F.md) · 🇮🇹 Italiano

Stato: **la LoRA 2 non è migliore del base; nemmeno la LoRA 3 ragiona meno** (7 dic 2026, §7). Piano e dati della LoRA 2:
[PHASE4E.it.md](PHASE4E.it.md). I 20 task: [`bench/exam3/`](../bench/exam3/), mai usati per addestrare.

## In breve

- Sui 20 task nuovi la LoRA 2 risolve **6 e 7 task** in due run, il modello base **7** in una run. È la stessa cosa:
  la differenza sta dentro il rumore di 20 task.
- La misura del Rust però **non era giusta**: in 9 dei 12 task Rust i test confrontano i tipi con `==` e li stampano con `{:?}`,
  ma lo stub dato al modello non aveva i `derive` necessari e la specifica non lo diceva. Errore mio nello scrivere i task,
  non del modello. Ora gli stub hanno gli stessi `derive` della soluzione di riferimento e il Rust viene rimisurato (§4).
- Al primo tentativo il modello **esaurisce sempre il budget di ragionamento** (9000 token): 59 primi tentativi su 60.
  Quello che misuriamo al primo tentativo è soprattutto una risposta scritta di fretta.
- La LoRA 2 sembra aiutare **solo nella correzione** (secondo tentativo, con l'errore dei test davanti): è quello su cui è stata
  addestrata. Al primo tentativo non cambia nulla.

## 1. I numeri

pass@1 = risolto al primo tentativo, pass@2 = risolto entro il secondo (dopo aver visto i test falliti).

| Run | pass@1 | pass@2 | Rust (di 12) |
|---|---|---|---|
| Base, run a | 3 | **7** | 2 |
| LoRA 2, run a | 1 | **6** | 2 |
| LoRA 2, run b | 1 | **7** | 4 |

| Task | Base | LoRA 2 a | LoRA 2 b |
|---|---|---|---|
| `frontend-tabs` | 1° | 1° | 1° |
| `javascript-mini-template` | 1° | 2° | – |
| `javascript-query-string` | 2° | – | 2° |
| `python-cron-next` | 2° | 2° | – |
| `python-ini-config` | – | 2° | – |
| `python-json-patch` | – | – | 2° |
| `bash-todo` | 2° | – | – |
| `bash-log-report` | – | – | – |
| `rust-polynomial` | – | 2° | 2° |
| `rust-task-plan` | 1° | – | 2° |
| `rust-text-wrap` | 2° | 2° | – |
| `rust-csv`, `rust-event-bus` | – | – | 2° |
| gli altri 7 Rust | – | – | – |

Quasi ogni task passa in una run e fallisce nell'altra: con un solo tentativo in più o in meno il totale cambia di 1-2 task.
Per dire "meglio" servirebbe una differenza di almeno 3-4 task su 20, o molte più run.

## 2. Il difetto dei task Rust

Al primo tentativo il modello vede la specifica e lo stub (`src/lib.rs`), **non i test**. Nei test di 9 task ci sono
`assert_eq!(..., Err(Errore::X))` e `{:?}`, che richiedono `PartialEq` e `Debug` sui tipi. Lo stub non li dichiarava:

| Task | Mancava nello stub |
|---|---|
| `csv`, `expr-eval`, `task-plan`, `rate-limiter` | `Debug, PartialEq` sull'enum degli errori |
| `semver` | `Debug, PartialEq` su `Version`, `Req`, `ParseError` (anche `Hash` su `Version`) |
| `generic-matrix` | `Debug, Clone, PartialEq` su `Matrix` e sull'errore |
| `event-bus` | `Debug, Copy, PartialEq` su `Flow` e `Id` |
| `polynomial`, `bit-set` | `PartialEq` su `Poly`, `Clone` su `BitSet` |

Effetto: nel Rust il messaggio d'errore più frequente è "`X` doesn't implement `Debug`" (64 volte). Nel secondo tentativo il
modello vede l'errore e spesso aggiunge `Debug`, ma poi trova `==` mancante e così via: ogni tentativo se ne va su questo
invece che sulla logica. Su 3 soluzioni ho aggiunto a mano solo `Debug`: compilano un passo più avanti e si fermano su `==`.

Il difetto colpisce base e LoRA allo stesso modo, quindi il confronto non è falsato a favore di nessuno, ma **schiaccia tutti e
due verso lo zero** e nasconde le differenze. La correzione: gli stub ora hanno esattamente i `derive` della soluzione di
riferimento (interfaccia, non soluzione); i 12 task restano validi (`--check-tasks`).

Gli altri 8 task (Python, JavaScript, Bash, frontend) li ho controllati: i fallimenti sono errori di logica veri sui casi
descritti nella specifica.

## 3. Cosa fa (e non fa) la LoRA 2

| | Base | LoRA 2 (due run) |
|---|---|---|
| Primi tentativi che esauriscono il budget di ragionamento | 20 su 20 | 39 su 40 |
| Primi tentativi Rust che compilano | 2 su 12 | 1 su 24 |
| Secondi tentativi risolti | 4 su 17 (24%) | 11 su 38 (29%) |
| … di cui con ragionamento corto (< 25 000 caratteri) | 2 su 9 | 9 su 24 |
| Secondi tentativi Rust che compilano | 2 su 11 | 9 su 24 |

- **Primo tentativo: nessun effetto.** Il modello ragiona fino al limite come prima. I dati della LoRA 2 hanno un ragionamento
  mediano di 3500 caratteri, ma vengono da task Exercism più facili di questi: su task difficili il modello non ha imparato a
  chiudere prima.
- **Correzione: un effetto piccolo ma nella direzione giusta.** Con l'errore dei test davanti la LoRA 2 ragiona meno, compila
  più spesso (9 su 24 contro 2 su 11) e risolve un po' di più. È coerente con i dati: 18 dei 30 esempi nuovi erano correzioni.
- **Rust: stessi errori.** Tolti i `derive`, restano tipi sbagliati (E0308), metodi dei trait inventati (`bit_or` invece di
  `bitor`, E0407), prestiti mutabili doppi (E0499) e closure che spostano valori (E0507). Sono gli stessi errori della LoRA 1.

## 4. Decisione

1. **Prima misurare bene.** Gira ora [`rust-fix.sh`](../results/phase4/lora2/rust-fix.sh): i 12 task Rust corretti, LoRA 2 e
   base alternati, 2 run ciascuno (circa 6 ore). I task non Rust non cambiano e restano valutati con le run sopra.
2. **Se con i task corretti la LoRA 2 batte il base**, la LoRA 3 parte dalla LoRA 2 con task Rust di addestramento nuovi, scritti
   sugli errori del §3 (trait degli operatori, prestiti, closure, `derive`). I 54 task Rust di addestramento sono già tutti usati.
3. **Se resta pari**, la ricetta va cambiata prima di aggiungere dati: il problema non sono i dati ma il fatto che il primo
   tentativo finisce sempre il budget. Le strade, in ordine: misurare anche con budget più alto (per vedere se il modello *sa*
   risolvere i task quando ha tempo); addestrare su soluzioni con ragionamento corto ma su task difficili quanto questi.

## 5. Obiettivo della LoRA 3: ragionare meno, con lo stesso risultato

Nei primi tentativi su questi task (base 20, LoRA 2 40) il modello scrive il primo blocco di codice già al **7%** del
ragionamento; il resto è soprattutto rileggere la specifica e ripensarci. In media per tentativo: **circa 70 segnali di dubbio**
("Actually" 2304 volte in tutto, "Hmm" 1494, "Wait" 1176, "Let me reconsider" 759) e **paragrafi ripetuti identici: 0,4 nel
base, 3,0 nella LoRA 2**. La LoRA 2 ha quindi un po' *aumentato* i giri a vuoto. Esempio reale (`rust-csv`): rilegge quattro
volte la stessa regola su `\r`, con quattro "Wait/Hmm/Actually" di fila, senza cambiare idea.

Come interviene la LoRA 3, valga o no la LoRA 2:

1. **Dati raccolti con un budget stretto.** Le soluzioni di addestramento vengono generate con un budget di ragionamento più
   basso (4000 token invece di 9000) e si tengono solo quelle che passano i test. Così il modello impara da ragionamenti che
   arrivano alla soluzione senza girare a vuoto, e il risultato resta verificato dai test.
2. **Filtro sui dubbi.** A parità di task si tiene la soluzione con meno segnali di dubbio e senza paragrafi ripetuti, non solo
   la più corta.
3. **Task difficili quanto `exam3`.** La LoRA 2 ha imparato a ragionare corto solo su task facili. I task Rust nuovi di
   addestramento devono avere specifiche precise come questi.
4. **Misura doppia.** Per ogni LoRA, oltre ai task risolti: caratteri di ragionamento, quota di primi tentativi che finiscono
   il budget, segnali di dubbio e paragrafi ripetuti. Una LoRA migliore risolve almeno quanto il base **ragionando meno**.

Se i dati del punto 1 risultano troppo pochi (il modello non risolve abbastanza task con 4000 token), il passo seguente è
accorciare ragionamenti lunghi ma corretti togliendo le riletture, e tenerli solo se la risposta finale passa ancora i test.

## 6. Stato (6 dic, mattina)

**Rust corretto, misura interrotta.** Sui 12 task Rust con gli stub corretti: base 3 su 12 (una run), LoRA 2 4 e 3 su 12
(due run, la seconda fermata a 11 task). Ancora pari. La misura è stata fermata per passare subito alla LoRA 3.

**LoRA 3 in corso**, dal modello base (non dalla LoRA 2: non ha vinto e ha aumentato le ripetizioni), senza i dati della
LoRA 2 (ragionamenti lunghi):

1. raccolta con budget 4000 token ([`collect.sh`](../results/phase4/lora3/collect.sh)): i 54 task Rust di addestramento
   (2 campioni), poi **15 task Rust nuovi** difficili quanto `exam3` (3 campioni), poi Python, JavaScript e Bash (1 campione);
2. dati con [`build_sft.py --concise`](../scripts/build_sft.py): niente risposte tagliate dal budget, niente paragrafi
   ripetuti, a parità di task la soluzione con meno dubbi;
3. addestramento con la ricetta delle LoRA 1 e 2, poi misura su `exam3` contro il base, alternati, 2 run ciascuno
   ([`train.sh`](../results/phase4/lora3/train.sh)); il confronto include le colonne di
   [`reasoning_stats.py`](../scripts/reasoning_stats.py) (budget, caratteri, dubbi, ripetizioni).

I 15 task nuovi sono in `bench/phase4/` (elenco in [`new-tasks.txt`](../results/phase4/lora3/new-tasks.txt)): frazioni,
buffer circolare, trie, date, coda di priorità, tokenizer, registro contabile, statistiche su iteratori, editor con
annulla/ripeti, percorsi su mappa, distributore automatico, indice di un testo (lifetime), retry con closure, valori di
configurazione annidati, vettore sparso. Ognuno ha i `derive` necessari nello stub e la specifica dice cosa serve ai test.

Limiti: 20 task e 1-2 run per modello; il confronto del primo tentativo è influenzato dal taglio del budget; il secondo
tentativo dipende da quanto sono chiari i messaggi dei test.

## 7. Risultato della LoRA 3 (7 dic)

Dati: 122 esempi da 104 task (Rust 53, JavaScript 39, Python 25, dai 15 task nuovi difficili solo **5**), ragionamento
mediano di 1665 caratteri. Misura su `exam3` con gli stub corretti, alternata al base, 2 run ciascuno
([`compare.md`](../results/phase4/lora3/compare.md)):

| run | risolti | pass@1 | budget esaurito | caratteri ragionamento | dubbi | ripetizioni |
|---|---|---|---|---|---|---|
| base a | 9 | 4 | 100% | 31.745 | 65,5 | 4,8 |
| base b | 10 | 5 | 100% | 31.756 | 64,1 | 0,9 |
| LoRA 3 a | 8 | 3 | 100% | 31.427 | 60,1 | 1,2 |
| LoRA 3 b | 11 | 2 | 100% | 31.923 | 62,8 | 2,4 |

- **Task risolti: uguali** (9,5 in media per entrambi). Primo tentativo un po' peggiore (2,5 contro 4,5), dentro il rumore
  di 20 task.
- **L'obiettivo non è raggiunto:** su questi task la LoRA 3 ragiona esattamente quanto il base. Tutti i primi tentativi
  esauriscono ancora il budget di 9000 token; i segnali di dubbio calano solo del 5% circa.
- Perché: gli esempi corti e puliti vengono quasi tutti da task **facili**, dove il base ragiona già poco. La loss di
  addestramento è partita da 0,16 ed è finita a 0,03: il modello scriveva già quasi esattamente quel testo, quindi c'era poco
  da imparare. Sui task difficili il base quasi non passa mai al primo tentativo entro 4000 token, quindi nei dati mancano
  quasi del tutto esempi di *ragionamento corto su un task difficile*, cioè proprio il comportamento che vogliamo.
- Il base ora risolve 9-10 task invece di 7: è la correzione degli stub Rust (§2), non un cambiamento del modello.

Passo successivo (non avviato): il piano di riserva del §5. Prendere ragionamenti lunghi ma corretti su task difficili,
togliere riletture e ripensamenti, e tenerli solo se la risposta finale passa ancora i test. Così nei dati ci sono task
difficili risolti con un ragionamento corto.

