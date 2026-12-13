# Joints / Gaskets

*[English below](#english)*

Un plugin SolidCraft qui fabrique des joints à imprimer en TPU : des joints plats, ronds ou rectangulaires, et des joints toriques, avec les cotes de la gorge qui les reçoit.

La fenêtre est en français ou en anglais : la langue se choisit en haut, et le plugin retient la dernière employée.

## Joint plat

- **Rond** : diamètre extérieur et diamètre intérieur (0 pour un joint plein). Les trous de vis sont répartis sur le cercle de perçage.
- **Rectangulaire** : longueur, largeur, largeur du bord et rayon des coins. Les trous sont au milieu de la bande : sur les côtés de la longueur (coins compris), et en plus sur les côtés de la largeur, entre les coins.
- **Trous** : le diamètre des vis, plus le jeu de chaque côté. Les vis M5 avec un jeu de 0,2 mm donnent des trous de 5,4 mm.
- **Épaisseur** : 1,5 mm par défaut. Un joint en TPU de 1 à 2 mm s'écrase bien sous les vis.

Le plugin refuse un joint où un trou toucherait un bord ou un autre trou (1 mm de matière au moins), et dit quel réglage changer.

## Joint torique

L'anneau, à section ronde ou carrée. La section carrée s'imprime bien mieux en TPU. Il se règle par son diamètre intérieur et l'épaisseur du cordon.

L'usage choisi donne les cotes de la gorge. Chaque usage a son dessin en coupe, où les cotes portent des lettres, et la fenêtre affiche leurs valeurs sous « Usage », chacune nommée avec sa lettre : par exemple « Ø intérieur de la gorge D = 40 · largeur L = 4,05 · profondeur P = 2,25 mm ». Les dessins se voient en ouvrant la liste des usages.

| Usage | Gorge |
|---|---|
| Écrasé à plat (couvercle, bride) | D (diamètre intérieur de la gorge) = diamètre intérieur du joint ; P = 0,75 × cordon (écrasé de 25 %) |
| Sur un axe | gorge dans l'axe : F (fond) = diamètre intérieur + 2 % ; B (alésage) = F + 2 × P, P = 0,8 × cordon (écrasé de 20 %) |
| Dans un alésage | A (axe) = diamètre intérieur + 2 % ; gorge dans l'alésage : F (fond) = A + 2 × P, P = 0,8 × cordon |

La largeur L de la gorge vaut 1,35 × cordon pour une section ronde et 1,55 × cordon pour une carrée. Ce sont des cotes de départ courantes : un joint imprimé peut demander un essai.

Le plugin ne creuse pas la gorge dans la pièce : il en donne les cotes.

<a id="modifier-un-joint"></a>
## Modifier un joint

« Modifier un joint » rouvre la fenêtre d'un joint choisi, avec ses réglages. Le joint change sur place.

---

<a id="english"></a>
# Joints / Gaskets (English)

A SolidCraft plugin that makes gaskets to print in TPU: round or rectangular flat gaskets, and O-rings, with the sizes of the groove that holds them.

The window is in French or English: the language is chosen at the top, and the plugin remembers the last one used.

## Flat gasket

- **Round**: outside and inside diameter (0 for a solid gasket). The screw holes are spread on the bolt circle.
- **Rectangular**: length, width, band width and corner radius. The holes sit in the middle of the band: on the length sides (corners included), plus extra holes on the width sides, between the corners.
- **Holes**: the screw diameter plus the clearance on each side. M5 screws with 0.2 mm clearance give 5.4 mm holes.
- **Thickness**: 1.5 mm by default. A TPU gasket of 1 to 2 mm squeezes well under the screws.

The plugin refuses a gasket where a hole would touch an edge or another hole (1 mm of material at least), and says which setting to change.

## O-ring

The ring, with a round or square section. The square section prints much better in TPU. It is set by its inside diameter and its cord thickness.

The chosen use gives the groove sizes. Each use has its section drawing, where the sizes carry letters, and the window shows their values under "Use", each named with its letter: for example "Groove inside Ø D = 40 · width L = 4.05 · depth P = 2.25 mm". The drawings show when the list of uses is open.

| Use | Groove |
|---|---|
| Squeezed flat (lid, flange) | D (groove inside diameter) = ring inside diameter; P = 0.75 × cord (squeezed by 25 %) |
| On a shaft | groove in the shaft: F (bottom) = inside diameter + 2 %; B (bore) = F + 2 × P, P = 0.8 × cord (squeezed by 20 %) |
| In a bore | A (shaft) = inside diameter + 2 %; groove in the bore: F (bottom) = A + 2 × P, P = 0.8 × cord |

The groove width L is 1.35 × cord wide for a round section and 1.55 × cord for a square one. These are usual starting sizes: a printed ring may need a trial.

The plugin does not cut the groove in the part: it gives its sizes.

## Edit a gasket

"Edit a gasket" reopens the window of a chosen gasket, with its settings. The gasket changes in place.

## Licence

MIT, © ASSODIO. The shared code comes from omicore (MIT, see LICENSE-omicore).
