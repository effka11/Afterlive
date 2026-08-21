# Промпты орто-листов

Префикс — в каждый одиночный вид. Лок — слово в слово. Не использовать слово *turnaround* нигде, кроме промпта для `turnaround.png`.

## Префикс (один вид)

```text
Single-view orthographic model sheet for one game asset.
True orthographic camera, no perspective, no vanishing points, no isometric tilt, no three-quarter view.
Exactly one isolated subject, full object visible, centered.
Neutral light-gray studio backdrop, even overcast lighting, no environment, no ground plane scenery, no room, no building around the subject.
Photoreal dirty PBR matching Afterlive material board for palette and wear only: desaturated concrete gray, rust, sick ochre, olive drab, pale dust, worn herringbone wood. Do not wrap masonry, corrugated metal, or parquet onto skin, hair, or clothing weave.
Tack-sharp, high microcontrast, NO film grain, NO depth of field, NO motion blur, NO painterly smear, NO pixel art, NO anime, NO vector clipart.
NO HUD, NO UI, NO text, NO letters, NO numbers, NO watermarks, NO logos.
NO train, NO railway tracks, NO station interior, NO other people.
NOT a gameplay screenshot. NOT a four-panel sheet. One camera, one image.
```

## Негатив (добавлять к каждому виду)

```text
Do not draw multiple panels. Do not copy any interface overlays. Do not invent captions.
Do not wrap masonry, corrugated metal, or parquet onto skin, hair, or clothing.
```

## Лок персонажа

Подставить факты один раз, дальше не менять. Не описывать тактическую фигуру с кадра вокзала, если пользователь не просил её.

```text
IDENTITY LOCK (repeat verbatim in every view): one adult civilian survivor, [age], [gender], [hair], [face], wearing [coat/layers], [pants], [boots], large worn backpack [color/shape]. Post-WW3 Eastern European civilian, not a soldier, no helmet, no power armor. Height implied 1.7m. Same person in all views.
```

## Виды персонажа

**front** — aspect `3:4`

```text
FRONT ORTHOGRAPHIC ELEVATION only. Camera on the chest axis, subject facing camera, T-pose, arms straight out, feet planted. Full body head-to-boots. Backpack straps visible on shoulders. [IDENTITY LOCK]
[PREFIX]
[NEGATIVE]
```

**side** — aspect `3:4`

```text
LEFT-SIDE ORTHOGRAPHIC ELEVATION only. Camera on the left hip axis, true profile, T-pose, nose pointing to the right of the frame. Full body. Backpack volume readable behind the torso. Same clothes and proportions as the attached front view. [IDENTITY LOCK]
[PREFIX]
[NEGATIVE]
```

**back** — aspect `3:4`

```text
BACK ORTHOGRAPHIC ELEVATION only. Camera behind the subject, T-pose. Full body. Backpack is the dominant silhouette. Same clothes and proportions as the attached front view. [IDENTITY LOCK]
[PREFIX]
[NEGATIVE]
```

**top** — aspect `1:1`

```text
TOP-DOWN ORTHOGRAPHIC PLAN only. Camera looking straight down the vertical axis. Head as a disc, shoulders, backpack as the largest mass, T-pose arms sticking out left and right. No horizon, no floor scene, subject on plain studio gray. Same clothes and backpack as the attached front view. Silhouette must stay readable from a high follow camera about 15–20 meters up. [IDENTITY LOCK]
[PREFIX]
[NEGATIVE]
```

**turnaround.png** — aspect `16:9` (проверка, не грузить в Rodin/Meshy)

```text
Contact sheet: four equal panels in one row, no captions, no letters, no numbers. Panel order left to right: facing camera, left profile, back, straight-down plan. Same person, same clothes, T-pose, identical proportions. Neutral gray background.
[IDENTITY LOCK]
[NEGATIVE]
```

В текст для модели не писать *turnaround* и не писать слова front/side/back/top — иначе появятся подписи.

## Проп (ящик, мебель, лампа)

Лок: габариты словами, материал, цвет, повреждения, симметрия.

```text
IDENTITY LOCK: one [object], [W x D x H in meters], [primary material], [color], [wear: chips, rust, dirt]. No extra props. Same object in all views.
```

**front / side** — aspect `1:1`

```text
[FRONT or LEFT-SIDE] ORTHOGRAPHIC ELEVATION only of the object. Object centered, sits as if on an invisible plane, no room. Soft contact shadow optional. [IDENTITY LOCK]
[PREFIX]
[NEGATIVE]
```

**top** — aspect `1:1`

```text
TOP-DOWN ORTHOGRAPHIC PLAN only of the object. Camera straight down. Lid/top face readable. No room. [IDENTITY LOCK]
[PREFIX]
[NEGATIVE]
```

**back** — тот же шаблон, если объект не симметричен.

## Техника (машина, вагон)

```text
IDENTITY LOCK: one [vehicle], [era/make if known], [color], rust and dirt, correct wheel count, symmetric axles. Same vehicle in all views.
```

Aspect front/side/back: `16:9` (или `3:4` если высокий). Top: `1:1`. Колёса круглые, кузов не варпить. Top — силуэт для высокой камеры, не разрез салона, если не просили интерьер.

**front**

```text
FRONT ORTHOGRAPHIC ELEVATION only. Full vehicle in frame, grille toward camera. [IDENTITY LOCK]
[PREFIX]
[NEGATIVE]
```

**side**

```text
LEFT-SIDE ORTHOGRAPHIC ELEVATION only. True profile, nose to the right. Same vehicle as the attached front view. [IDENTITY LOCK]
[PREFIX]
[NEGATIVE]
```

**back**

```text
BACK ORTHOGRAPHIC ELEVATION only. Rear of the same vehicle as the attached front view. [IDENTITY LOCK]
[PREFIX]
[NEGATIVE]
```

**top**

```text
TOP-DOWN ORTHOGRAPHIC PLAN only. Roof silhouette, no interior cutaway. Same vehicle as the attached front view. [IDENTITY LOCK]
[PREFIX]
[NEGATIVE]
```

## Модуль дома

Чертёж куска, не уровень и не интерьер с крышей.

```text
IDENTITY LOCK: one modular wall or floor piece, [length] m, [height] m, [material], [window/door cut or solid], ruin overlay [yes/no]. Straight 90-degree edges for snapping. Same piece in all views.
```

**front** — aspect `16:9`

```text
FRONT ORTHOGRAPHIC ELEVATION only of a single wall module. Flat elevation, 90-degree corners, no room behind it, no street. [IDENTITY LOCK]
[PREFIX]
[NEGATIVE]
```

**side** — aspect `1:1` (толщина)

```text
LEFT-SIDE ORTHOGRAPHIC ELEVATION only of the same wall module, showing thickness. [IDENTITY LOCK]
[PREFIX]
[NEGATIVE]
```

**top** — aspect `1:1`

```text
TOP-DOWN ORTHOGRAPHIC PLAN only of the same module (wall thickness or floor slab). No building layout. [IDENTITY LOCK]
[PREFIX]
[NEGATIVE]
```

Не генерировать комнату, поезд, улицу.

## Reference images

1. Всегда `Documents/references/style-materials.png`
2. После front — `Documents/references/sheets/<slug>/front.png`
3. Для top — ещё `side.png`
4. Никогда `Documents/references/gameplay-3d.png`
