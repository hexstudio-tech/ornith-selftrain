# Fase 4, esperimento piccolo: si può insegnare a Ornith un po' di Rust?

🇬🇧 [English](PHASE4S.md) · 🇮🇹 Italiano

Stato: **concluso** (3 dic 2026). Il LoRA non fa danni e va un po' meglio in generale, ma **Rust non migliora**. Risultati nel §6,
errori e passo successivo in [PHASE4E.it.md](PHASE4E.it.md).

## In breve

Prima della raccolta su larga scala ([PHASE4.it.md](PHASE4.it.md) §8) si prova l'intero ciclo in piccolo:

1. il modello risolve **20 task nuovi** (11 Rust, 3 Bash, 2 Python, 2 JavaScript, 2 C);
2. su quelli che sbaglia gli si insegna la soluzione;
3. si addestra un LoRA su quei 20 task;
4. si misura sull'**esame**: i 17 task del benchmark più uno nuovo di Bash, mai usati per addestrare.

Tutto in locale finché è possibile (RTX 4060 8 GB, 32 GB di RAM).

## 1. Perché Rust

Nelle run della fase 2 con KV f16 e budget 6k e 12k, i due task Rust dell'esame sono falliti sempre: 16 tentativi, e
in **15 il codice non compila**. Parte degli errori è di mestiere, non di logica: in `rust-decimal` manca
`use std::ops::Add` (E0405); correggendo, in una run sparisce `Debug` dal tipo e gli errori diventano 43 (E0277). In
`rust-doubly-linked-list` ci sono errori di borrow checker, di tipi e di `unsafe`. Il compilatore li segnala in modo
oggettivo, quindi sono un buon bersaglio.

## 2. I task

**Addestramento** ([`tasks.txt`](../results/phase4/small/tasks.txt)), tutti da Exercism, validati:

| Lingua | Task | Perché |
|---|---|---|
| Rust (11) | circular-buffer, macros, xorcism, parallel-letter-frequency, sublist, robot-simulator, fizzy, simple-linked-list, paasio, clock, luhn-trait | trait, generici, operatori, ownership |
| Bash (3) | list-ops, rail-fence-cipher, satellite | lingua nuova nel progetto |
| Python (2) | satellite, rest-api | alberi e dati annidati |
| JavaScript (2) | simple-linked-list, connect | strutture dati |
| C (2) | linked-list, binary-search-tree | puntatori e memoria |

**Esame** (`bench/tasks/`, 18 task): i 17 di sempre più `bash-prune-snapshots`, scritto per questo progetto: uno
script che cancella i vecchi backup secondo una regola di conservazione, con 12 test. I totali storici delle fasi 1–3
restano su 17 task; il nuovo si riporta a parte.

Nessun esercizio dell'esame è nell'addestramento, in nessuna lingua. Alcuni sono però **vicini** (`simple-linked-list`
e `doubly-linked-list`): è voluto, perché si vuole vedere se l'abilità si trasferisce, ma va ricordato leggendo i
risultati.

## 3. Passi

| # | Passo | Dove | Stima | Stato |
|---|---|---|---|---|
| 1 | Modello base a budget **9k**: esame × 2 run, 20 task × 4 campioni ([`run.sh`](../results/phase4/small/run.sh)) | GPU locale | 11 h 44 min | ✅ |
| 2 | Insegnare i task mai risolti (sotto) | GPU locale | ~5 h | ✅ ([`teach.sh`](../results/phase4/small/teach.sh)) |
| 3 | Costruire i dati SFT con la regola di [PHASE4 §7.1](PHASE4.it.md) | CPU | secondi | ✅ 42 esempi da 17 task (`scripts/build_sft.py`) |
| 4 | Prova di fattibilità dell'addestramento in locale (§4) | GPU locale | 4 min a passo | ✅ ([`train.sh`](../results/phase4/small/train.sh)) |
| 5 | Addestrare il LoRA | GPU locale | 2 h | ✅ 33 passi |
| 6 | Esame × 2 run con il LoRA, stessa configurazione del passo 1 | GPU locale | 5 h 5 min | ✅ |

Il budget di 9k è una via di mezzo fra 6k e 12k e non era mai stato misurato: per questo il passo 1 rifà anche l'esame
con il modello base. Il confronto valido è solo 9k contro 9k.

**Come si insegna un task mai risolto** (passo 2), dal meno al più invasivo:

1. più giri di correzione con gli errori del compilatore o dei test, invece di uno solo;
2. se non basta, si mostra la soluzione di riferimento e il modello riscrive ragionamento e codice. Si tiene solo ciò
   che passa i test, e si addestra **senza** l'aiuto nel prompt ([PHASE4 §4.3](PHASE4.it.md)).

## 4. Addestrare in locale: cosa è realistico

In locale ci sono solo i GGUF quantizzati, che non vanno bene per addestrare un LoRA con gli strumenti standard.
Servono i pesi originali, pubblici su Hugging Face.

| Strada | Download | Pro | Contro |
|---|---|---|---|
| **A. 35B in locale, un layer alla volta** | 72 GB | è il modello che si usa davvero | i pesi originali si leggono dall'SSD un layer alla volta (~1,7 GB), due volte per passo: lento. Codice scritto (`scripts/train_lora_stream.py`), **funziona**: 3,2 GB di GPU con esempi fino a 12.055 token, accanto al server di tutti i giorni |
| **B. 9B in locale (QLoRA)** | 19 GB | strumenti standard | modello diverso: serve il suo riferimento sull'esame e il risultato non dice nulla di certo sul 35B. Con tracce lunghe 8 GB sono al limite |
| **C. 35B su GPU a noleggio** | 72 GB (sul server) | la più semplice | non è locale: solo se A e B falliscono, e solo dopo una decisione esplicita |

Ordine: A, poi B, poi C. Il passo 4 è il primo passo di A: se la perdita iniziale è assurda o la memoria non basta, si ferma.

`train_lora_stream.py` fa passare tutti gli esempi del gruppo da un layer prima di leggere il successivo, tiene in RAM ciò
che entra in ogni layer e poi torna indietro ricalcolando. Il LoRA (rango 16) tocca l'esperto condiviso di ogni layer e
le proiezioni dell'attenzione piena; gli esperti instradati e l'attenzione lineare restano fermi. `--self-check`
confronta i gradienti con quelli standard su un modello minuscolo. Per stare nella GPU gli esperti si calcolano a pezzi di 1.024
token e ogni layer torna indietro in due metà: prima gli esperti, che poi lasciano la GPU, e dopo l'attenzione.

## 5. Come si legge il risultato

Decisioni prese **prima** di vedere i numeri:

- **Segnale principale:** quanti tentativi Rust dell'esame **compilano** (nella fase 2: 1 su 16) e quanti passano.
- **Nessun danno:** il pass@2 sui 17 task non scende oltre la differenza fra le due run del modello base.
- **Non conta** come prova che il modello risolva i 20 task di addestramento: quelli li ha visti.

Limiti da tenere presenti:

- l'esame ha solo **2 task Rust e 1 Bash**. Passare da 0 a 1 può essere fortuna; per questo si guarda anche la
  compilazione. Se il segnale c'è, va confermato sugli 11 task Rust di `bench/heldout/`, anch'essi mai addestrati;
- 20 task sono pochi: ci si può aspettare meno errori ripetuti, non una conoscenza generale di Rust;
- gli esercizi Exercism sono pubblici e il modello potrebbe averli già visti.

**Se funziona:** si passa alla raccolta completa della fase 4. **Se non funziona:** si guarda se il LoRA ha almeno
imparato i 20 task. Se sì, servono più dati; se no, il problema è nell'addestramento.

## 6. Risultati (3 dic 2026)

**Task di addestramento, modello base** (4 campioni, 2 tentativi): 49 campioni risolti su 80.

| Lingua | 1° tentativo | Entro il 2° |
|---|---|---|
| Rust (11) | 21/44 | 30/44 |
| C (2) | 7/8 | 8/8 |
| Python (2) | 2/8 | 6/8 |
| JavaScript (2) | 2/8 | 5/8 |
| Bash (3) | 0/12 | 0/12 |

**Insegnamento.** Dei 5 task mai risolti, i giri di correzione ne hanno sbloccati 3 (`rail-fence-cipher`, `fizzy`, `xorcism`;
quest'ultimo senza un esempio utilizzabile). Mostrando la soluzione, gli altri due e `xorcism` passano 12 volte su 12, ma i
ragionamenti citano l'esempio da 18 a 94 volte: scartati tutti, come previsto. Restano **42 esempi da 17 task**.

**Addestramento.** 3 giri sui 42 esempi. Perdita media per giro: 0,132 → 0,109 → 0,096. Parte già bassa, perché sono quasi
tutte soluzioni che il modello sapeva scrivere.

**Esame (18 task, 17 storici più il Bash):**

| Configurazione | pass@1 | pass@2 | di cui sui 17 storici | Interventi del budget | Min/task |
|---|---|---|---|---|---|
| Base 9k, run a | 8 | 12 | 12 | 20/28 | 7,6 |
| Base 9k, run b | 7 | 9 | 9 | 19/29 | 8,2 |
| **LoRA, run a** | **9** | **13** | **13** | 16/27 | 7,0 |
| **LoRA, run b** | **9** | **13** | **13** | 18/27 | 9,9 |

Letti con i criteri del §5:

- **Rust, il segnale principale: nessun miglioramento.** Compila 1 tentativo su 8 (base: 1 su 8) e passano 0 prove su 4 (base: 1 su 4).
- **Nessun danno: rispettato.** 13 e 13 sui 17 storici, contro 12 e 9 della base.
- **In generale: un indizio, non una prova.** In totale 26 prove riuscite su 36 contro 21, ma la base migliore è a un solo task e le due
  run base distano 3. `javascript-alphametics` e `python-sgf-parsing` passano in entrambe le run con il LoRA e in nessuna base.
- `bash-prune-snapshots`, `python-forth` e `rust-doubly-linked-list` falliscono in tutte e quattro le run.

La run b del LoRA è stata più lenta (circa 23 token al secondo contro 31 della run a); la causa non è stata verificata.

Durante la prova un riavvio del PC ha interrotto la run a del LoRA fra il task 10 e l'11; è stata ripresa con `--resume`.
