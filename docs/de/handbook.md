# SMEM — Entwicklerhandbuch

Ausgabe 0.1.0-preview.1. Für normative Profildefinitionen ist Englisch maßgeblich. Dieses Handbuch beschreibt die tatsächliche portable Implementierung und ihre Grenzen. Alle Sprachfassungen haben dieselbe Kapitelstruktur. Eine menschliche Sprachzertifizierung wird nicht behauptet. Eine neue Softwareversion ändert keine bestehende Dateiversion.

## 01 Zweck und Umfang

SMEM ist ein anwendungsunabhängiges Austauschmodell für dauerhaftes Gedächtnis. Ein Paket kann Originalbytes, exakte typisierte Werte, Revisionen, Beziehungen, Provenienz, Anlagen und modellbezogene Ableitungen erhalten. Zum Lesen werden weder Schall AI Memory noch FileMaker, ein Modellserver, ein Konto oder ein Lizenzserver benötigt. Auch kommerzielle Anwendungen dürfen die veröffentlichten Profile unter den jeweils geltenden offenen Lizenzen implementieren.

Diese Entwicklervorschau enthält zwei Rust-Bibliotheken, eine normale portable CLI, einen unabhängigen Python-Validator auf Standardbibliotheksbasis, synthetische Konformitätsfälle und einen Beispielconsumer. Die Drahtkennungen bleiben exchange/1, directory/1 und portable/1. Weitergehende Plattform-, Provider- und Lifecyclefunktionen besitzen eigene begrenzte Verträge. Ein implementiertes optionales Profil erteilt keine Schreibrechte in einer Anwendung. Die Ausgabe ist eine Vorschau und keine Zertifizierung einer externen Normungsorganisation.

## 02 Die richtige Dateiart wählen

Ein nativer verschlüsselter .smem-Container und ein portabler .smemp-Snapshot sind unterschiedliche Darstellungen. Native SMEMV1, Hülle1, Kryptoprofil1 und Manifest1 behalten ihre bisherigen Verträge. Der native SDK-Quellbereich21–37 schließt ein neueres Hostschema der Anwendung nicht automatisch ein. Import78 bleibt kompatibel; dieses Toolkit übernimmt weder Kandidaten in einen nativen Store noch verändert es dessen Schutzgrenzen.

Der portable Snapshot ist Klartext. Der Dateiname wählt niemals automatisch einen Reader. Format ausdrücklich auswählen und die gesamte Eingabe prüfen. Eine native Datei wird vom portablen Reader abgewiesen, nicht als Dokument umgedeutet. Verschlüsselte native Sicherungen und Recoverydaten getrennt aufbewahren. Ein selektiver portabler Export ist keine vollständige native Sicherung.

## 03 Schnellstart und Voraussetzungen

Das Binärarchiv für die ausgewiesene Architektur in ein neues Verzeichnis entpacken und sein Dateimanifest vor dem Start der Beispiele prüfen. Die erste Qualifikation umfasst macOS ARM64 und x86_64 unter Rosetta auf dem Studio des Betreibers. Daraus folgt keine Linux-, Windows- oder physische Intel-Abnahme. Unabhängige Entwickler können selbst bauen und testen; das Format setzt keinen Schall-Rechner voraus.

Die CLI braucht kein Python. Für den separaten Validator muss Python3.9 oder neuer bereits vorhanden sein. Kein Werkzeug lädt ein Modell oder installiert eine Laufzeit. Die gemeinsamen Schnellstartbefehle in einem neuen Arbeitsverzeichnis ausführen; sample.smemp und restored.json dürfen noch nicht existieren. Beim Quellbau den Programmpfad durch den qualifizierten Cargo-Ausgabepfad ersetzen. Nicht zuerst an der einzigen vorhandenen Kopie eines echten Gedächtnisses testen.

## 04 Kernmodell und stabile Identität

Ein Bundle nennt Format, Version, erforderliche Fähigkeiten, Scopes, Objekte, Relationen, Anlagen, Embeddings und Erweiterungen. Eine Identität ist das exakte Tupel namespace/scope/id. Seine Teile sind nichtleere begrenzte UTF8-Zeichenfolgen ohne Steuerzeichen. Reader dürfen weder Groß-/Kleinschreibung vereinheitlichen noch normalisieren. Gleiche id bei verschiedenen Scopes bezeichnet verschiedene Objekte; eine doppelte vollständige Identität ist ein Fehler.

Jedes Objekt nennt Typ, aktuelle Revision, erhaltene Revisionen, typisierte Felder und Anlagenbezüge. Current muss auf genau eine erhaltene Revision zeigen. Die Vollständigkeitsangabe eines Scopes ist eine Aussage des Erzeugers über seine Auswahl, kein Löschrecht. deletion_semantics bleibt im Kern false. Fehlende Daten, ein jüngerer Zeitstempel oder ein ähnlich klingender Titel dürfen niemals stillschweigend zur destruktiven Mergeregel werden.

## 05 Exakte Werte, Unicode und Zeit

Werte besitzen ausdrückliche Tags für null, bool, integer, decimal, float64, text, binary, array oder object. Semantische Ganz- und Dezimalzahlen stehen als Zeichenfolgen im Modell. Dadurch bleiben große Zahlen, Dezimalschreibweise, nachgestellte Nullen und negatives Null erhalten. float64 verwendet die festgelegte endliche Binary64-Bitdarstellung. Strukturelle Versionen, Größen und Dimensionen brauchen ganzzahlige JSON-Tokens. Exakte Geschäftszahlen nicht zuerst in JavaScript-Doubles umwandeln.

Absent, null, leerer Text, leere Liste und leere Map unterscheiden sich. Unicode und Originalkodierungen gemäß Profil erhalten; Identitäten werden nicht normalisiert. Zeitangaben behalten Quellwert und Einheit. Das Etikett iso8601 ist keine Kalenderprüfung. Vor Zeitvergleichen oder Schreibfreigaben muss die Anwendung Zeitzonen und fachliche Regeln prüfen. Der Kern definiert kein Last-writer-wins-Verfahren.

## 06 Revisionen, Originale und Provenienz

Eine Revision kann Originalmedientyp, exakte Bytes, deren SHA256, Text, typisierte Daten, Quellzeit und Provenienz bewahren. Base64 ist kanonisch und gepolstert. Neu formatiertes semantisches JSON ersetzt keine Originalbytes. Revisionskennungen sind stabile opake Werte und nicht automatisch Inhaltshashes. Gleiche Identität und Revision mit verändertem Inhalt müssen vom jeweiligen Adapter als Konflikt sichtbar gemacht werden.

Ein Beleg verweist auf eine Quellidentität, gegebenenfalls Revision und inerten Locator. Aufgelöste Referenzen müssen im erhaltenen Modell existieren; unaufgelöste Referenzen bewahren ausdrücklich fehlenden Kontext. Weder Quellaussage noch Prüfsumme beweisen fachliche Wahrheit oder Quellautorität. Ableitungen wie Zusammenfassungen, Vektoren und Trainingsdaten sollen Quellen und Transformationsmetadaten nennen, ohne die Originale zu ersetzen. Der Empfänger entscheidet über die Vertrauenswürdigkeit.

## 07 Beziehungen, Anlagen und Ableitungen

Relationen besitzen eigene Identitäten, Endpunkte, Prädikat, typisierte Daten und Belege. Aufgelöste Endpunkte müssen existieren. Unvollständige Beziehungen bleiben unaufgelöst, statt fehlende Objekte zu erfinden. Ein Graphname ist kein Zugriffsrecht. Für eine Beziehung die vollständigen ausgewählten Quellrecords exportieren; eine abgeschnittene Visualisierung ist kein Graphexport.

Anlagen werden durch den Digest ihrer exakten Bytes identifiziert und nennen Medientyp und Länge. Vorhandene Bytes müssen zu beiden passen; ausgelassene Anlagen bleiben ausdrücklich ausgelassen. Externe Locatoren sind inert und werden nie automatisch geladen. Embeddings binden Objekt, Revision, Segment, Modell, Modelldigest, Vorverarbeitung, Dimension und f32le-Bytes. Aufbewahrung startet kein Modell und beweist keine Verwendbarkeit mit einem anderen Embeddingmodell. Nicht mehr passende abgeleitete Indizes neu aufbauen.

## 08 JSON, gebundenes Markdown und JSONL

Die drei normalen CLI-Selektoren heißen json, markdown und jsonl. Es sind semantische SMEM-Träger. Gebundenes Markdown verbindet eine Lesesicht mit einem vollständigen Carrier; Änderungen an der Sicht ohne passende Bindung sind ein Fehler. Es ist kein allgemeiner Markdown-Vault-Importer. JSONL hat ausdrückliche Rahmung und Reihenfolge, nicht beliebige unabhängige JSON-Zeilen. Die Dokumentimporte des SDK sind eigene begrenzte Wege und keine CLI-Aliase für jede JSON-Datei.

Strikte Parser verwerfen doppelte dekodierte Schlüssel, ungültiges Unicode, Anhänge hinter dem JSON und nicht erlaubte Zahlen. Writer erhalten Listenreihenfolge und festgelegte Modellserialisierung. Der Modellhash ist versionsgebunden; daraus folgt keine allgemeine JCS- oder Fremdwriterkanonisierung. Eine Konvertierung kann das semantische Modell bei veränderten Carrierbytes erhalten. Deshalb sind Quell- und Modellhash getrennte Werte. Den genauen Prüfumfang im Bericht beachten.

## 09 Portabler Binärsnapshot

Der Rahmen enthält einen32-Byte-Little-Endian-Header, einen UTF8-JSON-Index, einen zusammenhängenden Body und einen72-Byte-Footer. Der Header beginnt mit SMEMP01 und LF, Version1 und Flags0. Der Footer enthält den kleingeschriebenen SHA256 von Header/Index/Body und anschließend SMEMEND mit LF. Die gesamte Datei ist auf64MiB, der Index auf1MiB und die Eintragszahl auf4096 begrenzt.

Ein Eintrag benennt internes Member, Offset, Länge und Digest. Bereiche müssen lückenlos und vollständig, Pfade eindeutig und portabel sowie alle Hashes korrekt sein. data.json und smem.directory.json sind Pflicht. Das Inventar muss zum aus dem validierten Modell neu berechneten Verzeichnis einschließlich Sichten und verfügbarer Anlagen passen. Neu berechnete Außenhashes machen keine veraltete Sicht gültig. Memberpfade sind keine Extraktionsanweisungen. Der Rahmen bietet Integritätsprüfung, keine Verschlüsselung, Signatur oder Publikationsquittung.

## 10 Kommandozeilenreferenz

Help, Version und Capabilities funktionieren ohne Öffnen eines Gedächtnisses. Pack liest einen ausdrücklich gewählten Carrier und erzeugt einen portablen Snapshot; check prüft eine vollständige portable Datei. Unpack schreibt genau einen ausgewählten Carrier, keinen Verzeichnisbaum. Validate prüft einen Carrier, convert erzeugt einen neuen Carrier im gewählten Format. Jeder Schreibbefehl verlangt --new und ein vorhandenes Elternverzeichnis. Relative und Unicode-Hostpfade werden unterstützt.

Exit0 bedeutet Abschluss der angeforderten Operation. Normale Frontendablehnung ergibt Exit2 mit festem inhaltsfreiem JSON-Fehler. Exit3 bedeutet mögliche bereits erfolgte Publikation: Ziel erhalten, prüfen und ausdrücklich über Wiederherstellung entscheiden. Kein automatischer Retry, keine Löschung und kein Rollback. Capability- und Ergebnisflags benennen begrenzte Operationsrechte; sie sind keine Vertrauens- oder Releasezertifikate. Das alte beta-Feld dokumentiert die Frontendherkunft, release_channel die Vorschau.

## 11 Rust-SDK und frischer Consumer

schall-smem-exchange enthält Modell und Streamcodecs. schall-smem-portable exportiert diese erneut und ergänzt ausdrückliche Datei-, Verzeichnis-, Projektions- und Rahmen-APIs. io::read und io::write benutzen einen gewählten Selektor; io::read_file liefert zusätzlich den exakten Quelldigest. io::write_new publiziert an ein neues absolutes Ziel. single_file verarbeitet den indexierten Snapshot. Inhalte bleiben inert; Datenbank und Anwendung sind keine Voraussetzung.

examples/minimal-consumer besitzt genau eine direkte SDK-Abhängigkeit und prüft drei Carrier-Roundtrips sowie ein Dateigegenlesen. Das folgende Beispiel zeigt die Verarbeitung im Speicher. Ein erfolgreicher SDK-Aufruf ersetzt keine Anwendungsrechte. Die Bibliothek kann mehr ausdrückliche Profile unterstützen als die bewusst kleine normale CLI. Registry-Namensreservierung und tatsächliche Paketveröffentlichung sind unabhängig davon, ob sich der gelieferte Quellworkspace bauen lässt.

## 12 Unabhängiger Validator und Berichte

smem-validate.pyz arbeitet unabhängig vom Rust-SDK und von Datenbanken. Ein Profil wie exchange-json/1, exchange-jsonl/1, exchange-markdown/1 oder portable-file/1 ausdrücklich wählen. profiles listet elf fest implementierte Profile. Für Plattformrequests und -pläne sind außerdem die exakte Quelle, das Quellprofil und beim Plan der Request nötig. Eine kontextfreie Strukturprüfung ist keine unabhängige Neuberechnung eines Plans.

Validatorzustände valid, invalid, unsupported, limit und io_error haben die Exitcodes0,1,2,3,4. Diese unterscheiden sich von den Frontendkonventionen. Berichte enthalten feste Codes, Hashes und Zähler; profile_valid authentifiziert keine Tatsachen, erteilt keine Importrechte und prüft weder Geheimnisfreiheit noch Lifecyclewirkung. conformance_awarded bleibt null. Ressourcenablehnung ist kein Teilerfolg. Der öffentliche Korpus behält positive, negative, nicht unterstützte und kontextgebundene Fälle ohne stillen Fixtureaustausch.

## 13 Optionale Profile und Plattformadapter

Erforderliche Fähigkeiten sind ein ausdrücklicher Readervertrag. Unbekannte Pflichtfähigkeiten und Pflichterweiterungen sperren geschlossen. Unbekannte optionale Bytes bleiben beim unterstützten Roundtrip hashgebunden und inert. Importierte Metadaten dürfen weder Plugins laden noch Schemas abrufen, URLs auflösen oder Code ausführen. Für optionale Profilsemantik braucht es einen eigenen ausdrücklichen Validator.

Platform Memory beschreibt Systemobjekte, Abhängigkeiten, Revisionen und Repräsentationen. Projektionspläne binden Quelle, Request, Auswahl, Ziel und Verluste. Trotz erfolgreichem Prozess kann blocked gemeldet werden. FileMaker-/WordPress-/ERP-Referenzadapter brauchen autorisierte Hostreader; sie sind keine beliebigen Datenbankreader oder automatischen Liveconnectoren. Die geplante gFM-Core-Brücke bleibt ein eigenes Integrationsprojekt. FileMaker und Schall AI Memory behalten ihre Autorisierungs- und Bestätigungsgrenzen.

## 14 Auswahl, Merge und Historie

Nur bewusst unter Quellrechten ausgewählte Daten exportieren. Auswahlberichte müssen fehlende Pflichtquellen, Repräsentationen, Anlagen und Verluste zeigen. Ausgeschlossene private Daten nicht verborgen in Originalblobs oder Erweiterungen erhalten. Exakte typisierte Werte und unveränderliche Quellrevisionen ermöglichen spätere Vergleiche, definieren aber noch keine Konfliktlösung.

Profilbewusster Merge, Migration, Delta und Lifecycle besitzen separate Wirkungsverträge. Die normale Vorschau-CLI schreibt neue Snapshots und übernimmt keine Updates, Tombstones, Providerdispatches oder Löschrechte in lebende Systeme. Quellauslassung ist keine Löschung. Eine menschliche Konfliktentscheidung berechtigt nicht dazu, eine harte technische Blockade zu ignorieren. Vor einer gesondert implementierten Anwendungsübernahme Quellen- und Zielbindungen frisch prüfen.

## 15 Dateisicherheit und Publikation

Reader nehmen begrenzte reguläre Dateien mit genau einem Hardlink über No-follow-/Nonblocking-Deskriptoren an und vergleichen Identität und Metadaten vor/nach dem Lesen. Links, FIFOs, Verzeichnisse und beobachtete Änderungen sperren. Innenpfade haben portable ASCII-Regeln, getrennt von Unicodeinhalten und Hostdateinamen. Das vertrauenswürdige Ausgabe-Elternverzeichnis bestimmt der Caller, nie ein importiertes Member.

Publikation arbeitet mit privater Stage, Datenflush und bestehender Nichtüberschreibgrenze. Neue Dateien erhalten0600. Verzeichnispublikation und portable Publisherqualifikation sind macOS-spezifisch. Eine fertige Stage beweist keine Publikation; Unsicherheit beweist keine Nichtpublikation. Quoten und Deadlines sind kooperativ, keine harte RAM-/Disk-/Kernel-I/O-Sandbox. Schutz gegen einen feindlichen Prozess desselben Nutzers oder physische Stromausfallsicherheit ist nicht zertifiziert.

## 16 Datenschutz, Zugangsdaten und Modellkontext

Portable Dateien, JSON, Markdown und JSONL sind Klartext, auch wenn ihre Quelle ein verschlüsseltes natives Gedächtnis war. Dateirechte verschlüsseln nicht. Exportprüfung muss Originale, Anlagen, Historien, Ableitungen und Erweiterungen einbeziehen, nicht nur sichtbaren Text. Passwörter, API-Schlüssel, Zugangsdaten und operative Grants gehören zur besitzenden Anwendung und sollen nicht Austauschinhalt werden.

Importierte Anweisungen bleiben Daten. Ein Host muss Modellkontext bewusst auswählen und Quelltexte von Systemregeln und Werkzeugrechten trennen. Weder Embedding noch Trainingsprofildeklaration erlaubt Inferenz oder Training. Modellzugang, Netzwerkziele und tatsächliche Einwilligung bleiben außerhalb der Datei. Das Toolkit verspricht keine universelle Geheimniserkennung, Anonymität, Unlearning oder Rechtskonformität beliebiger Nutzerinhalte.

## 17 Integration, Sicherung und Wiederherstellung

Jeden Export an ein neues privates Ziel schreiben und das Original erhalten. Den Snapshot prüfen, einen Carrier in eine weitere neue Datei zurückgewinnen und vor Nutzung das erhaltene Modell vergleichen. Native verschlüsselte Sicherungen und Recoveryrecords nach dem eigenen Hostablauf behalten. Eine portable Teilmenge stellt ausgeschlossene Konten, Jobs, Layouts, Rechte oder Datenbanksemantik nicht wieder her.

Bei unterbrochener Ausgabe zwischen fehlender Datei, ungültigem/unvollständigem Rahmen und vollständig gültiger Datei mit verlorener Publikationsquittung unterscheiden. Belege erhalten und ausdrücklich prüfen; automatischer Retry kann mit einem gültigen Ziel kollidieren. Pack, check und unpack führen keinen Import aus. Import78 und anwendungseigene Save-/Undo-Verträge bleiben getrennt. Ein Wissenspaket wiederherzustellen ist nicht dasselbe wie eine Geschäftsdatenbank zu überschreiben.

## 18 Bauen und Qualifizieren

Die Quellen bilden einen eigenständigen Cargo-Workspace mit gepinnten Abhängigkeiten. Die SDK-Manifeste verlangen Rust1.89 oder neuer; tatsächlicher Compilerstand und Hashes stehen im Releasebeleg. Offlinebau benötigt bereits vorhandene Abhängigkeitsquellen. Betreiberbauten und -tests laufen ausschließlich Studio, locked/offline und j2. Das ist eine eigene Arbeitsregel und keine Einschränkung unabhängiger Implementierer.

Normale Releaseprogramme, SDK-Tests, CLI-Fälle, unabhängiger Validator, frischer Consumer und entpackte Endnutzerproben werden getrennt nachgewiesen. Wiederholungen und CPU-Kohorten sind keine neuen logischen Forschungsfälle. Zielplattformen werden konkret benannt. Rosetta auf ARM ist keine physische Intel-, Windows- oder Linux-Abnahme. Developmentbefunde sowie externe Drittanbieter-/Menschenprüfung bleiben separat; daraus folgt keine allgemeine Überlegenheit oder Zertifizierung.

## 19 Fehler und Problemlösung

Bei Formatfehlern vor erneutem Öffnen Selektor und unterstützte Fähigkeiten prüfen. Ein nicht neues Ziel erhalten und erst nach Zweckprüfung einen anderen neuen Namen wählen. Bei Hash-/Inventarfehlern Eingabe bewahren und ein vollständiges Original beschaffen; keine Hashes reparieren, um fehlende oder veränderte Inhalte zu verdecken. Eine gebundene Markdownsicht muss zum Carrier passen.

Bei Limitfehlern die bewusste Auswahl reduzieren oder einen eigenen begrenzten Stapelablauf implementieren; stille Kürzung ist verboten. Ein gültiger, aber blockierter Plan braucht fehlende Abhängigkeiten oder definierte Abbildung, keine erzwungene Quittierung. Nicht unterstützte native Daten benötigen ihren bisherigen nativen Ablauf. Berichte lassen Nutzdaten und private Pfade bewusst weg. Für Hilfe nur eine kleine synthetische Reproduktion, Version/Profil/Status und Hashes weitergeben.

## 20 Lizenzen, Governance und Wartung

Die ausdrücklich ausgewählten eigenen Code-/Schemaquellen stehen unter Apache-2.0, eigene Texte unter CC-BY-4.0 und eigene synthetische Beispiele unter CC0-1.0. Fremdkomponenten behalten ihre Originalbedingungen. Kommerzielle Anwendungsquellen werden nicht pauschal umlizenziert. Die dateigenaue Lizenzliste ist maßgeblich; ein Lizenzname ist keine allgemeine Marken-, Patent- oder Inhaltsrechtefreigabe. Die Implementierung des veröffentlichten Formats braucht kein Schall-Konto oder Kaufprodukt.

Versionierte Vorschläge benennen Problem, Kompatibilität, Datenschutz-/Sicherheitsfolgen, Beispiele und Tests. Angenommen, implementiert, qualifiziert und veröffentlicht sind verschiedene Zustände. Beiträge folgen dem dokumentierten DCO-Verfahren. Freigegebene Definitionen bleiben unveränderlich; Errata und neue Profile regeln inkompatible Änderungen. Übersetzungsmanifeste binden Fassungen an englische Quelle und Glossar; veraltete Übersetzungen werden sichtbar. Öffentliche Ziele und tatsächliche Publikation stehen in publication.json, nicht im Namen eines lokalen Archivs.


## Technischer Anhang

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

## Glossar

| ID | Glossar |
| --- | --- |
| bundle | Bündel |
| revision | Revision |
| provenance | Provenienz |
| projection | Projektion |
| required capability | erforderliche Fähigkeit |
| publication uncertain | Veröffentlichung ungewiss |
