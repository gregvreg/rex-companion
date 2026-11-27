# REx: Reincarnated Companion

Application native Rust/egui pour l’encyclopédie, le suivi de complétion et les outils REx.

## Classeur source

L’application lit le fichier `.xlsx` le plus récemment modifié dans :

```text
/home/greg/Documents/Rex/rex-table/xlsx/
```

Le tableau doit comporter des colonnes `Block Name`, `Rarity`, `Rarity Tier`, `Layer` et `World`; `Cave`, `Ionized`, `Spectral` et `Spawn Message` sont facultatives. Les noms de tiers et les raretés viennent directement des cellules du classeur. Le cache de lecture est invalidé si le chemin, la date de modification ou la taille du fichier change.

Pour lancer l’application :

```sh
cargo run --release
```

On peut aussi fournir un classeur explicite :

```sh
cargo run --release -- "/chemin/vers/mon-classeur.xlsx"
```

## Completionist et profil

La page **Completionist** permet de cocher chaque bloc obtenu. Les cases sont sauvegardées dans `~/.local/share/rex-reincarnated/save.json`. Le profil calcule les badges de couche quand tous les blocs de cette couche sont cochés et le badge de monde quand toutes ses couches sont terminées.

## Arch Linux

```sh
./install.sh
```

Le script vérifie les outils Rust et les dépendances système, compile en release, installe le binaire et le lanceur desktop. Il copie le classeur actuel dans le dossier de données local. `./uninstall.sh` enlève le binaire et le raccourci; il conserve les sauvegardes.
