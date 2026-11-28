# Weight-space programming su Ornith, con Claude Opus 5.5 come "programmatore dei pesi"

🇬🇧 [English](weight-space-programming.md) · 🇮🇹 Italiano

Analisi scritta da **Claude Opus 5.5** (Anthropic) per questo progetto, novembre 2026.
Domanda: il metodo dell'articolo *Sparks of Weight-Space Programming* può togliere l'overthinking a
Ornith 1.5 35B-A3B se al posto di GPT-6 Astra il "programmatore" è Opus 5.5?

**Risposta breve:** vale la pena provarlo, come **fase 3**, dopo la fase 2. Ci sono buone ragioni per cui potrebbe
funzionare: stessa famiglia architetturale, un difetto di "comportamento" e non di capacità, strumenti già presenti
in llama.cpp. Ci sono anche ragioni concrete per cui potrebbe non funzionare o funzionare meno: un MoE 44 volte più
grande, un difetto diverso e più sottile del loop del Qwen, valutazioni che costano ore invece di secondi.
Il piano proposto parte dal gradino reversibile (control vector a runtime) e tocca i pesi solo se c'è un segnale chiaro.

---

## 1. Cosa dice l'articolo

- **Fonte:** Rikiya Takehi, Jayden Teoh, Alex Zhang, Omar Khattab (MIT CSAIL), *Sparks of Weight-Space Programming:
  LLMs can natively read & write neural network weights*, blog post del 2 novembre 2026, con addendum del 12 novembre.
  <https://rikiyat.github.io/blog/weight-space-programming/>
- **Stato:** non è un articolo peer-reviewed; gli autori lo presentano come "risultati molto iniziali". Pubblicano però
  tutti i log (<https://github.com/RikiyaT/lm_understand-logs>) e il modello modificato
  (<https://huggingface.co/RikiyaT/Qwen3.5-0.8B-weight-space-programming>). L'addendum cita replicazioni esterne che
  **non abbiamo verificato**.
- **Idea:** "treating the weights as a program to be read and written". Un LLM legge i pesi di una rete per capire
  cosa calcola e li modifica direttamente per cambiarne il comportamento. Gli autori precisano che non è un metodo
  specifico ma una capacità del modello: l'LLM fa da traduttore tra linguaggio naturale e pesi.

### Il risultato che ci interessa: i loop di Qwen3.5-0.8B

Qwen3.5-0.8B con il ragionamento attivo va spesso in loop: il 93% delle risposte arrivava al limite di 32.768 token.
Astra ha ricevuto un kernel Python con i pesi caricati, **senza GPU, senza gradienti e senza training**, problemi di
pratica (GSM8K e MATH, set di training) e un budget di *forward pass*. Ogni forward pass significa far rispondere il
modello a un massimo di 512 problemi o fargli leggere fino a 1.024 testi.

Cosa ha trovato e fatto: ha ricondotto il loop a **una direzione scritta dagli MLP dei layer 15 e 19** e l'ha
sottratta da 64 colonne di uscita in ciascuno dei due layer: 131.072 pesi, lo 0,016% del modello.

| Qwen3.5-0.8B | MATH-500 | GSM8K | IFEval | Risposte al limite |
|---|---|---|---|---|
| Originale | 7,9% | 13,8% | 21,0% | 93,0% |
| Modificato, 10 forward pass | 12,3% | 25,7% | 49,0% | 87,2% |
| Modificato, 25 forward pass | 14,1% | 25,1% | 39,9% | 86,4% |
| Modificato, 50 forward pass | **48,1%** | **67,1%** | **62,3%** | **33,1%** |

Il controllo negativo è importante quanto il risultato. Su Gemma 3 270M, che non ha il difetto dei loop, le modifiche
non hanno migliorato niente (MATH-500 da 6,8% a 7,0–7,7%). La frase chiave degli autori: modificare i pesi può
**togliere un ostacolo che nascondeva una capacità, ma non aggiungere una capacità che il modello non ha**.

---

## 2. Perché è rilevante per Ornith

1. **Stessa famiglia.** Il GGUF di Ornith dichiara l'architettura `qwen35moe`: è la versione Mixture-of-Experts della
   stessa famiglia di Qwen3.5, con la stessa attenzione ibrida (DeltaNet lineare e un layer di attenzione piena ogni 4).
   Un meccanismo trovato su Qwen3.5 ha più probabilità di esistere anche qui che su un modello di un'altra famiglia.
2. **Un difetto dello stesso tipo.** La fase 1 ha mostrato che il problema principale di Ornith è "non sapere quando
   fermarsi": 11 tentativi su 28 sono finiti al limite di 24.000 token senza codice. È esattamente il tipo di ostacolo
   che, secondo l'articolo, una modifica dei pesi può togliere.
3. **Evidenza indipendente.** L'idea che un comportamento sia governato da poche direzioni nello spazio delle
   attivazioni non nasce con questo articolo. Arditi et al. (2024) hanno mostrato che il rifiuto nei modelli chat è
   mediato da una singola direzione. Lavori del 2025 come ThinkEdit e SEAL hanno controllato la lunghezza del
   ragionamento con direzioni o con modifiche a poche teste di attenzione.

---

## 3. Le differenze che contano

| | Qwen3.5-0.8B (articolo) | Ornith 1.5 35B-A3B (noi) |
|---|---|---|
| Parametri | 0,8 miliardi, denso | 35 miliardi, MoE: 256 esperti + 1 condiviso per layer, 8 attivi per token |
| Il difetto | Loop degenerati: 93% delle risposte al limite | Verifica eccessiva: 11/28 tentativi al limite; non loop puri, ~25% di righe ripetute |
| Dove sta l'MLP | Una matrice per layer | 257 matrici per layer, scelte da un router |
| Precisione | Pesi completi in un kernel Python | Q4_K_M su llama.cpp; gli originali BF16 pesano ~70 GB |
| Costo di un "forward pass" | Secondi o minuti | Ore: 28 token/s in generazione, ~250 token/s in lettura |
| Hardware | Non specificato per Astra | RTX 4060 8 GB, 32 GB RAM |

Le conseguenze sono tre:

- **Il difetto di Ornith è più sottile.** Nel Qwen il loop è inutile per definizione: toglierlo può solo aiutare.
  In Ornith la tendenza a ricontrollare è in parte **utile**: è probabilmente la stessa capacità che gli fa passare
  da 5 a 11 task con il feedback dei test. Togliere la direzione sbagliata potrebbe produrre risposte più corte e più sbagliate.
- **Nel MoE la direzione è scritta da molti esperti.** La proiezione che rimuove una direzione dal flusso residuo
  funziona anche qui, perché tutte le uscite (esperti, esperto condiviso, attenzione) scrivono nello stesso spazio
  a 2.048 dimensioni. Ma se va applicata a tutti i 257 esperti di un layer tocca ~270 milioni di pesi per layer,
  non 131 mila. Resta una modifica di rango 1 per matrice, quindi piccola in senso strutturale, ma non in numero di pesi.
- **Le valutazioni costano ore.** Con 50 forward pass da 512 problemi, il budget dell'articolo sarebbe per noi di
  settimane. Dobbiamo usare insiemi piccoli (20–40 problemi) e misure economiche dove possibile.

---

## 4. Opus 5.5 al posto di Astra: cosa significa davvero

"Leggere i pesi nativamente" su un modello da 35 miliardi non vuol dire leggere 35 miliardi di numeri: nessun LLM
può farlo, e anche nell'articolo, per il Qwen, Astra lavorava attraverso un kernel Python. Il ruolo realistico di
Opus 5.5 è quello di un **ricercatore che lavora con strumenti**:

- progetta gli insiemi di confronto (ragionamenti troncati contro ragionamenti brevi e riusciti, già raccolti nella fase 1);
- scrive ed esegue il codice di analisi: estrazione delle attivazioni, norme per layer, proiezioni, statistiche;
- legge i risultati, formula un'ipotesi su dove sta la direzione e decide la modifica;
- lancia le valutazioni e decide se tenere, cambiare o scartare la modifica.

Strumenti che esistono già sulla macchina:

| Strumento | A cosa serve |
|---|---|
| `llama-cvector-generator` | Calcola una direzione per layer da coppie di testi (media delle differenze o PCA). Usa solo la lettura del prompt: costa minuti, non ore. |
| `--control-vector-scaled <file> <scala>` + `--control-vector-layer-range` | Applica la direzione a runtime, senza toccare i pesi. Supportato per `qwen35moe` (`build_cvec`). |
| `llama-eval-callback` | Ispeziona i tensori intermedi durante l'inferenza. |
| `convert_hf_to_gguf.py`, `llama-imatrix`, `llama-quantize` | Dopo una modifica dei pesi BF16: riconversione e riquantizzazione in Q4_K_M. |
| `bench/run.py` | Valutazione finale, sempre sullo stesso benchmark. |

**Cosa non sappiamo:** l'articolo misura le capacità di Astra, non quelle di Opus 5.5. Non c'è nessun dato pubblico su
quanto Opus 5.5 sia bravo in questo compito specifico, quindi il risultato va considerato aperto. Il vantaggio di
questo progetto è che non serve fidarsi: ogni modifica si misura.

---

## 5. Perché potrebbe funzionare

1. **Il difetto è di comportamento, non di capacità.** Quando Ornith consegna, spesso è quasi giusto (per esempio
   7 test su 9 in alphametics). L'ostacolo è il "non consegnare", che è il caso in cui l'articolo ha avuto successo.
2. **Stessa famiglia del caso riuscito**, con la stessa attenzione ibrida e lo stesso stile di ragionamento.
3. **Il primo esperimento è quasi gratis.** Il control vector si calcola leggendo testi (circa 250 token/s), si applica
   con un flag e si toglie con un flag. Se non c'è segnale si perde poco.
4. **Abbiamo già i dati di contrasto.** I ragionamenti della fase 1 contengono sia tracce troncate per eccesso di
   verifica sia tracce brevi e riuscite (AIME: 2.000–8.000 token).
5. **Le direzioni "di lunghezza del ragionamento" sono documentate** su altri modelli (sezione 2, punto 3).

## 6. Perché potrebbe non funzionare

1. **La direzione potrebbe non esistere in forma semplice.** Il comportamento di Ornith somiglia a una strategia
   ("simula il codice, ricontrolla") appresa con il reinforcement learning, distribuita su molti esperti scelti dal
   router. Potrebbe non ridursi a una o due direzioni.
2. **Tagliare la verifica può peggiorare la qualità.** Meno token non significa più task risolti. Il criterio di
   successo deve essere pass@2, non la lunghezza.
3. **L'interazione con il router è imprevedibile.** Una modifica che cambia il flusso residuo cambia anche quali
   esperti vengono scelti nei layer successivi. Nel modello denso dell'articolo questo effetto non esiste.
4. **La quantizzazione può attenuare la modifica.** Si modificano i pesi BF16 e poi si torna a Q4_K_M. Una proiezione
   di rango 1 è sistematica e dovrebbe sopravvivere, ma va verificato confrontando il modello quantizzato con il control vector.
5. **Pochi forward pass.** Il salto grande dell'articolo arriva solo con 50 forward pass; con 10 e 25 i guadagni erano
   modesti. Noi potremo permetterci molte meno valutazioni complete.
6. **Il benchmark è piccolo.** Con 17 task un miglioramento vero di 1–2 task si confonde con il rumore. Serve anche un
   insieme dedicato all'overthinking (sezione 8).
7. **Non aggiunge capacità.** Se i task Rust falliscono anche per mancanza di competenza, nessuna modifica di questo tipo
   li risolverà. Quella parte resta compito delle fasi 4 e 5.
8. **Il risultato di partenza non è peer-reviewed.** L'articolo è serio e trasparente (log pubblici, controllo negativo),
   ma è un blog post di inizio novembre 2026.

---

## 7. Costo stimato su questa macchina

| Operazione | Stima |
|---|---|
| Calcolo di una direzione con `llama-cvector-generator` (~100 coppie di testi) | minuti |
| Valutazione rapida dell'overthinking (30 problemi, limite 8.000 token) | 1–2 ore |
| Benchmark completo da 17 task | 2,5–4 ore |
| Scaricare i pesi BF16 originali | ~70 GB di disco (ce ne sono ~346 liberi) |
| Proiezione sui pesi + riconversione + riquantizzazione con imatrix | poche ore, solo CPU, tensore per tensore (entra in 32 GB di RAM) |

---

## 8. Protocollo proposto

1. **Partire dalla fase 2.** Il confronto si fa contro la migliore configurazione di inferenza, non contro il baseline:
   se il budget di ragionamento risolve già il problema, la fase 3 deve fare meglio di quello.
2. **Insieme dedicato all'overthinking**, separato dal benchmark: circa 30 problemi brevi (MATH/GSM8K di training e
   piccoli esercizi di codice non presenti nel benchmark). Metriche: risposte al limite, lunghezza media del ragionamento, accuratezza.
3. **Coppie di contrasto** dai log della fase 1: frammenti di ragionamento nel momento in cui il modello "riparte da
   capo" contro frammenti in cui chiude e consegna.
4. **Control vector** con `llama-cvector-generator`; prova di scale (−0,25, −0,5, −1) e di intervalli di layer
   (centrali, finali, tutti).
5. **Controllo casuale:** un vettore casuale con la stessa norma. Se ottiene lo stesso effetto, la direzione non è
   specifica e il risultato non vale. È l'equivalente del controllo su Gemma nell'articolo.
6. **Benchmark completo** sulla migliore combinazione, almeno 2 run.
7. **Solo se il control vector batte la fase 2:** proiezione nei pesi BF16 (`W ← W − d·dᵀ·W`) sulle matrici di
   uscita dei layer scelti, poi riconversione in GGUF e riquantizzazione con la stessa imatrix, poi un nuovo benchmark.
   Il modello quantizzato deve riprodurre l'effetto del control vector.
8. **Si pubblica tutto in `results/`**, compresi i tentativi falliti.

**Criteri di stop:** nessun calo di pass@2 rispetto alla fase 2; nessuna regressione sui task di ragionamento;
riduzione dei troncamenti superiore alla differenza tra due run dello stesso modello.

---

## 9. Verdetto

Il metodo **può funzionare su Ornith** perché il difetto principale è proprio del tipo che l'articolo ha saputo
togliere, nella stessa famiglia di modelli, e perché llama.cpp offre già un modo reversibile ed economico per provarlo.

**Non è garantito**, e mi aspetto un effetto più piccolo che sul Qwen. Il difetto di Ornith è più sottile, la
verifica che vogliamo ridurre è in parte utile, il MoE rende la modifica meno localizzata e il nostro budget di
valutazioni è molto più basso.

Ordine consigliato: **fase 2 prima** (budget di ragionamento, KV-cache), poi **control vector**, e solo con un segnale
misurato la **modifica permanente dei pesi**. Se funziona, il risultato è un modello che consegna prima senza perdere
la velocità, che è proprio l'obiettivo del progetto.
