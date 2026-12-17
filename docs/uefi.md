# FerrumBoot v0.1 sous QEMU

FerrumBoot prend la main dès que le firmware UEFI lance `BOOTX64.EFI`.
Il affiche les caractéristiques de la machine virtuelle, enregistre la carte
mémoire et attend **Échap** pour rendre la main au firmware. Il fonctionne
sans fichier noyau sur le disque. Pour utiliser la console FerrumOS et la
saisie AZERTY, lancer le [démarrage BIOS du noyau](./boot.md).

## Lancer sur son poste

Installer Rust via rustup et Python 3.11 ou plus récent. Préparer la cible
[Rust UEFI](https://doc.rust-lang.org/rustc/platform-support/unknown-uefi.html)
depuis la racine du dépôt.

```sh
rustup toolchain install 1.94.0 --profile minimal --component rustfmt,clippy --target x86_64-unknown-uefi
python scripts/uefi.py build
```

`build` produit `target/uefi/esp/EFI/BOOT/BOOTX64.EFI`. QEMU présente le dossier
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

Les deux commandes reconstruisent le binaire. `run` ouvre la VM. Cliquer dans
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

Par exemple, si deux plages conventionnelles de 8 et 12 Mio sont séparées par
une zone réservée, l'écran indique 20 Mio au total et 12 Mio pour la plus grande
plage. Le noyau ne peut pas en déduire qu'il dispose d'un bloc continu de 20 Mio.
Pour observer l'effet d'un changement de RAM, relancer avec
`python scripts/uefi.py run --memory-mib 256`. La VM utilise 128 Mio par défaut.

La carte est un **instantané**. Pendant les services de démarrage, toute
allocation doit passer par le firmware. Pour remettre la mémoire au noyau,
une prochaine version devra charger l'ELF, préparer les données de démarrage,
obtenir la carte finale et quitter les services avec la clé correspondante.
Voir [GetMemoryMap et ExitBootServices dans la spécification UEFI](https://uefi.org/specs/UEFI/2.10/07_Services_Boot_Services.html).
Cette version ne valide ni le transfert au noyau, ni Secure Boot, ni un PC physique.

## Structure et diagnostics

Le projet [bootloader/](../bootloader/) utilise son propre manifeste et son
verrou Cargo. La dépendance `uefi 0.41.0` encapsule les services et protocoles
du firmware pour Rust 1.94. La police `font8x8 0.3.1` déjà utilisée par le noyau
permet un rendu sans bibliothèque graphique ni accès direct à la mémoire vidéo.

| Fichier sous `bootloader/src/` | Responsabilité |
| --- | --- |
| [main.rs](../bootloader/src/main.rs) | Point d'entrée UEFI, ordre des opérations, attente d'Échap sur événement et retour de statut. |
| [display.rs](../bootloader/src/display.rs) | Rendu par GOP dans le mode courant, à partir de 320 × 216 pixels. |
| [memory.rs](../bootloader/src/memory.rs) | Vérification après tri des plages physiques, détection des chevauchements et des dépassements arithmétiques. |
| [diagnostics.rs](../bootloader/src/diagnostics.rs) | Écriture par le protocole série UEFI, désactivée à la première erreur d'écriture. |

Le journal de `run` se trouve dans `target/uefi/serial.log`. En cas d'erreur,
chercher `FERRUMBOOT_FAILED`, l'étape et le statut. Par exemple,
`stage=graphics status=NOT_FOUND` signale l'absence de GOP. Vérifier la carte
vidéo de la VM. En l'absence de `FERRUMBOOT_START`, vérifier la paire OVMF,
le port série et le chemin de l'exécutable.

## Vérifications reproductibles

Depuis la racine, exécuter les contrôles du composant puis les deux démarrages.

```sh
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
compare le mode GOP à la capture, vérifie la présence des couleurs de l'écran,
puis injecte Échap et attend `FERRUMBOOT_RETURN`. Ce contrôle visuel ne lit
pas le texte. La validation automatisée exige le port série.

Le [workflow du projet](../.github/workflows/kernel.yml) sépare ce contrôle du
scénario BIOS. Les résultats du dernier test UEFI sont dans `target/uefi/results/`.

| Fichier | Contenu |
| --- | --- |
| `summary.json` | Verdict, durée et, si disponibles, empreinte SHA-256 du binaire, commande QEMU, mode graphique, mesures mémoire et code de sortie. |
| `serial.log` | Firmware, mode GOP, adresse de départ, nombre de pages et type de chaque plage, totaux et étapes atteintes. |
| `screen.ppm` | Capture du panneau avant l'envoi d'Échap. |
| `qemu.stderr.log` | Sortie de QEMU, à lire en premier si la VM ne démarre pas. |
