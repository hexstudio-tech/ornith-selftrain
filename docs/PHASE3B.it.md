# Fase 3b — Togliere solo i ricontrolli inutili, nei pesi: ogni prova, perché, e cosa ha mostrato

🇬🇧 [English](PHASE3B.md) · 🇮🇹 Italiano

Stato: **chiusa, risultato negativo** (2 dic 2026). Una modifica dei pesi su 50 componenti del modello toglie un terzo
delle parole di esitazione ("Wait", "Actually", "Hmm"), ma il modello ricontrolla lo stesso numero di volte, con altre
parole ("Let me…"). Gli interventi del budget non calano e le run sono un po' più lente. Nessuna modifica entra nella
configurazione consigliata, che resta quella della fase 2. Contesto: [PHASE3.it.md](PHASE3.it.md) §8.

## In breve

La fase 3 ha mostrato che spingere il modello a "consegnare" **ovunque** costa accuratezza: molti ricontrolli servono.
La 3b prova una versione più mirata, sullo stile dell'articolo del MIT (*Sparks of Weight-Space Programming*): togliere
**nei pesi** solo la spinta a ricontrollare **dopo** che la soluzione è già completa, cioè i ricontrolli inutili per
costruzione.

I passaggi:

1. Etichettare in modo oggettivo i ricontrolli inutili nei vecchi ragionamenti (§1).
2. Cercare nelle attivazioni la direzione "ricontrollo inutile" e quali componenti del modello la scrivono (§2).
3. Togliere quella direzione dall'uscita dei 50 componenti principali, con un LoRA di rango 1 (§3).
4. Sonda rapida (stadio A, §4), poi il benchmark completo (stadio C, §5).

Lo stadio B (dev set) è stato saltato: la fase 3 aveva mostrato che con 21 problemi e una run per configurazione non
si vede una perdita di 2 problemi.

## 1. Etichettare i ricontrolli inutili (`scripts/mine_postsolution.py`)

Per ogni primo tentativo **riuscito** delle fasi 1–2 la soluzione finale è nota. Il **punto di completamento** è il
punto del ragionamento in cui la soluzione c'è già tutta:

- **codice:** l'ultima prima comparsa, nel ragionamento, delle righe dei file finali (righe di almeno 15 caratteri;
  il tentativo si usa solo se almeno il 60% di quelle righe compare nel ragionamento);
- **matematica:** la prima volta che il ragionamento scrive la risposta finale.

Dopo quel punto la soluzione non è più cambiata, quindi ogni ricontrollo lì è stato inutile *per quel tentativo*.
Conta solo il ragionamento spontaneo (il testo prima di "Time is up"). Nei tentativi riusciti, il ragionamento dopo il
punto di completamento è il **24%** del totale.

Ai bivi (gli a capo prima di un ricontrollo o di una consegna) sono stati raccolti 785 punti:

| Etichetta | Significato | Punti |
|---|---|---|
| `post_recheck` | ricontrollo dopo il completamento: inutile per costruzione | 220 |
| `pre_recheck` | ricontrollo prima del completamento: contiene tutti quelli utili | 220 |
| `post_deliver` | consegna dopo il completamento | 174 |
| `pre_deliver` | consegna prima del completamento | 171 |

## 2. Dove sta la spinta a ricontrollare (`scripts/act_dump.cpp`, `scripts/analyze_3b.py`)

`act_dump` (un piccolo programma sopra llama.cpp, senza ricompilarlo) salva, all'ultimo token di ogni punto, cosa
scrive ogni layer nello stream residuo: l'attenzione, l'esperto condiviso e ciascuno degli esperti scelti. L'analisi
usa una direzione per layer, stimata su task di addestramento e misurata su task tenuti da parte (AUC: 0,5 = caso).

| Domanda | AUC migliore |
|---|---|
| Ricontrolla o consegna? | 0,87 (layer 36) |
| Il modello "sa" che la soluzione è completa? | 0,78 (layer 20) |
| Dopo il completamento: ricontrolla o consegna? | 0,86 (layer 37) |
| Fra i ricontrolli: inutile o no? | 0,78 (layer 21) |

**Il dato che conta:** la direzione "ricontrollo inutile" e la direzione "ricontrollo qualsiasi" hanno coseno
**0,84–0,93** in tutti i layer. Il modello rappresenta il dubbio utile e quello inutile quasi nello stesso modo.
Il fatto che la soluzione sia completa è leggibile (0,78), ma debole.

**Chi scrive la direzione.** Al layer 39 la spinta verso il ricontrollo viene da circa 2.100 componenti, ma i primi 50
ne contengono il 79% (fra cui l'attenzione dei layer 35–39 e l'esperto condiviso del layer 39). Sono stati
preparati due insiemi da 50 componenti:

- **top-post:** quelli che spingono di più dopo il completamento. Contengono il 93% della spinta dopo, ma anche l'87%
  di quella prima: **non sono selettivi**.
- **top-selective:** quelli che spingono di più dopo rispetto a prima. Il 64% della spinta dopo e il 31% di quella
  prima: più selettivi ma meno potenti.

## 3. La modifica dei pesi (`scripts/make_edit_lora.py`)

Per ogni componente scelto, l'uscita viene privata della direzione u: `W' = W − u(uᵀW)` (l'ablazione direzionale
dell'articolo del MIT, qui per singolo componente). È una modifica di rango 1, quindi si scrive come **LoRA** e si
applica con `--lora-scaled ADAPTER.gguf:ALPHA` (1 = rimozione completa, 0,5 = metà) senza riscrivere i 22 GB del
modello. Controlli: gli stessi componenti con una **direzione casuale** (`randdir`) e **componenti casuali** con la
direzione vera (`random`). File in `results/phase3b/adapters/` (non nel repo, 186 MB: si rigenerano dai `spec-*.json`).

## 4. Stadio A — la sonda (1 dic, 18:02–19:43)

Su 240 punti tenuti da parte: la probabilità che il token successivo apra un'esitazione ("Wait", "Actually", "Hmm",
"Hold", "But"), prima e dopo il completamento, più la perplessità. Script: [`stageA.sh`](../results/phase3b/stageA.sh).

| Configurazione | P(esitazione) dopo | P(esitazione) prima | dopo / prima | Perplessità |
|---|---|---|---|---|
| Base | 0,314 | 0,341 | 0,92 | 1,951 |
| **top-post L39, α 1** | **0,123** | 0,146 | 0,84 | 1,973 |
| top-selective L39, α 1 | 0,249 | 0,263 | 0,95 | 1,978 |
| top-selective L39, α 2 | 0,197 | 0,175 | 1,13 | 2,064 |
| top-selective L27, α 1 | 0,365 | 0,396 | 0,92 | 1,955 |
| Componenti casuali, L39 | 0,310 | 0,346 | 0,90 | 1,954 |
| Direzione casuale, L39 | 0,320 | 0,348 | 0,92 | 1,953 |

- **top-post L39** è di gran lunga il più forte (esitazione dopo il completamento −61%) e i due controlli casuali non
  fanno nulla: l'effetto è specifico.
- **Ma nessuna modifica è selettiva.** L'esitazione cala quasi altrettanto *prima* del completamento, dove stanno i
  ricontrolli utili. La versione "selettiva" non lo è più della base (0,95 contro 0,92). È la conseguenza del coseno
  0,84–0,93 del §2.
- La perplessità sale di poco (+1%), tranne con α 2 (+6%).

Al benchmark è passato top-post L39, l'unico con un effetto abbastanza grande da poter misurare, a forza 0,5 e 1.

## 5. Stadio C — il benchmark (1 dic 19:44 → 2 dic 08:58)

Configurazione della fase 2 (KV f16, temp 0,6, budget 12k) più il LoRA. Due run per forza, una per il controllo con
componenti casuali. Script: [`stageC.sh`](../results/phase3b/stageC.sh). Run grezze:
`results/Ornith-fast__p3b-*/`.

| Configurazione | Run | pass@1 | pass@2 | Interventi del budget | Ragionamento medio (caratteri) | Min/task |
|---|---|---|---|---|---|---|
| *Fase 2, nessuna modifica* | 2 | 9 · 9 | 12 · 12 | 68% · 60% | 34.175 · 32.834 | 8,5 · 7,9 |
| top-post L39, α 0,5 | 2 | 6 · 8 | 12 · 12 | 57% · 58% | 30.188 · 28.801 | 9,5 · 9,1 |
| top-post L39, α 1 | 2 | 8 · 10 | 11 · 12 | 58% · 67% | 30.313 · 32.566 | 8,8 · 8,7 |
| Componenti casuali, α 1 | 1 | 8 | 10 | 54% | 28.673 | 10,5 |

1. **Gli interventi del budget non calano.** 57–67% contro 60–68% della fase 2: la differenza sta dentro il rumore
   fra due run identiche. Il criterio della fase 3 non è soddisfatto.
2. **L'accuratezza più o meno tiene.** pass@2 11–12; pass@1 in media 7 a α 0,5 e 9 a α 1. I task cambiano qua e là
   (per esempio `python-forth`, mai risolto in fase 2, è risolto una volta a α 1), ma senza una tendenza: è rumore.
   Ragionamento e front-end restano 3/3 e 5/5 in ogni run; Rust resta 0/2.
3. **Le run sono più lente**, da 8,2 a 8,7–9,5 minuti per task, anche se il ragionamento è più corto del 5–12%. Anche
   il controllo casuale è lento (10,5), quindi il costo viene probabilmente dall'applicare un LoRA a un modello MoE in
   llama.cpp, non dalla modifica in sé. Fondere il LoRA nei pesi lo eliminerebbe, ma non avrebbe senso farlo per una
   modifica che non dà guadagni.

**Perché la sonda prometteva e il benchmark no.** Contando le parole con cui si aprono i paragrafi nel ragionamento
spontaneo (prima di "Time is up"):

| Configurazione | Paragrafi | Aperti da un'esitazione | Esitazioni ogni 10.000 caratteri | Aperti da "Let…" |
|---|---|---|---|---|
| Fase 2 | 9.689 | 27,3% | 15,8 | 15,9% |
| α 0,5 | 9.205 | 22,4% | 12,9 | 17,6% |
| α 1 | 9.179 | 17,7% | 10,4 | 18,9% |
| Componenti casuali | 4.536 (1 run) | 25,5% | 15,5 | 17,3% |

La modifica fa esattamente quello che la sonda misurava: a α 1 i paragrafi aperti da "Wait / Actually / Hmm / Hold /
But" scendono di un terzo. Ma il numero di paragrafi resta lo stesso e crescono quelli che cominciano con "Let me
check…". **La modifica ha tolto le parole del dubbio, non il dubbio.** Il modello ricontrolla altrettanto e lo dice
in un altro modo. La sonda guardava solo il token successivo, quindi non poteva vederlo.

## 6. Conclusione

- La 3b conferma la fase 3 da un'altra strada. Nelle attivazioni di Ornith il dubbio inutile e quello utile sono
  quasi la stessa cosa (coseno 0,84–0,93), e una modifica nei pesi non riesce a separarli: o li tocca tutti e due, o
  cambia solo le parole.
- È il contrario del caso del MIT: lì un modello piccolo aveva un difetto concentrato (i loop) da togliere; qui il
  "quando fermarsi" è una decisione distribuita, che dipende dal contenuto del ragionamento.
- **Nessuna modifica si adotta.** La configurazione consigliata resta quella della fase 2.
- **Lezioni di metodo.** Una sonda sul token successivo misura le parole, non il comportamento: va confermata su
  generazioni complete. Il controllo con componenti casuali è servito anche per i tempi, perché ha mostrato che il
  rallentamento viene dal LoRA e non dalla direzione.

Il "quando fermarsi" si impara dagli esempi: è la strada della [fase 4](PHASE4.it.md). Il punto di completamento
calcolato qui (§1) diventa lì la regola per tagliare le tracce di addestramento (§4.1 e §7.1).
