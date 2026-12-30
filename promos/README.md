# Promos

Канал промо-баннеров для главного экрана SoundCloud Desktop. Работает отдельно от `news/` и обновляется без релиза клиента через ветку `promos-dist`.

## Как добавить кампанию (RU)

1. Создай папку `promos/campaigns/<id>/` (латиница, цифры и дефис, 4-64 символа).
2. Добавь `promos/campaigns/<id>/promo.json` по схеме `promos/promo.schema.json`:
   - `id` должен совпадать с именем папки.
   - `window.from` и `window.until` задаются в UTC (`YYYY-MM-DDTHH:MM:SSZ`).
   - `theme`: `newyear`, `sale`, `spring`, `cyber`, `gold`, `custom`.
   - `effect.kind`: `snow`, `confetti`, `sparks`, `petals`, `stars`, `none`.
   - `visual.kind`: `star-box-3d` или `none`.
   - `copy`: обязательно `en`, желательно добавить `ru`, `uk`, `de`, `fr`, `es`, `zh` и остальные локали. Без длинных и средних тире.
   - `primaryAction` / `secondaryAction`: `star-box`, `star-buy` или `route` с внутренним маршрутом `/...`.
3. Проверь локально:
   ```sh
   node --test 'promos/tools/*.test.mjs'
   node promos/tools/check.mjs
   ```
4. Открой PR и смержи в `main`. Workflow `Promos` соберет `v1/index.json` и опубликует его в `promos-dist`. Клиент подхватит кампанию в течение 15 минут.

## Adding a campaign (EN)

1. Create `promos/campaigns/<id>/promo.json` following `promos/promo.schema.json` (`id` must match the folder name).
2. Set UTC `window.from` / `window.until`, `theme`, `effect`, `visual`, `copy` (at least `en`), `primaryAction`, and `dismissible`.
3. Validate locally with `node --test 'promos/tools/*.test.mjs'` and `node promos/tools/check.mjs`.
4. Merge to `main`. The `Promos` workflow publishes `v1/index.json` to `promos-dist`, and clients pick it up automatically.
