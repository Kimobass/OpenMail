# Charte graphique d'OpenMail

> Libre, calme, modulable. OpenMail doit donner l'impression d'un outil sobre
> qu'on a envie de garder ouvert toute la journée.

## 1. Personnalité

| On est… | On n'est pas… |
|---|---|
| Clair, sobre, rassurant | Tape-à-l'œil, chargé |
| Ouvert (libre, transparent) | Fermé, « boîte noire » |
| Modulable : chaque brique se voit | Monolithique |

Ton des textes : tutoiement, phrases courtes, pas de jargon (« Connexion refusée : vérifie ton mot de passe », pas « AUTH FAILED 535 »).

## 2. Logo

Une enveloppe ouverte dont le rabat forme un chevron `>`, clin d'œil au terminal et à l'ouverture.

```
  ╭───────────╮
  │ ╲       ╱ │   OpenMail
  │   ╲ › ╱   │
  ╰───────────╯
```

- Nom : **OpenMail**, en un mot, « O » et « M » en majuscule.
- Logotype : `Open` en Nuage, `Mail` en Sarcelle.
- Zone de protection : au moins la hauteur du « O » autour du logo.

## 3. Couleurs

| Rôle | Nom | Hex | Usage |
|---|---|---|---|
| Fond | **Encre** | `#14181F` | Arrière-plan principal |
| Surface | **Ardoise foncée** | `#1E2430` | Panneaux, ligne sélectionnée |
| Texte | **Nuage** | `#E6EAF0` | Texte courant |
| Texte secondaire | **Brume** | `#8B95A7` | Dates, métadonnées, mails lus |
| Primaire | **Sarcelle** | `#2EC4B6` | Titres, bordure active, liens, logo |
| Accent | **Ambre** | `#FFB703` | Non lus, notifications, étiquettes de modules |
| Erreur | **Corail** | `#EF476F` | Erreurs, suppression |
| Succès | **Menthe** | `#6BD49A` | Envoi réussi, connexion OK |

Règles :
- La Sarcelle est **la** couleur d'OpenMail : une seule zone active à la fois en Sarcelle.
- L'Ambre attire l'œil : à réserver à ce qui demande une action (non lu, alerte).
- Contraste texte/fond ≥ 4,5:1 (Nuage sur Encre ≈ 14:1, Brume sur Encre ≈ 6:1).
- Ne jamais transmettre une info **uniquement** par la couleur : non lu = `●` + Ambre + gras.

Un thème clair (fond `#F7F8FA`, texte `#14181F`, Sarcelle foncée `#138A80`) est prévu pour plus tard.

## 4. Typographie

- **Terminal** : la police de l'utilisateur. Recommandées : *JetBrains Mono*, *Fira Code*, *Iosevka*.
- **Site, docs, future appli desktop** : *Inter* pour le texte, *JetBrains Mono* pour le code. Toutes deux libres (OFL).
- Hiérarchie par la **graisse** (gras = non lu / titre), pas par la taille.

## 5. Interface

- Coins arrondis (`╭╮╰╯`) pour les panneaux.
- Panneau actif : bordure Sarcelle ; panneaux inactifs : bordure Brume.
- Étiquettes des modules entre crochets, en Ambre : `[idée]`.
- Icônes : caractères Unicode simples (`●` non lu, `✉` message, `↗` envoyé, `⚠` erreur). Pas d'emoji coloré.
- Espacement : 1 caractère de marge intérieure dans chaque panneau.

## 6. Pour les modules

Un module tiers **utilise les couleurs du thème** (`openmail_tui::theme`) au lieu de codes en dur, pour que tout reste cohérent quand l'utilisateur change de thème.
