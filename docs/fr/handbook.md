# SMEM — Manuel de développement

Édition0.1.0-preview.1. Le texte anglais fait autorité pour les définitions normatives. Les éditions partagent la même structure et décrivent l'implémentation portable réelle. Aucune certification linguistique humaine n'est revendiquée. Une version logicielle ne redéfinit pas une version du format.

## 01 Objectif et périmètre

SMEM est un modèle d'échange de mémoire persistante indépendant des applications. Il conserve les octets originaux, valeurs typées exactes, révisions, relations, provenance, pièces jointes et représentations dérivées propres aux modèles. Aucun compte, serveur de licence, modèle, FileMaker ou Schall AI Memory n'est nécessaire pour lire un paquet. Les applications commerciales peuvent implémenter les profils selon leurs licences ouvertes respectives.

Cette préversion fournit deux bibliothèques Rust, une CLI portable normale, un validateur Python indépendant fondé sur la bibliothèque standard, des cas synthétiques et un exemple de consommateur. Les identifiants restent exchange/1, directory/1 et portable/1. Les profils avancés ont des contrats distincts. Un profil optionnel ne donne aucun droit de modifier une application. Cette publication n'est pas une certification par un organisme de normalisation.

## 02 Choisir le type de fichier

Le conteneur natif chiffré .smem et l'instantané portable .smemp sont différents. SMEMV1, enveloppe1, profil cryptographique1 et manifeste1 conservent leurs contrats. La plage21–37 du SDK natif n'inclut pas automatiquement un schéma plus récent de l'application. Import78 reste compatible; cet outil n'applique aucun candidat à un stockage natif et ne modifie pas ses protections.

Le format portable est en clair. Le nom du fichier ne sélectionne jamais automatiquement le lecteur. Choisir le format et vérifier toute l'entrée. Un fichier natif est refusé, pas réinterprété comme document. Conserver séparément les sauvegardes natives chiffrées et les données de récupération. Un export sélectionné ne remplace pas une sauvegarde native complète.

## 03 Démarrage rapide

Extraire l'archive de l'architecture déclarée dans un nouveau dossier et vérifier son manifeste avant les exemples. La qualification initiale couvre macOS ARM64 et x86_64 sous Rosetta sur le Studio du mainteneur. Elle ne couvre pas Windows, Linux ni un ordinateur Intel physique. Les développeurs indépendants peuvent construire et tester sur leurs systèmes; aucune machine Schall n'est imposée par le format.

La CLI ne nécessite pas Python. Le validateur séparé exige Python3.9 ou ultérieur déjà disponible. Aucun outil ne télécharge de modèle ou n'installe de moteur. Les commandes communes s'exécutent dans un nouveau répertoire: sample.smemp et restored.json ne doivent pas exister. Pour une compilation source, adapter le chemin du programme. Ne pas commencer avec l'unique copie de données réelles.

## 04 Modèle et identité stable

Un bundle contient format, version, capacités requises, portées, objets, relations, pièces jointes, embeddings et extensions. L'identité est le triplet exact namespace/scope/id. Ses composants sont des chaînes UTF8 non vides et bornées, sans caractères de contrôle. Ni normalisation ni changement de casse. Deux id dans des portées différentes sont distincts; un triplet complet dupliqué est une erreur.

Chaque objet indique son type, sa révision courante, les révisions conservées, les champs typés et les pièces jointes. Current doit désigner une révision conservée. La complétude d'une portée exprime une déclaration du producteur, pas un droit de suppression. deletion_semantics reste false. Une absence, une date récente ou un titre ressemblant ne définit jamais une fusion destructive implicite.

## 05 Valeurs exactes et temps

Les valeurs portent les étiquettes null, bool, integer, decimal, float64, text, binary, array ou object. Les nombres sémantiques integer et decimal sont des chaînes: grands entiers, écriture décimale, zéros finaux et zéro négatif sont préservés. float64 utilise les bits Binary64 finis spécifiés. Versions, tailles et dimensions structurelles emploient des jetons JSON entiers. Ne pas convertir d'abord les nombres exacts en doubles JavaScript.

Absence, null, texte vide, liste vide et objet vide restent différents. Préserver Unicode et les encodages originaux conformément au profil; les identifiants ne sont pas normalisés. Le temps conserve valeur et unité source. L'étiquette iso8601 ne valide pas le calendrier. L'application doit vérifier fuseaux et règles métier avant comparaison ou autorisation. Le noyau ne définit pas de politique du dernier écrivain.

## 06 Révisions, originaux et provenance

Une révision peut conserver type de média, octets exacts et SHA256, texte, données typées, temps et provenance. Base64 est canonique avec remplissage. Resérialiser le JSON ne remplace pas les octets originaux. Les identifiants de révision sont opaques et stables, pas nécessairement des empreintes. L'adaptateur doit signaler comme conflit un contenu différent sous une même identité/révision.

Les preuves citent une identité source, éventuellement une révision et un localisateur inerte. Les références résolues doivent exister; les autres déclarent explicitement le contexte manquant. Une empreinte ou une affirmation source ne prouve ni vérité ni autorité. Résumés, vecteurs et données d'entraînement doivent citer leurs sources et transformations sans remplacer les originaux. Le consommateur choisit les preuves auxquelles il accorde confiance.

## 07 Relations, pièces jointes et dérivés

Une relation possède identité, extrémités, prédicat, données typées et preuves. Les extrémités résolues doivent exister. Les relations incomplètes restent non résolues; aucun objet absent n'est inventé. Un nom de graphe n'est pas une autorisation. Exporter les données sélectionnées complètes, pas seulement la vue graphique tronquée.

Les pièces jointes sont identifiées par leur empreinte exacte et déclarent type et longueur. Les octets présents doivent correspondre; les omissions restent explicites. Les localisateurs externes ne déclenchent aucun téléchargement. Les embeddings lient objet, révision, segment, modèle, empreinte du modèle, prétraitement, dimension et octets f32le. Les conserver ne lance aucun modèle et ne garantit pas la compatibilité avec un autre modèle. Reconstruire les index dérivés dont les liaisons ne correspondent plus.

## 08 JSON, Markdown lié et JSONL

Les sélecteurs CLI sont json, markdown et jsonl. Ce sont des représentations sémantiques SMEM. Le Markdown lié associe une vue humaine au carrier complet; une vue modifiée sans liaison correcte est refusée. Ce n'est pas un importateur universel de coffres Markdown. JSONL impose encadrement et ordre. Les sélecteurs d'import documentaire du SDK ont des contrats distincts, pas une reconnaissance automatique de tout fichier JSON.

Refuser clés décodées dupliquées, Unicode invalide, données finales et nombres hors JSON. Préserver l'ordre des listes et la sérialisation définie. L'empreinte du modèle est liée à une version, sans promesse JCS générale. Une conversion peut conserver le modèle tout en changeant les octets du carrier. Empreinte source et empreinte du modèle sont donc distinctes. Lire le périmètre exact dans le rapport.

## 09 Instantané binaire portable

Le cadre comporte un en-tête Little-Endian de32 octets, un index JSON UTF8, un corps continu et un pied de72 octets. L'en-tête commence par SMEMP01 puis LF, version1 et flags0. Le pied contient le SHA256 minuscule de l'en-tête/index/corps, puis SMEMEND et LF. Limites:64MiB pour le fichier,1MiB pour l'index,4096 entrées.

Chaque entrée précise membre interne, offset, taille et empreinte. Les plages doivent être contiguës et complètes, les chemins uniques et portables, les empreintes exactes. data.json et smem.directory.json sont obligatoires. L'inventaire doit correspondre au répertoire recalculé depuis le modèle, vues et pièces disponibles comprises. Recalculer les empreintes externes ne valide pas une vue périmée. Les chemins internes ne sont pas des instructions d'extraction. Le cadre assure l'intégrité, pas chiffrement, signature ou preuve de publication durable.

## 10 Référence de la CLI

Help, version et capabilities fonctionnent sans ouvrir de mémoire. Pack crée un instantané à partir d'un carrier explicite; check vérifie le fichier complet. Unpack produit un seul carrier choisi, pas une arborescence. Validate vérifie un carrier; convert crée une autre représentation. Toute écriture exige --new et un parent existant. Les chemins hôtes relatifs et Unicode sont acceptés.

Exit0 signifie opération terminée. Une erreur ordinaire du frontend donne exit2 et un JSON sans contenu utilisateur. Exit3 signifie publication peut-être déjà effectuée: conserver et examiner la cible, puis décider explicitement. Aucun nouvel essai automatique, suppression ou retour arrière. Les flags décrivent l'autorité limitée de l'opération, pas une certification. beta conserve l'origine historique du frontend; release_channel indique cette préversion.

## 11 SDK Rust et consommateur

schall-smem-exchange possède modèle et codecs. schall-smem-portable les réexporte et ajoute fichiers, répertoires, projections et cadre portable. io::read et io::write exigent un sélecteur. io::read_file retourne aussi l'empreinte exacte source. io::write_new publie vers une nouvelle cible absolue. single_file gère le cadre indexé. Aucun stockage natif ou service applicatif n'est requis.

examples/minimal-consumer n'a qu'une dépendance SDK directe; il vérifie trois allers-retours et une relecture. Le code commun montre le schéma en mémoire. Un appel SDK réussi ne remplace pas les droits de l'application. La bibliothèque peut offrir plus de profils explicites que la CLI volontairement limitée. Publication en registre et réservation d'un nom restent distinctes de la construction du workspace fourni.

## 12 Validateur indépendant

smem-validate.pyz n'appelle ni le SDK Rust ni une base de données. Choisir explicitement exchange-json/1, exchange-jsonl/1, exchange-markdown/1 ou portable-file/1; profiles liste onze profils fixes. Un request/plan de plateforme exige source exacte, profil source et, pour le plan, request. Une validation de structure sans contexte ne recalcule pas indépendamment un plan.

Les états valid, invalid, unsupported, limit et io_error correspondent aux codes0,1,2,3,4, différents du frontend. Les rapports donnent codes fixes, empreintes et compteurs. profile_valid n'authentifie pas les faits, n'accorde aucun droit d'import, ne vérifie pas les secrets et n'applique aucun cycle de vie. conformance_awarded reste null. Une limite atteinte est un refus, pas un succès partiel. Le corpus garde cas positifs, négatifs, non supportés et contextuels sans remplacement silencieux.

## 13 Profils optionnels et adaptateurs

Les capacités requises forment un contrat explicite. Une capacité ou extension obligatoire inconnue bloque le traitement. Les octets optionnels inconnus restent inertes et liés à leur empreinte lors d'un aller-retour supporté. Les métadonnées importées ne peuvent charger un plugin, récupérer un schéma, suivre une URL ou exécuter du code. La sémantique optionnelle exige son propre validateur.

Platform Memory décrit objets système, dépendances, révisions et représentations. Les plans lient source, demande, sélection, cible et pertes. Un processus réussi peut produire blocked. Les adaptateurs FileMaker/WordPress/ERP nécessitent des lecteurs hôtes autorisés; ils ne lisent pas toutes les bases automatiquement. Le pont gFM Core est un projet distinct. FileMaker et Schall AI Memory gardent leurs propres autorisations et confirmations.

## 14 Sélection, fusion et historique

Exporter uniquement les données délibérément sélectionnées selon les droits source. Signaler dépendances requises, représentations, pièces et pertes manquantes. Ne pas garder clandestinement les données privées exclues dans des originaux ou extensions. Valeurs exactes et révisions immuables permettent la comparaison, sans définir une résolution automatique des conflits.

Fusion par profil, migration, delta et cycle de vie ont des contrats d'effet distincts. La CLI normale crée de nouveaux instantanés; elle n'applique pas mises à jour, tombstones, envois aux providers ou droits de suppression à une application. Omission ne signifie pas suppression. Une décision humaine n'annule pas un blocage technique. Revérifier les liaisons source/cible avant toute adoption applicative implémentée séparément.

## 15 Fichiers et publication

Les lecteurs utilisent des descripteurs sans suivi de liens et non bloquants pour des fichiers réguliers bornés à lien unique, avec contrôle d'identité et métadonnées. Liens, FIFO, répertoires et changements observés sont refusés. Les chemins internes suivent un profil ASCII distinct des textes Unicode et noms hôtes. Le parent de sortie est choisi par l'appelant, jamais par le contenu.

La publication utilise une zone privée, le flush et la frontière sans remplacement. Les nouveaux fichiers sont0600. La qualification de publication est propre à macOS. Un fichier temporaire complet ne prouve pas sa publication; une incertitude ne prouve pas son absence. Quotas et délais sont coopératifs, sans isolation matérielle RAM/disque/I/O noyau. Aucune résistance certifiée à un utilisateur local hostile ou une coupure électrique.

## 16 Vie privée et contexte des modèles

Portable, JSON, Markdown et JSONL restent en clair, même issus d'une mémoire native chiffrée. Les permissions ne chiffrent pas. Examiner originaux, pièces, historique, dérivés et extensions, pas seulement le texte visible. Mots de passe, clés API, identifiants et droits opérationnels appartiennent à l'application propriétaire et ne devraient pas devenir du contenu d'échange.

Les instructions importées restent des données. L'hôte choisit explicitement le contexte envoyé au modèle et le sépare de la politique système et des outils. Un embedding ou un profil d'entraînement n'autorise ni inférence ni entraînement. Accès modèle, réseau et consentement restent hors du fichier. Aucun détecteur universel de secrets, anonymat, désapprentissage ou conformité juridique n'est promis.

## 17 Intégration et récupération

Écrire chaque export vers une nouvelle cible privée et conserver l'original. Vérifier l'instantané, récupérer un carrier dans un autre fichier nouveau et comparer le modèle. Conserver les sauvegardes natives chiffrées et records de récupération selon le workflow de l'hôte. Un sous-ensemble portable ne restaure pas comptes, tâches, dispositions, permissions ou sémantique de base exclus.

Après interruption, distinguer fichier absent, cadre incomplet/invalide et fichier valide dont l'accusé de publication a été perdu. Conserver les preuves et examiner; une répétition automatique peut heurter une cible valide. Pack, check et unpack n'importent rien. Import78 et les contrats save/undo applicatifs restent séparés. Restaurer un paquet de connaissances ne signifie pas écraser une base métier.

## 18 Construction et qualification

Le code est un workspace Cargo indépendant aux dépendances épinglées. Les SDK déclarent Rust1.89 ou plus; les preuves précisent compilateur et empreintes réels. Le mode hors ligne exige les dépendances déjà disponibles. Le mainteneur construit et teste seulement sur Studio, locked/offline et j2; cette règle interne ne limite pas les implémenteurs indépendants.

Les binaires normaux, tests SDK/CLI, validateur indépendant, consommateur et essais d'archives extraites sont distingués. Répétitions et cohortes CPU ne sont pas de nouveaux cas de recherche. Les cibles sont déclarées honnêtement: Rosetta sur ARM ne prouve ni Intel physique, ni Windows, ni Linux. Développement et revue humaine/externe restent séparés; aucune supériorité générale n'en découle.

## 19 Erreurs et diagnostic

En cas de format explicite invalide, contrôler sélecteur et capacités avant de rouvrir. Une cible existante doit être conservée; choisir un nouveau nom après examen. Une erreur d'empreinte/inventaire demande un original complet, pas une réparation des empreintes qui cacherait des pertes. Une vue Markdown liée doit correspondre au carrier.

Face aux limites, réduire la sélection ou créer un traitement par lots borné; aucune troncature silencieuse. Un plan valide mais bloqué demande les dépendances ou l'implémentation manquantes, pas une confirmation forcée. Les données natives non supportées suivent leur workflow natif. Partager uniquement un exemple synthétique minimal, version/profil/état et empreintes, jamais le contenu privé exclu des rapports.

## 20 Licences et maintenance

Code et schémas propres utilisent Apache-2.0, prose propre CC-BY-4.0 et exemples synthétiques propres CC0-1.0. Les tiers gardent leurs licences. Le produit commercial n'est pas relicencié globalement. L'inventaire par fichier fait référence; un nom de licence ne garantit pas tous droits de marque, brevet ou contenu. Aucun achat Schall n'est nécessaire pour implémenter le format.

Une proposition versionnée expose problème, compatibilité, sécurité/vie privée, exemples et tests. Accepté, implémenté, qualifié et publié restent distincts. Les contributions suivent le DCO. Préserver les définitions publiées, utiliser errata et nouveaux profils pour les ruptures. Les traductions sont liées à la source anglaise et au glossaire; leur péremption devient visible. publication.json décrit la publication réelle, pas le nom d'une archive locale.


## Annexe technique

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

## Glossaire

| ID | Glossaire |
| --- | --- |
| bundle | paquet |
| revision | révision |
| provenance | provenance |
| projection | projection |
| required capability | capacité requise |
| publication uncertain | publication incertaine |
