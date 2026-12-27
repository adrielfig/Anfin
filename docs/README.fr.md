<div align="center">

<img src="../assets/anfin.png" width="96" alt="">

# Anfin

Une musique de fond qui joue quand rien d'autre ne fait de bruit, et qui s'efface dès que quelque chose démarre.

[![Release](https://img.shields.io/github/v/release/adrielfig/Anfin?color=e0a83a)](https://github.com/adrielfig/Anfin/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64%20%7C%20x86%20%7C%20ARM64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <b>Français</b> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/fr.png" width="720" alt="La fenêtre d'Anfin : le morceau en cours et les paramètres">

**[Télécharger](https://github.com/adrielfig/Anfin/releases/latest)**

</div>

## Fonctionnalités

- **Ne joue que dans le silence.** Lancez une vidéo, un jeu ou un appel et la musique s'estompe. Après quelques secondes de silence, elle revient en douceur, au même endroit, même après un redémarrage.
- **Une petite fenêtre à lui.** Cliquez sur la lune pour voir la pochette, le titre, l'artiste et l'album, revenir en arrière, passer au suivant, mélanger, répéter un morceau, aller à n'importe quel moment et modifier tous les réglages. Une fois fermée, la musique continue.
- **Des règles pour chaque application.** Laissez une application mettre la musique en pause, ignorez seulement ses notifications ou ignorez-la complètement. Si vous ignorez les notifications de Discord, une alerte n'arrête pas la musique, mais un appel si.
- **Respecte les appels et le plein écran.** La musique reste en pause tant qu'une application utilise le micro, pour ne pas revenir pendant un silence dans un appel, et tant qu'un jeu ou un film occupe l'écran. Les deux options se désactivent, et le micro de chaque application peut être ignoré.
- **Compatible avec les applications qui capturent le son.** Les enregistreurs de séquences et les égaliseurs répètent le son du PC, ce qui fait sans cesse s'arrêter et repartir les lecteurs de ce genre. Anfin les reconnaît et les ignore.
- **Votre propre musique.** Ajoutez autant de dossiers que vous voulez, sous-dossiers compris, ou un seul morceau joué en boucle, et passez de l'un à l'autre dans la fenêtre : MP3, M4A, AAC, FLAC, WAV et WMA. La lecture aléatoire joue chaque morceau une fois avant de recommencer.
- **Volume égal et transitions douces.** Les morceaux forts et faibles sont joués à peu près au même volume, et chacun commence doucement sur la fin du précédent.
- **Choisissez où elle joue.** Suivez la sortie audio de Windows ou choisissez-en une autre, comme les enceintes pendant que vous portez un casque. Si elle est déconnectée, la musique passe par la sortie de Windows jusqu’à son retour.
- **Raccourcis clavier.** Mettez en pause avec Ctrl+Alt+F9, passez au morceau suivant avec Ctrl+Alt+F10, et baissez ou augmentez le volume avec Ctrl+Alt+F11 et Ctrl+Alt+F12. Vous pouvez choisir d'autres touches dans les paramètres.
- **Reconnu par les autres programmes.** Le titre, l'artiste, l'album, la pochette et la progression du morceau apparaissent dans les contrôles multimédias de Windows et dans les programmes qui les lisent, qui peuvent aussi mettre en pause, changer de morceau et avancer. Les touches multimédias du clavier fonctionnent aussi.
- **Léger.** Un seul petit programme, sans installation ni autre logiciel. Il se repose pendant les pauses.
- **Se met à jour tout seul.** Anfin cherche une nouvelle version sur GitHub, vérifie le téléchargement et l'installe pendant que la musique est au repos. Il ne se connecte à internet que pour cela, et vous pouvez le désactiver dans les paramètres.
- **8 langues.** Anglais, allemand, espagnol, français, portugais, chinois, japonais et coréen. Anfin suit la langue de Windows ou celle de votre choix.

## Pour commencer

1. Téléchargez `Anfin.exe` depuis la [dernière version](https://github.com/adrielfig/Anfin/releases/latest) et placez-le dans son propre dossier.
2. Ouvrez-le. Une lune apparaît dans la zone de notification, près de l'horloge : dorée pendant la lecture, grise au repos.
3. Cliquez sur la lune pour ouvrir la fenêtre et choisissez votre dossier ou un morceau au-dessus du volume, avec **Ajouter un dossier…** ou **Ajouter un morceau…**. L'engrenage ouvre les paramètres. Un clic droit sur la lune permet de mettre en pause, de passer au suivant ou de quitter.

`Anfin.exe` convient à la plupart des PC, avec Windows 64 bits. Pour Windows 32 bits, prenez `Anfin-x86.exe` et pour Windows sur ARM, `Anfin-arm64.exe`. Testé sous Windows 10. Le programme n'est pas signé : Windows peut afficher un avertissement la première fois.

## Réglages par défaut

| Réglage | Valeur |
| --- | --- |
| Dossier ou morceau | Votre dossier Musique |
| Volume | 50 % |
| Sortie audio | Comme Windows |
| Même volume pour tous les morceaux | Activé |
| Transition douce entre les morceaux | Activé |
| Lecture aléatoire | Activée |
| Répéter le morceau | Désactivé |
| Applications ignorées | AutumnDeck, FxSound, HasteClip, OBS Studio |
| Mettre en pause quand une application utilise le micro | Activé, sauf HasteClip et OBS Studio |
| Mettre en pause en plein écran | Activé |
| Reprendre après le silence | Activé, après 8 secondes |
| Raccourcis clavier | Ctrl+Alt + F9, F10, F11, F12 |
| Démarrer avec Windows | Désactivé |
| Mettre à jour automatiquement | Activé |
| Langue | Comme Windows |

Les réglages sont conservés dans `anfin.ini`, à côté du programme. Pour retirer Anfin, désactivez **Démarrer avec Windows** et supprimez les deux fichiers.

## Performances

| État | CPU (un cœur) | CPU (tout le PC) | Mémoire privée | Plage de travail |
| --- | ---: | ---: | ---: | ---: |
| Lecture | 1,16% | 0,29% | 11,7 MB | 26,8 MB |
| Au repos : une autre application joue | 0,33% | 0,08% | 5,4 MB | 21,6 MB |
| Au repos : en pause par vous | 0,23% | 0,06% | 5,3 MB | 21,6 MB |
| Lecture, avec la fenêtre ouverte | 1,99% | 0,50% | 22,6 MB | 52,8 MB |

Version 1.8.0, mesurée pendant 12 secondes dans chaque état sur un Intel Core i5-2400 sous Windows 10. Pendant la lecture, l'essentiel du CPU est utilisé par le moteur audio de Windows lui-même. Les résultats varient selon le PC et la musique. Une fois la fenêtre ouverte, environ 6 Mo restent utilisés jusqu'au redémarrage d'Anfin, et la recherche de mises à jour en ajoute environ 1 Mo. La version 1.10.0 utilise environ 1 Mo de plus, pour les contrôles multimédias. Pour mesurer chez vous, utilisez PowerShell 7 :

```powershell
.\scripts\benchmark.ps1 -Music "$HOME\Music"
```

## Compiler depuis les sources

Il faut [Rust](https://rustup.rs) 1.95 ou plus récent et les outils de compilation C++ de Visual Studio.

```powershell
git clone https://github.com/adrielfig/Anfin.git
cd Anfin
cargo test
cargo build --release
```

Le programme est créé dans `target\release\anfin.exe`. Pour ajouter une langue, modifiez [`src/i18n.rs`](../src/i18n.rs) ; le compilateur signale ce qui manque.

## Licence

[MIT](../LICENSE) : utilisez-le, modifiez-le, partagez-le et vendez-le librement, en conservant la mention de copyright.
