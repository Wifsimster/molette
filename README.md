<h1 align="center">
  <img src="apps/molette/src-tauri/icons/128x128.png" width="72" alt=""><br>
  Molette
</h1>

<p align="center">
  <strong>Votre souris, votre clavier, votre casque, votre micro et votre webcam dans une seule application.</strong><br>
  Sobre, sombre, en français. Sans compte.
</p>

<p align="center">
  <img src="apps/molette/docs/buttons.png" width="860" alt="La souris au centre, ses boutons à droite avec l'action de chacun">
</p>

## Pourquoi

Régler une souris, un clavier, un casque, un micro et une webcam demande souvent plusieurs logiciels, chargés d'options. Molette réunit les réglages utiles au quotidien, et explique les termes techniques là où ils apparaissent.

## Ce que vous pouvez faire

### Donner le rôle de votre choix à chaque bouton

Une action toute prête, un texte à saisir, une application à ouvrir ou une combinaison de touches. `Ctrl + A` part d'un coup, `Ctrl + Maj` reste enfoncé tant que vous tenez le bouton. Un raccourci déjà pris par un autre programme, comme une dictée vocale, s'enregistre aussi. Chaque application peut avoir ses propres réglages.

<img src="apps/molette/docs/shortcut.png" width="720" alt="Enregistrement du raccourci Ctrl + Maj sur un bouton de la souris">

### Comprendre un réglage avant d'y toucher

L'écran ne montre que l'essentiel. Une bulle « i » explique le reste en une ou deux phrases. Dans la barre latérale, faites glisser vos appareils pour les ranger dans l'ordre qui vous convient.

<img src="apps/molette/docs/wheel.png" width="720" alt="Réglages de la molette, avec l'explication de SmartShift">

### Trouver la bonne vitesse de pointeur

Réglez la sensibilité, gardez vos valeurs préférées et passez de l'une à l'autre avec un bouton.

<img src="apps/molette/docs/pointer.png" width="720" alt="Réglage de la sensibilité du pointeur">

### Régler votre clavier

Mode Windows, Android ou Mac, touche Windows bloquée, rôle du bouton rotatif, temps de réponse, éclairage et mise en veille de l'AULA F75. Les touches que vous pressez s'allument à l'écran.

<img src="apps/molette/docs/keyboard.png" width="720" alt="Clavier AULA F75 dessiné à l'écran, la touche G enfoncée">

### Réattribuer les boutons de votre télécommande de présentation

Donnez un autre rôle aux boutons ▭, ∧, ∨ et volume de la Norwii N76. Les deux boutons de volume changent dans toutes les applications, sans toucher à ceux du clavier. Les trois autres changent dans les applications que vous choisissez, comme PowerPoint : la télécommande y envoie les mêmes touches qu'un clavier, donc Tab et les flèches haut et bas du clavier y changent aussi.

<img src="apps/molette/docs/presenter.png" width="720" alt="Réglages de la télécommande Norwii N76 : action de chaque bouton et applications concernées">

### Régler votre casque

Volume, micro, retour de votre voix, batterie et extinction automatique du PRO X 2 LIGHTSPEED. Pour les casques Shokz en Bluetooth, comme l'OpenRun Pro 2 : volume, micro et batterie.

<img src="apps/molette/docs/headset.png" width="720" alt="Réglages du casque PRO X 2 LIGHTSPEED">

<img src="apps/molette/docs/bluetooth-headset.png" width="720" alt="Réglages du casque Shokz OpenRun Pro 2 en Bluetooth">

### Vérifier votre micro avant de parler

Niveau, coupure et essai en direct du Blue Yeti ou d'un DJI Mic en Bluetooth, sans rien enregistrer. Un clic suffit pour que toutes vos applications l'utilisent, appels compris.

<img src="apps/molette/docs/microphone.png" width="720" alt="Réglages du micro Yeti, l'essai en cours">

### Recharger avant la panne

Un message s'affiche au premier plan quand la souris, le clavier, le casque ou le micro sans fil est à recharger, même si Molette est fermée. Un autre vous dit quand la souris ou le casque, encore branché, est chargé à 100 %. Les messages restent à l'écran jusqu'à ce que vous les fermiez. Vous choisissez le seuil, les appareils concernés et le rappel quotidien.

<img src="apps/molette/docs/battery-alert.png" width="380" alt="Alertes : il reste 15 %, à recharger ; chargé à 100 %, à débrancher">

<img src="apps/molette/docs/battery-alerts.png" width="720" alt="Réglages des alertes de batterie : seuil, rappel quotidien, charge terminée et appareils">

### Être bien cadré en visio

Zoom, cadrage, mise au point et image de la webcam, avec un aperçu qui ne s'allume qu'à votre demande.

<img src="apps/molette/docs/webcam.png" width="720" alt="Réglages de la webcam StreamCam">

### Demander à votre assistant

« Baisse un peu le volume du casque », « mets le clavier en mode Mac » : un assistant compatible MCP, comme Claude, peut lire et changer les réglages de vos appareils. Dans les réglages de Molette, copiez la configuration, puis collez-la dans la sienne.

<img src="apps/molette/docs/mcp.png" width="720" alt="Réglages de Molette, avec la configuration du serveur MCP à copier">

L'assistant lance Molette sur votre PC, sans rien ouvrir sur le réseau. Il voit les noms, les réglages et les batteries de vos appareils. Il ne peut ni associer un bouton à un programme ou à un texte, ni couper votre souris.

## Installer

**[Télécharger Molette pour Windows](https://github.com/Wifsimster/molette/releases/latest/download/Molette_x64.msi)** (Windows 10 ou 11, 64 bits Intel ou AMD).

L'installation se fait pour votre session, sans mot de passe administrateur. Windows peut afficher un avertissement au premier lancement, car l'installateur n'a pas de certificat commercial.

**Les mises à jour se font toutes seules.** Molette cherche une nouvelle version toutes les 15 minutes et l'installe quand sa fenêtre est fermée. Dans les réglages, vous pouvez lancer la recherche vous-même ou couper celle qui est automatique : c'est le seul accès à Internet de Molette. Une mise à jour arrête aussi le serveur MCP : relancez-le depuis votre assistant.

## Où en est le projet

Essayé sur Windows 11 avec une MX Master 3S, un AULA F75, un PRO X 2 LIGHTSPEED, un Yeti Classic et une StreamCam. Les autres souris et webcams Logitech récentes devraient fonctionner, sans garantie.

- L'AULA F75 se règle par son récepteur 2,4 GHz, pas encore en Bluetooth ni par câble. Ses touches ne sont pas réattribuables.
- Pour la Norwii N76, les appuis longs et le laser ne sont pas réattribuables.
- L'égaliseur du casque n'est pas proposé : le casque accepte la commande, mais ne l'applique pas.
- Molette ne télécharge pas d'images d'appareils. Il affiche celles déjà présentes sur votre PC, comme celle du Yeti installée par Logitech G HUB ; sinon, les réglages restent accessibles sans l'illustration.

Pour construire Molette vous-même, suivez le [guide technique](apps/molette/README.md).

## Licence

[MIT](LICENSE) : vous pouvez utiliser, modifier et redistribuer Molette librement, en conservant la notice de licence.

Molette est un projet indépendant, sans lien avec Logitech, Epomaker ou AULA.
