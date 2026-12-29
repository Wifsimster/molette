<h1 align="center">
  <img src="apps/molette/src-tauri/icons/128x128.png" width="72" alt=""><br>
  Molette
</h1>

<p align="center">
  <strong>Votre souris, votre clavier, votre casque et votre webcam dans une seule application.</strong><br>
  Sobre, sombre, en français. Sans compte.
</p>

<p align="center">
  <img src="apps/molette/docs/buttons.png" width="860" alt="La souris au centre, ses boutons à droite avec l'action de chacun">
</p>

## Pourquoi

Régler une souris, un clavier, un casque et une webcam demande souvent plusieurs logiciels, chargés d'options. Molette réunit les réglages utiles au quotidien, et explique les termes techniques là où ils apparaissent.

## Ce que vous pouvez faire

### Donner le rôle de votre choix à chaque bouton

Une action toute prête, un texte à saisir, une application à ouvrir ou une combinaison de touches. `Ctrl + A` part d'un coup, `Ctrl + Maj` reste enfoncé tant que vous tenez le bouton. Chaque application peut avoir ses propres réglages.

<img src="apps/molette/docs/shortcut.png" width="720" alt="Enregistrement du raccourci Ctrl + Maj sur un bouton de la souris">

### Comprendre un réglage avant d'y toucher

L'écran ne montre que l'essentiel. Une bulle « i » explique le reste en une ou deux phrases.

<img src="apps/molette/docs/wheel.png" width="720" alt="Réglages de la molette, avec l'explication de SmartShift">

### Trouver la bonne vitesse de pointeur

Réglez la sensibilité, gardez vos valeurs préférées et passez de l'une à l'autre avec un bouton.

<img src="apps/molette/docs/pointer.png" width="720" alt="Réglage de la sensibilité du pointeur">

### Régler l'éclairage de votre clavier

Effet, couleur, luminosité, vitesse et mise en veille de l'AULA F75. Les touches que vous pressez s'allument à l'écran.

<img src="apps/molette/docs/keyboard.png" width="720" alt="Clavier AULA F75 dessiné à l'écran, la touche G enfoncée">

### Garder un œil sur votre casque

Batterie, retour de votre voix et extinction automatique du PRO X 2 LIGHTSPEED.

<img src="apps/molette/docs/headset.png" width="720" alt="Réglages du casque PRO X 2 LIGHTSPEED">

### Être bien cadré en visio

Zoom, cadrage, mise au point et image de la webcam, avec un aperçu qui ne s'allume qu'à votre demande.

<img src="apps/molette/docs/webcam.png" width="720" alt="Réglages de la webcam StreamCam">

## Ce qui change par rapport à OpenLogi

Molette est un fork d'[OpenLogi](https://github.com/AprilNEA/OpenLogi), l'alternative libre à Logi Options+. Le moteur qui parle à la souris est le même, sans modification. **L'interface est nouvelle, et le casque et le clavier AULA s'ajoutent.**

| | Molette | OpenLogi |
|---|---|---|
| **Intention** | L'essentiel, expliqué | Toutes les fonctions, pour tous les appareils |
| **Interface** | React et shadcn/ui, sombre uniquement | Native (Rust, GPUI), claire ou sombre |
| **Langue** | Français | Plusieurs langues |
| **Casque PRO X 2 LIGHTSPEED** | ✓ | — |
| **Clavier AULA F75** | ✓ | — |
| **`Ctrl + Maj` seul sur un bouton** | ✓ | — |
| **Souris et webcams Logitech** | ✓ Réglages courants | ✓ Réglages complets |
| **Claviers et lampes Logitech** | — | ✓ |
| **Anneau d'actions, enchaînements, appui long** | — | ✓ |
| **Systèmes** | Windows | Windows, macOS, Linux |
| **Mises à jour automatiques** | — | ✓ |

Les deux applications partagent les réglages de la souris et de la webcam : vous pouvez passer de l'une à l'autre sans rien refaire.

**Choisissez OpenLogi** si vous avez un clavier Logitech, un Mac ou un PC sous Linux, ou si vous voulez toutes les options.

## Où en est le projet

Version 0.1.0, essayée sur Windows 11 avec une MX Master 3S, un AULA F75, un PRO X 2 LIGHTSPEED et une StreamCam.

- Il faut la version **0.9.0** d'OpenLogi si vous l'avez déjà installé. Sinon, Molette fournit le moteur.
- L'AULA F75 se règle par son récepteur 2,4 GHz, pas encore en Bluetooth ni par câble. Ses touches ne sont pas réattribuables.
- L'égaliseur du casque n'est pas proposé : le casque accepte la commande, mais ne l'applique pas.
- Il n'y a pas encore d'installateur à télécharger. Pour le construire, suivez le [guide technique](apps/molette/README.md).

## Licence

[MIT](LICENSE-MIT) ou [Apache 2.0](LICENSE-APACHE), comme OpenLogi, dont le mérite revient à [AprilNEA](https://github.com/AprilNEA) et à ses contributeurs. Molette n'est affilié ni à Logitech ni à AprilNEA.
