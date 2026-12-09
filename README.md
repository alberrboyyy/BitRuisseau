## Introduction

Le projet "BitRuisseau" est une médiathèque audio partagée.
Le concept est simple : l'utilisateur gère et écoute ses morceaux locaux, puis peut consulter les médiathèques d'autres utilisateurs du réseau et importer leurs morceaux grâce à un protocole peer-to-peer.
Cette application est développée en Rust avec une interface en terminal basée sur ratatui, et utilise tokio pour la gestion asynchrone du réseau.

---

### Objectifs du Produit

L'objectif principal est de concevoir et réaliser un lecteur audio en deux étapes. D'abord une version standalone, qui permet de choisir les dossiers contenant ses morceaux, de les consulter avec leur titre, artiste, année, durée et taille de fichier, et de les écouter. Ensuite une version connectée, qui permet de voir les médiathèques disponibles sur le réseau, de consulter leur contenu et d'importer un morceau distant pour pouvoir l'écouter même quand la médiathèque distante est arrêtée.

---

### Objectifs Pédagogiques

Ce projet vise à mettre en pratique les concepts du module 321. Les objectifs incluent :
* Travail en equipe 
* Faire l'analyse a partir des user stories 
* Tenir un journal de travail
* Livraison
* Utilisation de l'IA

## Analye fonctionnelle

- **[US1](https://github.com/alberrboyyy/BitRuisseau/issues/1)**
- **[US2](https://github.com/alberrboyyy/BitRuisseau/issues/2)**
- **[US3](https://github.com/alberrboyyy/BitRuisseau/issues/3)**
- **[US4](https://github.com/alberrboyyy/BitRuisseau/issues/4)**
- **[US5](https://github.com/alberrboyyy/BitRuisseau/issues/5)**

## Lancer le projet

### Prérequis

Rust doit être installé avec [rustup](https://rustup.rs/), en version stable :

```bash
rustup default stable
```

### Compiler et lancer

```bash
git clone https://github.com/alberrboyyy/BitRuisseau.git
cd BitRuisseau
cargo run
```

L'application s'ouvre dans le terminal. Elle se pilote au clavier :

| Touche | Action |
|---|---|
| ↑ ↓ | Naviguer |
| Entrée | Valider le choix |
| q | Quitter |

### Configuration

Au premier lancement, aucun dossier n'est configuré et l'écran de bienvenue s'affiche.
Les dossiers de musique sont enregistrés dans `~/.config/bitruisseau/config.toml` sous Linux. Pour revenir au premier démarrage, il suffit de supprimer ce fichier.
