# FerrumBoot v0.3 sous QEMU

FerrumBoot prend la main dès que le firmware UEFI lance `BOOTX64.EFI`.
Il lit `KERNEL.ELF` sur le même volume, place les segments du noyau en mémoire,
ajuste les adresses et prépare la pile, les tables de pages et les données
de démarrage. **Le noyau est chargé et reste
à l'arrêt.** Échap libère l'image et rend la main au firmware. Pour exécuter
FerrumOS et utiliser sa console, lancer le [démarrage BIOS](./boot.md).

## Lancer sur son poste

Installer Rust via rustup et Python 3.11 ou plus récent. Préparer les cibles
du noyau et de [Rust UEFI](https://doc.rust-lang.org/rustc/platform-support/unknown-uefi.html)
depuis la racine du dépôt.

```sh
rustup toolchain install 1.94.0 --profile minimal --component rustfmt,clippy --target x86_64-unknown-uefi,x86_64-unknown-none
python scripts/uefi.py build
```

`build` produit `target/uefi/esp/EFI/BOOT/BOOTX64.EFI` et
`target/uefi/esp/KERNEL.ELF`. Le second fichier est une copie du binaire
`target/x86_64-unknown-none/debug/ferrumos` également utilisé pour l'image BIOS.
QEMU présente le dossier
`esp/` comme un disque FAT virtuel en lecture seule. Aucun partitionnement
du disque de la machine hôte n'est nécessaire.

Pour `run` et `test`, installer QEMU x86_64 et OVMF, le firmware UEFI de la VM.

- Sous Ubuntu, utiliser `sudo apt install qemu-system-x86 ovmf`. Le script
  cherche la paire `OVMF_CODE_4M.fd` et `OVMF_VARS_4M.fd` dans `/usr/share/OVMF`,
  puis les variantes sans suffixe `_4M`.
- Sous Windows, le script détecte QEMU dans le `PATH` ou dans
  `C:\Program Files\qemu`. Le paquet QEMU utilise
  `share/edk2-x86_64-code.fd` avec `share/edk2-i386-vars.fd`.
- Pour une installation personnalisée, définir `QEMU` avec le chemin de
  l'exécutable. Pour choisir le firmware, définir ensemble `OVMF_CODE` et
  `OVMF_VARS` avec deux fichiers compatibles de la même distribution, sans
  Secure Boot. Seule une copie temporaire des variables est modifiable.

```sh
python scripts/uefi.py run
python scripts/uefi.py test --timeout 30
```

Les deux commandes reconstruisent les deux fichiers. `run` ouvre la VM. Cliquer dans
sa fenêtre puis appuyer sur Échap pour quitter FerrumBoot. Le firmware peut
alors afficher son menu. Fermer QEMU pour finir la session.

## Lire l'écran

| Champ | Interprétation |
| --- | --- |
| Display | Résolution active et format des pixels du protocole graphique UEFI (GOP). FerrumBoot dessine les caractères et utilise GOP pour les afficher. |
| Serial log | État du journal série au moment du rendu. L'écran reste utilisable si le port est absent. |
| Regions | Nombre de plages décrites par le firmware. Ce total inclut les réservations et les périphériques. |
| Conventional | Somme des plages marquées `EfiConventionalMemory`, en Kio. Chaque page UEFI vaut 4 Kio. |
| Largest | Taille en Kio de la plus grande plage individuelle de ce type. |
| ELF64 | Nombre de segments chargés et de corrections d'adresse appliquées à partir de la table RELA. |
| Entry | Adresse virtuelle du point d'entrée dans les nouvelles tables. FerrumBoot ne saute pas à cette adresse. |
| Paging | Nombre de niveaux de traduction et de pages réservées aux tables x86_64. |
| Stack | Espace réservé aux appels du noyau. La page de garde située juste en dessous reste sans traduction. |

Par exemple, si deux plages conventionnelles de 8 et 12 Mio sont séparées par
une zone réservée, l'écran indique 20 Mio au total et 12 Mio pour la plus grande
plage. Le noyau ne peut pas en déduire qu'il dispose d'un bloc continu de 20 Mio.
Pour observer l'effet d'un changement de RAM, relancer avec
`python scripts/uefi.py run --memory-mib 256`. La VM utilise 128 Mio par défaut.

La carte est un **instantané**. Pendant les services de démarrage, toute
allocation doit passer par le firmware. Pour remettre la mémoire au noyau,
une prochaine version devra obtenir la carte finale et quitter les services
avec la clé correspondante.
Voir [GetMemoryMap et ExitBootServices dans la spécification UEFI](https://uefi.org/specs/UEFI/2.10/07_Services_Boot_Services.html).
Cette version ne valide ni le transfert au noyau, ni Secure Boot, ni un PC physique.

## Contrat de chargement ELF64

Le chargeur accepte le format produit par le projet avec Rust 1.94.0. Le noyau
est un exécutable x86_64 de type `ET_DYN` indépendant de son adresse de
chargement, en petit-boutiste, sans interpréteur ni bibliothèque partagée.
La dépendance `elf 0.8.0` décode les structures binaires sans ses fonctionnalités
par défaut. Les règles propres à FerrumOS restent dans le chargeur.

1. Vérifier les [segments ELF](https://gabi.xinuos.com/elf/07-pheader.html).
   Les `PT_LOAD` commencent à l'adresse virtuelle zéro, dans l'ordre croissant,
   sans chevauchement et avec un alignement maximal de 4 Kio. Le point d'entrée
   doit appartenir aux octets d'un segment exécutable provenant du fichier.
   Un segment à la fois inscriptible et exécutable est refusé.
2. Réserver une zone de données UEFI alignée sur 4 Kio. La remplir de zéros
   avant de copier les octets de chaque segment à leur décalage virtuel.
   Les variables sans valeur initiale (BSS), les intervalles et le remplissage
   de la dernière page restent à zéro avant les corrections d'adresse.
3. Lire `PT_DYNAMIC` et retrouver la table `DT_RELA` dans les données du fichier.
   Pour chaque [`R_X86_64_RELATIVE`](https://cs61.seas.harvard.edu/site/pdf/x86-64-abi-20210928.pdf#page=72),
   écrire la base virtuelle `0xffffffff80000000` plus le décalage indiqué. Une correction vise
   huit octets inscriptibles, sans symbole externe, et doit désigner un octet
   d'un segment chargé. Les écritures sont ordonnées et sans chevauchement.
4. Libérer la copie du fichier, préparer les allocations puis relever la carte
   mémoire. L'image reste réservée pendant l'attente d'Échap. La position
   physique peut varier entre deux démarrages sans déplacer le point d'entrée virtuel.

Les limites actuelles sont 16 Mio sur disque, 32 Mio pour l'image en mémoire,
64 en-têtes de programme, 256 entrées dynamiques et 65 536 corrections.
Ce profil couvre le noyau du dépôt. La validation structurelle ne vérifie
aucune signature. Le chargeur refuse deux segments qui réclament la même page.

## Préparation du transfert

Le processeur continue d'utiliser la pile et les traductions du firmware.
FerrumBoot construit séparément une hiérarchie à quatre niveaux dans des pages
de 4 Kio. Pour chaque adresse virtuelle, les tables indiquent la page physique
et les droits prévus. Toutes les pages sont réservées au superviseur.

| Zone | Adresse virtuelle | Droits prévus |
| --- | --- | --- |
| Noyau | `0xffffffff80000000` + décalage du segment | Code en lecture et exécution, constantes en lecture seule, données en lecture et écriture. Les données et constantes portent le bit NX. |
| Pile | De `0xffffffff8ffe0000` à `0xffffffff90000000` exclu | 128 Kio à zéro, lecture et écriture, NX. La page précédente est absente. |
| En-tête | `0xffffffffa0000000` | Lecture seule, NX. |
| Carte mémoire | `0xffffffffa0001000` | Huit pages en lecture seule, NX, jusqu'à 1 024 descripteurs. |
| Pixels GOP | `0xffffffffb0000000` | Lecture et écriture, NX, bits PCD et PWT. RGB ou BGR sur 32 bits, adresse physique alignée sur une page, 64 Mio maximum. |

Le [protocole partagé](../libs/ferrum_boot_protocol/src/lib.rs) définit un
en-tête de 192 octets, identifié par `FERRUM01`, version 1, état `PREVIEW`.
Il décrit la racine physique des tables, le noyau, la pile, l'écran et la carte.
Chaque entrée mémoire de 32 octets contient l'adresse physique, le nombre de
pages, le type UEFI brut et les attributs. Les types inconnus restent réservés.
Le chargeur vérifie que ses allocations figurent dans des plages `LOADER_DATA`.
Échap libère les allocations pendant que les services UEFI restent disponibles.

**Limite de la V0.3** — Le processeur n'applique encore aucun de ces droits.
Une transition réelle devra notamment fournir une entrée noyau qui accepte ce
protocole, conserver le code de transition accessible pendant le changement
de tables, vérifier et activer NX et la protection en écriture, puis utiliser
la nouvelle pile. L'entrée BIOS actuelle attend un `bootloader_api::BootInfo`
différent. Lui passer directement cet en-tête serait incorrect.
Voir le [manuel Intel, volume 3A, chapitre 4](https://www.intel.com/content/www/us/en/developer/articles/technical/intel-sdm.html)
pour les formats de pagination et les contrôles du processeur.

## Structure et diagnostics

Le projet [bootloader/](../bootloader/) utilise son propre manifeste et son
verrou Cargo. La dépendance `uefi 0.41.0` encapsule les services et protocoles
du firmware pour Rust 1.94. La police `font8x8 0.3.1` déjà utilisée par le noyau
permet un rendu sans bibliothèque graphique ni accès direct à la mémoire vidéo.

| Fichier sous `bootloader/src/` | Responsabilité |
| --- | --- |
| [main.rs](../bootloader/src/main.rs) | Point d'entrée UEFI, ordre des opérations, attente d'Échap sur événement et retour de statut. |
| [volume.rs](../bootloader/src/volume.rs) | Ouverture en lecture seule sur le volume de l'application, contrôle de taille et lecture complète. |
| [kernel/mod.rs](../bootloader/src/kernel/mod.rs) | Validation, allocation et copie des segments, propriété de l'image chargée. |
| [kernel/relocations.rs](../bootloader/src/kernel/relocations.rs) | Lecture de la table dynamique, validation et application des corrections. |
| [handoff.rs](../bootloader/src/handoff.rs) | Réservation de la pile et des données, préparation du protocole et contrôle des plages. |
| [paging.rs](../bootloader/src/paging.rs) | Tables x86_64, alignement, droits par page et détection des collisions. |
| [display.rs](../bootloader/src/display.rs) | Rendu par GOP dans le mode courant, à partir de 320 × 260 pixels. |
| [memory.rs](../bootloader/src/memory.rs) | Vérification après tri des plages physiques, détection des chevauchements et des dépassements arithmétiques. |
| [diagnostics.rs](../bootloader/src/diagnostics.rs) | Écriture par le protocole série UEFI, désactivée à la première erreur d'écriture. |

Le journal de `run` se trouve dans `target/uefi/serial.log`. En cas d'erreur,
chercher `FERRUMBOOT_FAILED`, l'étape et le statut. Par exemple,
`stage=graphics status=NOT_FOUND` signale l'absence de GOP. Vérifier la carte
vidéo de la VM. En l'absence de `FERRUMBOOT_START`, vérifier la paire OVMF,
le port série et le chemin de l'exécutable.

Si `stage=kernel-read status=NOT_FOUND` apparaît, vérifier la présence de
`KERNEL.ELF` à la racine du disque virtuel. Pour `stage=kernel-load`, consulter
la ligne `FERRUMBOOT_ELF_ERROR` précédente. `Header` indique un en-tête illisible,
`Segment` une plage invalide et `Relocation` une correction non prise en charge.

## Vérifications reproductibles

Depuis la racine, exécuter les contrôles du composant puis les deux démarrages.

```sh
cargo test --workspace --lib --locked
cargo fmt --manifest-path bootloader/Cargo.toml --all -- --check
cargo clippy --manifest-path bootloader/Cargo.toml --all-targets --locked -- -D warnings
cargo test --manifest-path bootloader/Cargo.toml --lib --locked
cargo clippy --manifest-path bootloader/Cargo.toml --features firmware --target x86_64-unknown-uefi --locked -- -D warnings
python -m unittest discover -s scripts -p test_uefi.py -v
python scripts/uefi.py test --timeout 30
python scripts/boot.py test --timeout 30
```

Le test UEFI démarre QEMU `q35` sous TCG avec un CPU, un disque virtio et
un affichage `std`. Il recalcule les totaux à partir des descripteurs série,
compare le mode GOP à la capture et vérifie la présence des couleurs de l'écran.
Avant Échap, le script reconstruit indépendamment l'image attendue à partir
de l'ELF. Il vérifie l'adresse d'entrée et les compteurs, exige une zone
`LOADER_DATA` couvrant l'image et compare chaque octet à la RAM lue par
QMP avec `pmemsave`. Le [vérificateur mémoire](../scripts/uefi_memory.py)
parcourt les quatre niveaux depuis la racine physique et compare **toutes**
les traductions et permissions aux segments ELF et au protocole. Il vérifie
l'absence de la page de garde, la pile à zéro, l'en-tête, les informations GOP
et les descripteurs. Il injecte ensuite Échap et attend `FERRUMBOOT_RETURN`.
Le contrôle visuel ne lit pas le texte. Le test exige le port série.

Le [workflow du projet](../.github/workflows/kernel.yml) sépare ce contrôle du
scénario BIOS. Les résultats du dernier test UEFI sont dans `target/uefi/results/`.

| Fichier | Contenu |
| --- | --- |
| `summary.json` | Verdict, durée, empreintes SHA-256 de l'EFI, de l'ELF et de l'image en mémoire, commande QEMU et mesures disponibles. |
| `kernel.bin` | Octets relus dans la RAM de la VM à l'adresse de chargement, après les corrections. |
| `header.bin`, `map.bin` | Page d'en-tête et copie de la carte mémoire du protocole. |
| `tables.bin`, `stack.bin` | Tables préparées et pile initiale relues dans la RAM de la VM. |
| `serial.log` | Firmware, mode GOP, adresse de départ, nombre de pages et type de chaque plage, totaux et étapes atteintes. |
| `screen.ppm` | Capture du panneau avant l'envoi d'Échap. |
| `qemu.stderr.log` | Sortie de QEMU, à lire en premier si la VM ne démarre pas. |
