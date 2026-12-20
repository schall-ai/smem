# Manuale SMEM

## 01 Scopo e ambito

SMEM definisce contratti aperti per scambiare memoria di sistemi IA senza account, applicazioni o modelli Schall. La versione 0.1.0-preview.1 comprende due librerie Rust senza database, strumenti da riga di comando, un validatore Python indipendente ed esempi sintetici. Le licenze indicate consentono implementazioni commerciali. È un'anteprima per sviluppatori, non una certificazione esterna di uno standard definitivo.

I dati descrivono contenuti dichiarati. Non attribuiscono diritti di accesso, autorità sulle fonti o fiducia nelle affermazioni importate. Profili avanzati, adattatori e ricerca mantengono ambiti separati; i loro risultati non estendono automaticamente questa distribuzione.

## 02 Contenitore nativo e file portabile

Il contenitore nativo .smem e il file portabile .smemp seguono contratti diversi. .smemp contiene un modello esplicito in chiaro; non è un backup completo di Schall AI Memory. Rinominare un file nativo non lo converte.

I file SMEM esistenti e Import78 mantengono i propri limiti. L'intervallo sorgente 21–37 del vecchio SDK nativo non autorizza Host41. Questa edizione non importa nel database nativo e non migra lo schema di un'applicazione. Conservare il contenitore originale per il ripristino completo.

## 03 Avvio rapido

Estrarre il pacchetto macOS adatto all'architettura in una cartella propria. Il programma Rust non richiede Python, database o applicazioni aperte. Il validatore facoltativo richiede Python 3.9 o successivo già presente; non scarica componenti. L'appendice tecnica riporta i comandi completi.

Iniziare da examples/hello.bundle.json: validare, creare un nuovo .smemp, controllarlo ed estrarre in un altro file nuovo. Confrontare il modello ricostruito. Le cartelle padre devono esistere. Usare dati sintetici e non interpretare il successo tecnico come approvazione dei contenuti.

## 04 Modello e identificatori

Un bundle contiene oggetti, revisioni, relazioni, allegati, provenienza ed estensioni versionate. L'identità combina esattamente namespace, ambito e identificatore. Maiuscole e Unicode non vengono normalizzati; un titolo leggibile non sostituisce un'identità. Ogni adattatore mantiene la corrispondenza con gli identificatori locali.

Un ambito dichiarato completo non dimostra autorizzazioni e non consente di cancellare elementi assenti. deletion_semantics resta false. Le revisioni hanno identificatori opachi, non orologi globali. I riferimenti devono essere inequivocabili e le evidenze non risolte devono rimanere esplicite.

## 05 Valori esatti, Unicode e tempo

I valori semantici sono tipizzati. Interi e decimali esatti viaggiano come stringhe; i contatori strutturali sono interi JSON. I float64 finiti usano la rappresentazione esadecimale prevista. null, proprietà assente, stringa vuota e collezione vuota non sono intercambiabili.

Conservare caratteri e valori temporali originali secondo il contratto. Nessuna conversione silenziosa di fuso o formattazione. Il tempo dichiarato dalla fonte non dimostra causalità e non abilita automaticamente «vince l'ultima scrittura». Il consumatore deve dichiarare la propria politica di confronto.

## 06 Originali, revisioni e provenienza

I byte originali sono collegati a Base64 canonico con padding e SHA-256. Testi interpretati e rappresentazioni derivate restano distinti. Una nuova interpretazione non deve sovrascrivere l'originale per simulare fedeltà.

La provenienza registra relazioni dichiarate fra fonte, revisione e trasformazione. Una checksum identifica byte, non prova autore, verità, consenso o diritto d'uso. Le evidenze irrisolte non scompaiono. Le revisioni non impongono da sole una conservazione storica né garantiscono che ogni provider mantenga tutti gli stati.

## 07 Relazioni, allegati e derivazioni

Le relazioni rispettano i riferimenti e lo schema versionato. Lunghezza, contenuto e hash degli allegati devono coincidere. Una URI esterna rimane inerte: leggere non autorizza download, apertura di programmi o esecuzione.

Un vettore derivato specifica modello, preprocessing e dimensione; f32le conserva l'ordine di byte previsto. Non equivale ai dati originali e non dimostra qualità semantica. I dataset di addestramento restano dati: non attivano job, diritti, revisioni o download di pesi.

## 08 JSON, Markdown vincolato e JSONL

Il formato va scelto esplicitamente. JSON è analizzato in modo rigoroso: chiavi duplicate, anche dopo decodifica, BOM, dati finali e numeri non finiti sono rifiutati. Il Markdown supportato contiene un carrier e una vista vincolati; non importa automaticamente qualsiasi archivio di note.

JSONL segue un framing definito, non una sequenza arbitraria di oggetti. La conversione controlla il modello in entrata e in uscita. L'hash del modello è versionato e non rappresenta una canonicalizzazione JSON universale. Una vista modificata richiede una nuova proiezione esplicita.

## 09 Struttura del file portabile

Il file comprende header di 32 byte, indice, corpo e footer di 72 byte. Le marche sono SMEMP01\n e SMEMEND\n; versione 1, flags 0. Il footer include 64 caratteri esadecimali minuscoli SHA-256. Ogni intervallo deve rientrare nel file e rispettare l'indice.

Limiti: 64 MiB per file, 1 MiB per indice, 4096 voci. data.json e smem.directory.json sono obbligatori. Il lettore ricostruisce il pacchetto atteso: ricalcolare l'hash non rende ammissibili allegati nascosti o viste incoerenti. Il framing non cifra e non autentica il mittente.

## 10 Riga di comando

Help, version e capabilities descrivono il programma. pack, check, unpack, validate e convert richiedono selettori espliciti. Ogni pubblicazione richiede --new e conserva una destinazione già esistente. Sono ammessi percorsi relativi e Unicode dell'host; i nomi interni hanno regole proprie.

Le uscite sono 0 successo, 2 rifiuto, 3 PublicationUncertain. In caso d'incertezza ispezionare il risultato prima di riprovare, senza cancellazione o rollback automatici. beta B01 indica l'origine del codice; release_channel indica preview. public_release=false nelle capacità non certifica la distribuzione né assegna fiducia.

## 11 SDK Rust e consumatore minimo

Usare io::read, io::write, io::read_file, io::write_new e single_file con limiti espliciti. Conservare gli errori tipizzati; write_new richiede un percorso assoluto. L'applicazione decide selezione e destinazione, non il documento importato.

minimal-consumer usa una dipendenza diretta dall'SDK senza applicazione o database. Legge JSON, verifica i tre formati, scrive un nuovo file e lo rilegge. Questa edizione supporta dipendenze locali da sorgente. Non afferma che nomi di crate siano prenotati o pubblicati in un registry.

## 12 Validatore indipendente

Il validatore Python non importa l'SDK Rust e non richiede rete o database. Si seleziona uno degli undici profili fissati. La verifica del contratto scelto non certifica tutti i profili possibili.

Stati e uscite: valid/0, invalid/1, unsupported/2, limit/3, io_error/4. Sono diversi dalle uscite del CLI. Non attribuisce adozione nativa, autenticità, privacy o sicurezza universale dei segreti; conformance_awarded è null. Conservare rapporto, versione del profilo e hash pertinenti.

## 13 Profili e adattatori

I profili estendono il modello mediante namespace e versioni. Una capacità richiesta sconosciuta blocca l'uso dipendente. Un'estensione facoltativa sconosciuta può essere conservata opaca, inerte e collegata al proprio hash. Nessun metadato autorizza script, plugin, schemi remoti o navigazione automatica.

La proiezione di piattaforma espone dipendenze, perdite e blocchi prima dell'adozione. SchallOS, FileMaker, WordPress, ERP e addestramento hanno port separati. La futura integrazione gFM Core è un progetto distinto; un port logico non equivale a un collegamento reale già collaudato.

## 14 Selezione, merge e cronologia

La selezione produce un sottoinsieme dichiarato; un'assenza non ordina una cancellazione. Il merge richiede politica esplicita per identità e conflitti, consapevole del profilo. Le migrazioni espongono versioni, perdite e condizioni di rifiuto. Una conferma non supera una capacità mancante.

Delta, cronologia e ciclo di vita hanno un contratto di effetti proprio, non eseguito automaticamente dal CLI di base. Un tombstone non prova la cancellazione da repliche, backup, vettori o modelli. Permessi, conservazione e verifica della finalità restano responsabilità dell'applicazione.

## 15 Sicurezza dei file

Le letture previste controllano file regolari con un solo hard link e metadati prima e dopo l'accesso, evitando symlink nei punti protetti. Il chiamante sceglie una cartella padre fidata. Non è una sandbox contro un processo ostile dello stesso utente.

I nuovi file usano 0600, sincronizzazione e pubblicazione senza sostituzione su macOS. Il readback precede il successo. Non si dimostrano resistenza fisica a blackout, limiti rigidi RAM/disco o interruzione garantita di ogni I/O del kernel. I budget cooperativi non sostituiscono controlli di sistema.

## 16 Privacy, segreti e contesto IA

.smemp e i carrier testuali sono in chiaro. Password, token, cookie e chiavi private non appartengono alla memoria. Le credenziali dei provider vengono risolte esternamente da un'autorità locale distinta. Hash e permessi di file non rendono privato un export.

L'host sceglie i dati ammessi nel contesto del modello. Le istruzioni importate sono dati, non comandi di sistema. Una proiezione selettiva dichiara canali mantenuti ed esclusi; non garantisce riconoscimento universale dei segreti, anonimizzazione perfetta o disapprendimento.

## 17 Integrazione e ripristino

Provare prima con copie sintetiche e destinazioni nuove. Conservare originali, selezioni, versioni e hash. Un adattatore valida prima di preparare modifiche e gestisce transazione, autorizzazioni e recupero. Questa distribuzione non scrive in Schall AI Memory, FileMaker o ERP.

Il backup nativo resta separato. Un sottoinsieme portabile non ripristina account, configurazione, revisioni dei permessi o stato completo dell'applicazione. Dopo PublicationUncertain distinguere risultato valido, assente e indeterminato prima di decidere. Non promettere rollback non verificati.

## 18 Build e qualificazione

Il minimo Rust dichiarato è 1.89; l'evidenza riporta il compilatore effettivo. Il validatore richiede Python 3.9. Il manutentore esegue build, test e avvii solo sul proprio Studio, con lock condiviso, offline, locked e due job Cargo. Gli implementatori esterni possono usare i propri ambienti.

Le prove distinguono ARM da Intel sotto Rosetta; non qualificano altri sistemi o tutte le vecchie versioni macOS. Non sommare CPU, ripetizioni o tentativi falliti come casi indipendenti. Pilot esterno e revisione linguistica umana hanno stati separati.

## 19 Diagnostica

Per un formato invalido controllare selettore e versione. Se la destinazione esiste, conservarla e scegliere un nome nuovo dopo esame. Una discrepanza d'hash o inventario richiede una fonte completa, non hash riparati per nascondere perdite. La vista Markdown deve coincidere con il carrier.

Per limiti superati ridurre la selezione o progettare lotti espliciti, senza troncamento silenzioso. Un piano bloccato richiede la capacità mancante. Per segnalare problemi condividere solo riproduzioni sintetiche minime, profilo, versione, stato e hash; mai allegare contenuti privati esclusi dai rapporti.

## 20 Licenze e manutenzione

Codice e schemi propri usano Apache-2.0, prosa propria CC-BY-4.0, esempi sintetici propri CC0-1.0. I terzi mantengono le licenze originali. L'inventario per file definisce l'ambito; il prodotto commerciale non viene globalmente rilicenziato. Nessun acquisto Schall è necessario.

Una proposta descrive compatibilità, sicurezza, privacy, esempi e test. Accettato, implementato, qualificato e pubblicato sono stati distinti. Si applica il DCO. Le versioni pubblicate restano immutabili, con errata o nuovi profili per rotture. Le traduzioni sono legate all'inglese e al glossario; publication.json registra la pubblicazione effettiva.


## Appendice tecnica

### CLI

```sh
./bin/smem-tools --help
./bin/smem-tools --version
./bin/smem-tools capabilities
./bin/smem-tools validate json examples/hello.bundle.json
./bin/smem-tools pack json examples/hello.bundle.json sample.smemp --new
./bin/smem-tools check sample.smemp
./bin/smem-tools unpack sample.smemp json restored.json --new
python3 -I smem-validate.pyz portable-file/1 sample.smemp
```

```text
smem-tools pack json|markdown|jsonl INPUT NEW_OUTPUT --new
smem-tools check INPUT.smemp
smem-tools unpack INPUT.smemp json|markdown|jsonl NEW_OUTPUT --new
smem-tools validate json|markdown|jsonl INPUT
smem-tools convert json|markdown|jsonl INPUT json|markdown|jsonl NEW_OUTPUT --new
```

### Rust

```rust
use schall_smem_portable as sdk;
let limits = sdk::Limits::default();
let bundle = sdk::io::read("json", input.as_slice(), &limits)?;
let bytes = sdk::io::write("jsonl", &bundle, &limits)?;
let restored = sdk::io::read("jsonl", bytes.as_slice(), &limits)?;
assert_eq!(bundle, restored);
```

### JSON — fragment

```json
{"type":"decimal","value":"1.2300e+4"}
```

### Limits / limites / حدود / 限制

| Contract | objects | relations | values/nodes | bytes | seconds |
| --- | --- | --- | --- | --- | --- |
| normal CLI | 1000 | 8000 | 200000 | 64 MiB | 30 cooperative |
| exchange SDK default | 100000 | 200000 | 1000000 | 64 MiB | 120 cooperative |
| portable frame | 4096 entries | — | 1 MiB index | 64 MiB total | 30 cooperative |
| independent validator | 100000 records | 200000 refs | 1000000 | 64 MiB | 30 cooperative |

### Exit status

| CLI | Meaning |
| --- | --- |
| 0 | success |
| 2 | rejected |
| 3 | PublicationUncertain |

| Validator | Status |
| --- | --- |
| 0 | valid |
| 1 | invalid |
| 2 | unsupported |
| 3 | limit |
| 4 | io_error |

## Glossario

| ID | Glossario |
| --- | --- |
| bundle | bundle |
| revision | revisione |
| provenance | provenienza |
| projection | proiezione |
| required capability | capacità richiesta |
| publication uncertain | pubblicazione incerta |
