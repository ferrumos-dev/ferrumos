# FerrumOS — Norme de commentaires du code

Objectif obligatoire 2 · Qualité et maintenabilité du code · 2 décembre 2026

**Tous les commentaires du code FerrumOS doivent être en anglais.** Le guide est en français. Ses exemples utilisent des phrases anglaises courtes pour qu’un contributeur puisse les reprendre.

Un lecteur qui débute en Rust doit pouvoir comprendre ce que le fichier fait, comment ses étapes s’enchaînent et ce qu’il doit préserver en modifiant le code. **Commente chaque partie logique qui nécessite une explication.** Une affectation ou un retour évident se lit directement dans le code.

## Quel commentaire utiliser

| Format | Emplacement | Information à donner |
| --- | --- | --- |
| `//!` | En tête d’un fichier qui définit un module Rust | Son rôle, sa place dans le noyau et, si nécessaire, la règle de fonctionnement commune à ses fonctions. |
| `///` | Juste avant un élément public ou une fonction interne dont le contrat est important | Ce que l’appelant obtient, les unités, les effets de bord, les limites et les cas d’échec utiles. Cette documentation est lue par Rustdoc. |
| `//` | Au-dessus d’une étape de code ou d’un groupe d’instructions | La raison d’un ordre, d’une condition, d’un verrou ou d’un cas particulier. |
| `// SAFETY:` | Juste avant le bloc `unsafe` ou l’implémentation `unsafe` | La condition qui rend l’opération valide ici et la manière dont elle est garantie. |
| Commentaire de test | Au-dessus d’un scénario dont l’intention mérite une explication | Le comportement que le test protège et ce qui constituerait une régression. |

Un `#[cfg(...)]` sélectionne le code selon la cible ou la configuration. Explique son rôle lorsque cette distinction change la lecture du fichier, par exemple si une opération n’existe que dans le noyau exécuté sans système hôte. Dans un fichier Python ou assembleur, utilise la syntaxe de commentaire du langage et applique la même règle d’anglais.

## Lire un fichier du haut vers le bas

1. **Commence par le rôle.** En une ou deux phrases, indique ce que le module produit ou possède. Dans un module mémoire, précise par exemple s’il mesure le tas ou s’il attribue des blocs.
2. **Décris l’interface.** Commence par un verbe simple comme `Returns`, `Reads`, `Validates` ou `Releases`. Précise les unités et le sens des valeurs particulières. `Option` indique qu’une valeur peut être absente. `Result` distingue un succès d’une erreur à traiter. Ajoute `# Errors`, `# Panics` ou `# Safety` lorsque le contrat le demande.
3. **Explique les étapes difficiles.** Si l’ordre compte, dis pourquoi. Si une valeur est vérifiée avant un calcul, dis quelle erreur la vérification évite. Si deux valeurs doivent venir de la même lecture, dis ce qui pourrait changer entre deux lectures.
4. **Précise les conséquences.** En cas d’échec, indique ce que l’appelant peut faire et l’état du système après l’échec si ce comportement est important. Pour un verrou ou une interruption, indique qui accède à l’état partagé et à quel moment.
5. **Relis pour quelqu’un de nouveau.** Développe les sigles au premier emploi quand ils sont nécessaires. Par exemple, `interrupt request (IRQ)` désigne un signal qu’un périphérique envoie au processeur.

## Exemple complet pour un petit module

Ce modèle illustre la différence entre le rôle du fichier, le contrat d’une fonction et la raison d’une étape interne.

```rust
//! Checks memory usage samples and reports free space in bytes.
//!
//! The caller supplies capacity and usage from the same observation.

/// Returns the number of free bytes in a memory sample.
///
/// Returns `None` if `used_bytes` exceeds `capacity_bytes`.
/// `Some(0)` means the sample reports zero free bytes.
pub fn free_bytes(capacity_bytes: u64, used_bytes: u64) -> Option<u64> {
    // Reject inconsistent data before it can underflow the subtraction.
    if used_bytes > capacity_bytes {
        return None;
    }

    Some(capacity_bytes - used_bytes)
}
```

Le lecteur n’a pas besoin de connaître les détails de l’allocateur pour comprendre les entrées, la règle de validité et le sens du résultat. Le mot *underflow* signifie ici que la soustraction produirait un résultat négatif alors que `u64` représente uniquement des entiers non négatifs.

## Règle pour le code bas niveau

Le titre `# Safety` documente ce que **l’appelant** doit garantir avant d’appeler une fonction `unsafe`. Le commentaire `// SAFETY:` documente pourquoi **l’opération dans le bloc** est valide. Pour un accès mémoire, nomme les conditions pertinentes, par exemple l’alignement, la validité de l’adresse et la durée de l’accès. Pour un registre matériel ou une interruption, précise le contexte et le propriétaire de la ressource.

```rust
/// Reads one initialized 32-bit value from a raw pointer.
///
/// # Safety
///
/// `address` must be aligned for `u32` and valid for reading one
/// initialized `u32`. The caller must prevent concurrent writes during
/// the read.
pub unsafe fn read_sample(address: *const u32) -> u32 {
    // SAFETY: The caller guarantees alignment, a valid initialized value,
    // and no concurrent writes for this read.
    unsafe { address.read() }
}
```

En revue, cherche **la raison vérifiable**. `// SAFETY: This is safe.` ne précise ni la condition à vérifier ni ce qui la garantit. Si plusieurs opérations partagent le même bloc, justifie les conditions nécessaires à chacune.

## Exemples courts pour le noyau

| Partie à expliquer | Exemple en anglais |
| --- | --- |
| Démarrage | `// Install the interrupt handler before enabling interrupts so the CPU has a valid entry point.` |
| Mémoire | `// Count whole pages only. A partial page can overlap a reserved area.` |
| Timer et statistiques | `// Read the tick count once so uptime and the displayed count use the same observation.` |
| Ordonnancement | `// Keep tasks with the same priority in arrival order so their selection is predictable.` |
| Tests | `// Zero is a valid measurement. An absent sample must be reported separately.` |

Voici une comparaison simple pour décider si un commentaire mérite sa place.

```rust
// Add one to the counter.
let next = ticks.saturating_add(1);

// Keep the counter at its maximum instead of wrapping back to zero.
let next = ticks.saturating_add(1);
```

La deuxième version explique le choix de `saturating_add`. Dans le fichier, on garde cette version au-dessus d’une seule instruction.

## Vérification en revue

- [ ] Les commentaires du code, tests compris, sont en anglais simple et suivent le comportement actuel.
- [ ] Le rôle du fichier et le contrat des interfaces utilisées sont lisibles avec les noms du code et les commentaires.
- [ ] Les commentaires précisent les unités, les cas limites et l’ordre des opérations lorsque cela change le résultat.
- [ ] Chaque bloc ou implémentation `unsafe` a une justification locale et les fonctions `unsafe` exposées décrivent les obligations de l’appelant.
- [ ] Un lecteur peut reformuler la raison des étapes clés et indiquer le test qui protège le comportement.

Le noyau racine active les lints `missing_docs`, `unsafe_op_in_unsafe_fn` et `clippy::undocumented_unsafe_blocks`. La CI lance Clippy et Rustdoc. Ces contrôles détectent certaines omissions. En revue, vérifie aussi que l’explication est exacte et que ses conditions sont réellement respectées.

Pour expliquer une décision longue ou un protocole de test, place le détail dans la documentation technique et pointe vers cette référence depuis le commentaire. Mets à jour le commentaire dans la même modification que le code.

## Références

- [Normes Rust et qualité du code FerrumOS](https://github.com/ferrumos-dev/ferrumos/blob/e24e1fb2368ed505f2735c4b5777ec32f19d9547/docs/greenlights/objecitf_obligatoire_2/md/normes_rust.md)
- [Lints du noyau FerrumOS](https://github.com/ferrumos-dev/ferrumos/blob/e24e1fb2368ed505f2735c4b5777ec32f19d9547/Cargo.toml#L39-L44)
- [Recommandations de rédaction Rustdoc](https://doc.rust-lang.org/rustdoc/how-to-write-documentation.html)
- [Code unsafe et interfaces sûres](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html)
- [Règle Clippy pour les commentaires SAFETY](https://rust-lang.github.io/rust-clippy/master/index.html#undocumented_unsafe_blocks)
