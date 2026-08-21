---
name: ortho-sheets
description: >-
  Generates Afterlive orthographic 2D model sheets (front, side, back, top)
  for Rodin and Meshy image-to-3D, locked to CONCEPT.md and Documents/references.
  Use when the user asks for 2D sheets, ortho views, turnarounds, model sheets,
  character or prop reference boards, or image-to-3D inputs.
---

# Ortho sheets (Afterlive)

2D-листы — вход в **Rodin и Meshy** (один и тот же набор кадров). Не концепт-арт и не кадр геймплея.

## Canon (читать до генерации)

| Файл | Зачем | В GenerateImage? |
|---|---|---|
| `Documents/CONCEPT.md` | сеттинг, 3D, камера сверху | нет |
| `Documents/references/gameplay-3d.png` | камера и настроение игры | **нет** (HUD, вокзал) |
| `Documents/references/style-materials.png` | палитра и PBR | **да**, всегда |
| `Documents/references/sheets/<slug>/` | уже готовые виды этого ассета | да, готовый `front` / `side` |

Без концепта и `style-materials.png` не генерировать. Сетку UI к листам не применять.

Не копировать человека/поезд с `gameplay-3d.png` в лок. Свотчи — цвет и грязь, не камень/ржавчину на кожу и ткань.

## Что выдать

`Documents/references/sheets/<slug>/` — состав и шаблон `SHEET.md`: [sheet-template.md](sheet-template.md).

Порядок видов по типу (back не рисовать, если в списке его нет):

- персонаж / техника: `front` → `side` → `back` → `top`
- проп симметричный / модуль: `front` → `side` → `top`
- проп асимметричный: `front` → `side` → `back` → `top`

`turnaround.png` — только проверка, в Rodin/Meshy не грузить.

## Workflow

1. Тип и список видов из блока выше. Создать папку `Documents/references/sheets/<slug>/`.
2. **Лок идентичности** — один английский абзац, без правок между видами. [prompts.md](prompts.md). Если внешность не задана: гражданский after-war, пальто, рюкзак, не броня с кадра геймплея.
3. Для **каждого** вида из списка, пока не кончится или пока вид не забракован после ретраев:

   1. `GenerateImage` (не пакетом со следующим видом). Промпт из [prompts.md](prompts.md).
      - `reference_image_paths` (абсолютные пути): всегда `Documents/references/style-materials.png`.
      - Если это не `front` — уже лежащий в репо `.../sheets/<slug>/front.png`.
      - Если это `top` — ещё `.../sheets/<slug>/side.png`.
      - **Не** класть `gameplay-3d.png`.
   2. Read PNG. Брак: перспектива, HUD/текст, мыло, лишние конечности, другой объект, несколько панелей, камень/металл на коже. Переген **этот** вид, максимум **2** ретрая (3 попытки). Если всё ещё брак — **стоп**, не начинать следующий вид.
   3. Copy в репо **до** следующего GenerateImage. Путь инструмента → файл **этого** вида (`front.png` / `side.png` / `back.png` / `top.png`, не всегда front):

```powershell
New-Item -ItemType Directory -Force -Path "Documents/references/sheets/<slug>" | Out-Null
Copy-Item -LiteralPath "<returned-path>" -Destination "Documents/references/sheets/<slug>/<view>.png"
```

   Без этого copy у следующего вида не будет reference.

4. Заполнить `SHEET.md` по [sheet-template.md](sheet-template.md).

## Картинка

- Одна ортокамера, один объект, светло-серый студийный фон. Не перспектива, не isometric, не скрин Foxhole.
- Без сцены, толпы, UI, букв и цифр.
- Стиль = `style-materials.png` (бетон, ржавчина, охра, олива, паркет). Не пиксель, не аниме, не клипарт.
- Персонаж: T-pose, рюкзак читается на **top**.
- Промпты на английском. Не писать в префиксе слово *turnaround*, кроме файла `turnaround.png`.

## Загрузка в Rodin / Meshy

Отдельные виды, до 5: front → side → back → top. T-Pose, PBR, GLB, low-poly. Не turnaround и не кадр с HUD.
