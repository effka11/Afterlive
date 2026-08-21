# Шаблон `SHEET.md`

Копировать в `Documents/references/sheets/<slug>/SHEET.md`. Не вставлять ключи API.

```markdown
# Sheet: <slug>

- Type: character | prop | vehicle | module
- Identity lock:
  ```
  <paste the English IDENTITY LOCK verbatim>
  ```
- Style refs used: `Documents/references/style-materials.png` (+ front/side of this slug)
- Gameplay ref read, not attached: `Documents/references/gameplay-3d.png`

## Files for Rodin / Meshy (upload in this order)

1. front.png
2. side.png
3. back.png   (omit if unused)
4. top.png

Do not upload turnaround.png.

## Generator settings

- T-Pose / A-Pose: on (characters)
- Material: PBR
- Format: GLB
- Poly: low-poly / 5–20k for characters and props

## QA

- [ ] Each single view is one camera, not a contact sheet
- [ ] No HUD / text
- [ ] Top silhouette readable
- [ ] Identity matches lock on all views
- [ ] Retries used: front _, side _, back _, top _ (max 2 each)
```

Пример заполнения:

```markdown
# Sheet: civilian-backpack-01

- Type: character
- Identity lock:
  ```
  IDENTITY LOCK: one adult civilian survivor, mid-30s, male, short dark hair, tired face, wearing a dusty brown wool coat, dark patched pants, scuffed boots, large faded olive backpack. Post-WW3 Eastern European civilian, not a soldier, no helmet, no power armor. Height implied 1.7m. Same person in all views.
  ```
- Style refs used: `Documents/references/style-materials.png`, this slug `front.png`
- Gameplay ref read, not attached: `Documents/references/gameplay-3d.png`

## Files for Rodin / Meshy (upload in this order)

1. front.png
2. side.png
3. back.png
4. top.png

## Generator settings

- T-Pose: on
- Material: PBR
- Format: GLB
- Poly: ~10k

## QA

- [x] One camera per file
- [x] No HUD
- [x] Top readable
- [x] Identity stable
- [x] Retries: front 1, side 0, back 0, top 1
```
